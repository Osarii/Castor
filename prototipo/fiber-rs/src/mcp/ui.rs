use std::{fs, io::{ErrorKind, Read, Write}, net::{TcpStream, ToSocketAddrs}, path::Path, time::Duration};
use serde_json::{json, Value};
use super::*;

pub(super) const UI_MAX_RESPUESTA: usize = 128 * 1024;
pub(super) const UI_MAX_TEXTO_ESCRIBIR: usize = 16_000;

fn leer_config_puente(data: &Path) -> Result<Value, String> {
    const ARCHIVO: &str = "ui-bridge.json";
    const MAX_BYTES: u64 = 4096;
    let error_busqueda = |e| format!("No se encontró el puente de UI (ui-bridge.json): {e}");
    let local = data.join(ARCHIVO);
    let (ruta, en_padre) = match fs::symlink_metadata(&local) {
        Ok(_) => (local, false),
        Err(e) if e.kind() == ErrorKind::NotFound && data.file_name().is_some_and(|n| n == "fiber") => {
            let padre = data.parent().ok_or_else(|| error_busqueda(e))?;
            let ruta = padre.join(ARCHIVO);
            let metadata = fs::symlink_metadata(&ruta).map_err(error_busqueda)?;
            if metadata.file_type().is_symlink() {
                return Err("ui-bridge.json en la carpeta padre no puede ser un enlace simbólico".into());
            }
            (ruta, true)
        }
        Err(e) => return Err(error_busqueda(e)),
    };

    let mut opciones = fs::OpenOptions::new();
    opciones.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let flags = if en_padre { libc::O_NOFOLLOW } else { 0 };
        opciones.custom_flags(flags | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    if en_padre {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        opciones.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
    }
    let archivo = opciones.open(ruta).map_err(|e| format!("No se pudo abrir ui-bridge.json: {e}"))?;
    let metadata = archivo.metadata().map_err(|e| e.to_string())?;
    if en_padre && metadata.file_type().is_symlink() {
        return Err("ui-bridge.json en la carpeta padre no puede ser un enlace simbólico".into());
    }
    if !metadata.is_file() {
        return Err("ui-bridge.json debe ser un archivo regular".into());
    }
    if metadata.len() > MAX_BYTES {
        return Err("ui-bridge.json supera 4096 bytes".into());
    }
    let mut bytes = Vec::new();
    archivo.take(MAX_BYTES + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("ui-bridge.json supera 4096 bytes".into());
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("ui-bridge.json inválido: {e}"))
}

pub(super) fn ui_llamar(data: &Path, name: &str, args: &Value) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_UI").as_deref() != Ok("1") {
        return Err("Acceso a UI denegado. Configure CASTOR_MCP_PERMITIR_UI=1 para habilitarlo".into());
    }
    let accion = match name {
        "ui_snapshot" => json!({"accion":"snapshot"}),
        "ui_click" => json!({"accion":"click","ref":ui_ref(args)?}),
        "ui_escribir" => {
            let texto = args.get("texto").and_then(Value::as_str).ok_or("Falta argumento válido 'texto'")?;
            if texto.len() > UI_MAX_TEXTO_ESCRIBIR {
                return Err(format!("texto supera {UI_MAX_TEXTO_ESCRIBIR} bytes UTF-8"));
            }
            json!({"accion":"escribir","ref":ui_ref(args)?,"texto":texto,"enviar":args.get("enviar").and_then(Value::as_bool).unwrap_or(false)})
        }
        "ui_tecla" => {
            let tecla=normaliza_tecla(string(args,"tecla")?).ok_or("Combinación no admitida: use una tecla permitida con hasta cuatro modificadores distintos (Control, Meta, Shift, Alt)")?;
            json!({"accion":"tecla","tecla":tecla})
        }
        "ui_esperar" => {
            let texto=string(args,"texto")?;
            if texto.len()>1000 { return Err("texto supera 1000 bytes".into()); }
            let timeout=args.get("timeout_ms").and_then(Value::as_u64).unwrap_or(5000);
            if !(1..=30_000).contains(&timeout) { return Err("timeout_ms debe estar entre 1 y 30000".into()); }
            json!({"accion":"esperar","texto":texto,"timeout_ms":timeout})
        }
        "ui_texto" => json!({"accion":"texto"}),
        _ => unreachable!(),
    };
    let cfg = leer_config_puente(data)?;
    let port=cfg.get("puerto").and_then(Value::as_u64).filter(|p| (1..=65535).contains(p)).ok_or("Puerto inválido en ui-bridge.json")? as u16;
    let token=cfg.get("token").and_then(Value::as_str).filter(|s|s.len()==32 && s.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Token inválido en ui-bridge.json")?;
    let socket=("127.0.0.1",port).to_socket_addrs().map_err(|e|e.to_string())?.next().ok_or("No se pudo resolver localhost")?;
    if !socket.ip().is_loopback() { return Err("El puente UI solo admite localhost".into()); }
    let mut stream = TcpStream::connect_timeout(&socket, Duration::from_secs(2)).map_err(|e| {
        if e.kind() == ErrorKind::ConnectionRefused {
            "El puente de UI quedó de una sesión anterior. Abra la versión de desarrollo de Quimera con CASTOR_UI_BRIDGE=1.".into()
        } else {
            format!("No se pudo conectar al puente de UI en localhost:{port}: {e}")
        }
    })?;
    // El puente espera hasta 35 s al webview (y ui_esperar hasta 30 s): el cliente debe esperar más que eso.
    stream.set_read_timeout(Some(Duration::from_secs(45))).map_err(|e|e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(2))).map_err(|e|e.to_string())?;
    let body=serde_json::to_vec(&accion).map_err(|e|e.to_string())?;
    write!(stream,"POST /ui HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).and_then(|_|stream.write_all(&body)).map_err(|e|e.to_string())?;
    let mut response=Vec::new();
    (&mut stream).take((UI_MAX_RESPUESTA+8192) as u64).read_to_end(&mut response).map_err(|e|if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) { "El puente UI no respondió a tiempo: el webview no contesta (¿pantalla bloqueada o la app cargando?). Reintenta en unos segundos".to_string() } else { format!("Error leyendo puente UI: {e}") })?;
    if response.len()>=UI_MAX_RESPUESTA+8192 { return Err("Respuesta del puente UI demasiado grande".into()); }
    let split=response.windows(4).position(|w|w==b"\r\n\r\n").ok_or("Respuesta HTTP inválida del puente UI")?;
    let head=std::str::from_utf8(&response[..split]).map_err(|_|"Cabecera HTTP inválida")?;
    let status=head.lines().next().unwrap_or("");
    let status_code=status.split_whitespace().nth(1).unwrap_or("inválido");
    let raw_payload=&response[split+4..];
    let payload=if head.to_ascii_lowercase().contains("transfer-encoding: chunked") { ui_dechunk(raw_payload)? } else { raw_payload.to_vec() };
    if payload.len()>UI_MAX_RESPUESTA { return Err("Respuesta del puente UI supera 128 KiB".into()); }
    let result:Value=serde_json::from_slice(&payload).map_err(|e|format!("JSON inválido del puente UI: {e}"))?;
    if status_code == "401" { return Err("El puente UI rechazó el token (HTTP 401)".into()); }
    if status_code != "200" {
        let error=result.get("error").and_then(Value::as_str).unwrap_or("El puente UI indicó un error");
        return Err(format!("El puente UI respondió HTTP {status_code}: {error}"));
    }
    if result.get("ok") != Some(&Value::Bool(true)) { return Err(result.get("error").and_then(Value::as_str).unwrap_or("El puente UI indicó un error").to_owned()); }
    Ok(result)
}

/// Analiza y valida una combinación de tecla y modificadores (`[Control, Meta, Shift, Alt]`).
pub fn analizar_tecla(input: &str) -> Option<(String, [bool; 4])> {
    let input = if input == " " {
        input
    } else if input.ends_with("+ ") {
        input.trim_start()
    } else {
        input.trim()
    };
    if input.is_empty() || input.len() > 32 { return None; }
    let mut parts = input.split('+').collect::<Vec<_>>();
    let mut mods = [false; 4];
    let compact_meta = parts.len() == 1 && parts[0].starts_with('⌘');
    if compact_meta { parts[0] = &parts[0]["⌘".len()..]; mods[1] = true; }
    let modifier = |s: &str| match s.to_ascii_lowercase().as_str() {
        "control"|"ctrl" => Some(0), "meta"|"cmd"|"command"|"⌘" => Some(1),
        "shift" => Some(2), "alt"|"option" => Some(3), _ => None,
    };
    while parts.len() > 1 {
        let Some(i) = modifier(parts[0]) else { break };
        if mods[i] { return None; }
        mods[i] = true;
        parts.remove(0);
    }
    let key = parts.join("+");
    if key.is_empty() { return None; }
    let key = match key.to_ascii_lowercase().as_str() {
        "esc" => "Escape".to_owned(), "return" => "Enter".to_owned(),
        "del" => "Delete".to_owned(), "space" => " ".to_owned(),
        "control"|"ctrl"|"meta"|"cmd"|"command"|"shift"|"alt"|"option"|"⌘" => return None,
        _ if key == " " => " ".to_owned(),
        _ if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() => key,
        _ if matches!(key.as_str(), "Enter"|"Tab"|"Escape"|"Backspace"|"Delete"|"Home"|"End"|"PageUp"|"PageDown"|"ArrowUp"|"ArrowDown"|"ArrowLeft"|"ArrowRight") => key,
        _ if key.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok_and(|n| (1..=12).contains(&n))) => key,
        _ => return None,
    };
    Some((key, mods))
}

pub fn normaliza_tecla(input: &str) -> Option<String> {
    let (key, mods) = analizar_tecla(input)?;
    // Se conservan los modificadores: el puente los interpreta (Control, Meta, Shift, Alt).
    let mut salida = String::new();
    for (activo, nombre) in mods.iter().zip(["Control", "Meta", "Shift", "Alt"]) {
        if *activo { salida.push_str(nombre); salida.push('+'); }
    }
    salida.push_str(&key);
    Some(salida)
}

    fn ui_dechunk(mut bytes: &[u8]) -> Result<Vec<u8>,String> {
    let mut out=Vec::new();
    loop {
        let end=bytes.windows(2).position(|w|w==b"\r\n").ok_or("Respuesta HTTP chunked inválida")?;
        let line=std::str::from_utf8(&bytes[..end]).map_err(|_|"Respuesta HTTP chunked inválida")?;
        let size=usize::from_str_radix(line.split(';').next().unwrap_or(""),16).map_err(|_|"Tamaño chunk inválido")?;
        bytes=&bytes[end+2..];
        if size==0 { return Ok(out); }
        if out.len().saturating_add(size)>UI_MAX_RESPUESTA || bytes.len()<size+2 || &bytes[size..size+2]!=b"\r\n" { return Err("Respuesta del puente UI demasiado grande o incompleta".into()); }
        out.extend_from_slice(&bytes[..size]); bytes=&bytes[size+2..];
    }
}

pub(super) fn ui_ref(args: &Value) -> Result<&str,String> {
    let r=string(args,"ref")?;
    if r.len()>32 || !r.starts_with('e') || !r[1..].bytes().all(|b| b.is_ascii_alphanumeric()) { return Err("ref debe ser una referencia válida de ui_snapshot".into()); }
    Ok(r)
}

