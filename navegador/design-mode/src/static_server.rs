//! Vista local de solo lectura; nunca inicia comandos del proyecto.
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{Arc, atomic::{AtomicBool, Ordering}},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub struct StaticServer {
    pub url: String,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

/// Gestor y script de `carpeta` (vacía para la raíz). El candado puede estar en la raíz.
pub fn dev_script(root: &Path, carpeta: &str) -> Result<Option<(String, String)>, String> {
    let root = crate::source::project_root(root)?;
    let base = root.join(carpeta);
    if !base.join("package.json").try_exists().map_err(|e| e.to_string())? { return Ok(None); }
    let archivo = if carpeta.is_empty() { "package.json".into() } else { format!("{carpeta}/package.json") };
    let package: serde_json::Value = serde_json::from_str(&crate::source::read_source(&root, &archivo)?)
        .map_err(|e| format!("No se pudo leer package.json: {e}"))?;
    let script = ["dev", "start"].into_iter()
        .find(|name| package["scripts"][*name].as_str().is_some_and(|s| !s.trim().is_empty()));
    let Some(script) = script else { return Ok(None); };
    let hay = |nombre: &str| base.join(nombre).exists() || root.join(nombre).exists();
    let manager = if hay("bun.lock") || hay("bun.lockb") { "bun" }
        else if hay("pnpm-lock.yaml") { "pnpm" }
        else if hay("yarn.lock") { "yarn" }
        else if hay("package-lock.json") { "npm" }
        else { "bun" };
    Ok(Some((manager.into(), script.into())))
}

pub fn dev_command(root: &Path) -> Result<Option<String>, String> {
    Ok(dev_script(root, "")?.map(|(manager, script)| format!("{manager} run {script}")))
}

fn decode_path(raw: &str) -> Result<String, String> {
    let mut bytes = raw.bytes();
    let mut decoded = Vec::new();
    while let Some(b) = bytes.next() {
        decoded.push(if b == b'%' {
            let hi = bytes.next().and_then(|c| (c as char).to_digit(16)).ok_or("Ruta inválida")?;
            let lo = bytes.next().and_then(|c| (c as char).to_digit(16)).ok_or("Ruta inválida")?;
            (hi * 16 + lo) as u8
        } else { b });
    }
    String::from_utf8(decoded).map_err(|_| "Ruta inválida".into())
}

fn safe_file(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let path = decode_path(raw.split('?').next().unwrap_or(raw))?;
    if !path.starts_with('/') || path.contains(['\\', '\0', ':']) { return Err("Ruta no permitida".into()); }
    let mut file = root.to_path_buf();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        if part.starts_with('.') { return Err("Ruta no permitida".into()); }
        file.push(part);
        // Se rechazan todos los enlaces para no servir tampoco destinos ocultos internos.
        if fs::symlink_metadata(&file).map_err(|e| e.to_string())?.file_type().is_symlink() {
            return Err("Enlace no permitido".into());
        }
    }
    if file.is_dir() { file.push("index.html"); }
    if fs::symlink_metadata(&file).map_err(|e| e.to_string())?.file_type().is_symlink() {
        return Err("Enlace no permitido".into());
    }
    let file = file.canonicalize().map_err(|e| e.to_string())?;
    if !file.starts_with(root) || !file.is_file() { return Err("Archivo fuera del proyecto".into()); }
    Ok(file)
}

impl StaticServer {
    pub fn start(root: &Path) -> Result<Self, String> {
        let root = crate::source::project_root(root)?;
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let address = listener.local_addr().map_err(|e| e.to_string())?.to_string();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let url = format!("http://{address}");
        let worker = thread::Builder::new().name("diseno-estatico".into()).spawn(move || {
            while !stopped.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => { let _ = serve(stream, &root, &address); }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(10)),
                    Err(_) => break,
                }
            }
        }).map_err(|e| e.to_string())?;
        Ok(Self { url, stop, worker: Some(worker) })
    }
}

impl Drop for StaticServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() { let _ = worker.join(); }
    }
}

fn serve(mut stream: TcpStream, root: &Path, address: &str) -> std::io::Result<()> {
    // En macOS la conexión hereda el modo sin espera del servidor y se cortaba antes de leer.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_millis(300)))?;
    stream.set_write_timeout(Some(Duration::from_millis(300)))?;
    let mut request = Vec::new();
    let mut buffer = [0; 1024];
    let deadline = Instant::now() + Duration::from_secs(1);
    while request.len() < 8192 && !request.windows(4).any(|w| w == b"\r\n\r\n") {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else { return Ok(()); };
        stream.set_read_timeout(Some(remaining.min(Duration::from_millis(300))))?;
        let n = stream.read(&mut buffer)?;
        if n == 0 { return Ok(()); }
        request.extend_from_slice(&buffer[..n]);
    }
    if !request.ends_with(b"\r\n\r\n") { return Ok(()); }
    let request = String::from_utf8_lossy(&request);
    let mut lines = request.lines();
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let method = first.next().unwrap_or("");
    let path = first.next().unwrap_or("");
    let host_ok = lines.filter_map(|l| l.split_once(':'))
        .any(|(k, v)| k.eq_ignore_ascii_case("host") && v.trim() == address);
    let result = if !host_ok || !matches!(method, "GET" | "HEAD") {
        Err("Solicitud no permitida".into())
    } else { safe_file(root, path) };
    let (status, mime, body) = match result {
        Ok(file) => {
            let mime = content_type(&file);
            let file = fs::File::open(&file)?;
            let mut body = Vec::new();
            file.take(16 * 1024 * 1024 + 1).read_to_end(&mut body)?;
            if body.len() > 16 * 1024 * 1024 {
                ("413 Content Too Large", "text/plain", Vec::new())
            } else { ("200 OK", mime, body) }
        }
        Err(_) => ("404 Not Found", "text/plain", b"Archivo no disponible".to_vec()),
    };
    let header = format!("HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len());
    let deadline = Instant::now() + Duration::from_secs(1);
    for mut bytes in [header.as_bytes(), if method == "HEAD" { &[] } else { &body }] {
        while !bytes.is_empty() {
            let Some(remaining) = deadline.checked_duration_since(Instant::now()) else { return Ok(()); };
            stream.set_write_timeout(Some(remaining.min(Duration::from_millis(300))))?;
            let n = stream.write(bytes)?;
            if n == 0 { return Ok(()); }
            bytes = &bytes[n..];
        }
    }
    Ok(())
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
#[path = "static_server_tests.rs"]
mod tests;
