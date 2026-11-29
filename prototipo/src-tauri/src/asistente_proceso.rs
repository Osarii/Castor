//! Proceso acotado y cancelable; nunca interpola texto en un shell.
use std::{io::Read, process::{Child, Command, Stdio}, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

struct Hijo(Child);
impl Drop for Hijo {
    fn drop(&mut self) {
        #[cfg(unix)]
        { let _ = Command::new("/bin/kill").args(["-KILL", &format!("-{}", self.0.id())]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
        #[cfg(windows)]
        { let _ = Command::new("taskkill").args(["/PID", &self.0.id().to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
pub fn ejecutar(cmd: &mut Command, cancel: &Arc<AtomicBool>, plazo: Duration) -> Result<String, String> {
    if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    let mut hijo = Hijo(cmd.spawn().map_err(|_| "No se pudo iniciar la herramienta de IA")?);
    let salida = hijo.0.stdout.take().ok_or("Sin salida del proveedor")?;
    let errores = hijo.0.stderr.take().ok_or("Sin diagnóstico del proveedor")?;
    let (tx, rx) = std::sync::mpsc::channel();
    for (i, mut pipe) in [(0, Box::new(salida) as Box<dyn Read + Send>), (1, Box::new(errores) as Box<dyn Read + Send>)] {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let resultado = pipe.by_ref().take(65537).read_to_end(&mut bytes).map(|_| bytes);
            let _ = tx.send((i, resultado));
        });
    }
    drop(tx);
    let mut streams = [None, None];
    let inicio = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
        if inicio.elapsed() >= plazo { return Err("La herramienta excedió el tiempo límite".into()); }
        if let Some(status) = hijo.0.try_wait().map_err(|_| "No se pudo consultar la herramienta")? {
            if !status.success() { return Err("La herramienta falló. Revisa su sesión o compatibilidad.".into()); }
            break;
        }
        if let Ok((i, resultado)) = rx.try_recv() {
            let bytes = resultado.map_err(|_| "No se pudo leer la respuesta")?;
            if bytes.len() > 65536 { return Err("Salida del proveedor demasiado larga".into()); }
            streams[i] = Some(bytes);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(hijo);
    while streams.iter().any(Option::is_none) {
        let (i, resultado) = rx.recv_timeout(Duration::from_secs(1)).map_err(|_| "La herramienta dejó la salida abierta")?;
        let bytes = resultado.map_err(|_| "No se pudo leer la respuesta")?;
        if bytes.len() > 65536 { return Err("Salida del proveedor demasiado larga".into()); }
        streams[i] = Some(bytes);
    }
    let [stdout, stderr] = streams;
    let bytes = stdout.filter(|s| !s.is_empty()).or(stderr).unwrap_or_default();
    String::from_utf8(bytes).map_err(|_| "Respuesta no válida".into())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn cancela_y_agota_plazo_sin_proveedor_real() {
        let cancel = Arc::new(AtomicBool::new(true));
        assert!(ejecutar(Command::new("/bin/sleep").arg("10"), &cancel, Duration::from_secs(1)).is_err());
        cancel.store(false, Ordering::SeqCst);
        let inicio = Instant::now();
        assert!(ejecutar(Command::new("/bin/sleep").arg("10"), &cancel, Duration::from_millis(30)).is_err());
        assert!(inicio.elapsed() < Duration::from_secs(2));
        assert_eq!(ejecutar(Command::new("/bin/echo").arg("hola"), &cancel, Duration::from_secs(1)).unwrap(), "hola\n");
    }
    #[test]
    fn cancelacion_durante_la_consulta() {
        let cancel = Arc::new(AtomicBool::new(false));
        let señal = cancel.clone();
        let hilo = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(40));
            señal.store(true, Ordering::SeqCst);
        });
        let inicio = Instant::now();
        assert!(ejecutar(Command::new("/bin/sleep").arg("10"), &cancel, Duration::from_secs(5)).is_err());
        hilo.join().unwrap();
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }
}
