//! Proceso acotado y cancelable; nunca interpola texto en un shell.
use std::{io::Read, process::{Child, Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

pub const FALLO_CLI: &str = "El CLI terminó con error. Revisa su sesión, cuota o compatibilidad y vuelve a comprobar.";

static PROCESOS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
fn matar_grupo(pid: u32) {
    #[cfg(unix)]
    { let _ = Command::new("/bin/kill").args(["-KILL", &format!("-{pid}")]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
    #[cfg(windows)]
    { let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
}
pub fn cancelar_todos() {
    // Al salir no queda tiempo para que el hilo atienda la señal de cancelación.
    if let Ok(procesos) = PROCESOS.lock() { for pid in procesos.iter() { matar_grupo(*pid); } }
}

pub(crate) struct Hijo(pub(crate) Child);
impl Drop for Hijo {
    fn drop(&mut self) {
        let mut procesos = PROCESOS.lock().ok();
        matar_grupo(self.0.id());
        let _ = self.0.kill();
        let _ = self.0.wait();
        if let Some(procesos) = procesos.as_mut() { procesos.retain(|pid| *pid != self.0.id()); }
    }
}
pub(crate) fn iniciar(cmd: &mut Command, cancel: Option<&AtomicBool>) -> Result<Hijo, String> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    let mut procesos = PROCESOS.lock().map_err(|_| "No se pudo registrar la herramienta de IA")?;
    if cancel.is_some_and(|c| c.load(Ordering::SeqCst)) { return Err("Consulta cancelada".into()); }
    let hijo = Hijo(cmd.spawn().map_err(|_| "No se pudo iniciar la herramienta de IA")?);
    procesos.push(hijo.0.id());
    Ok(hijo)
}

pub fn ejecutar(cmd: &mut Command, cancel: &Arc<AtomicBool>, plazo: Duration) -> Result<String, String> {
    if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut hijo = iniciar(cmd, Some(cancel))?;
    if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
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
            if !status.success() { return Err(FALLO_CLI.into()); }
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
    #[test]
    fn limita_ambas_salidas_y_termina_descendientes_con_pipes_abiertos() {
        let cancel = Arc::new(AtomicBool::new(false));
        // Solo comandos locales de prueba; ningún proveedor ni credencial.
        for script in ["/usr/bin/yes x", "/usr/bin/yes x >&2"] {
            assert!(ejecutar(Command::new("/bin/sh").args(["-c", script]), &cancel, Duration::from_secs(2)).is_err());
        }
        let inicio = Instant::now();
        assert_eq!(ejecutar(Command::new("/bin/sh").args(["-c", "sleep 10 & echo listo"]), &cancel, Duration::from_secs(2)).unwrap(), "listo\n");
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }
    #[test]
    fn termina_el_grupo_sin_esperar_al_bucle_de_cancelacion() {
        use std::os::unix::process::CommandExt;
        let mut hijo = Command::new("/bin/sleep").arg("10").process_group(0).spawn().unwrap();
        let inicio = Instant::now();
        matar_grupo(hijo.id());
        assert!(!hijo.wait().unwrap().success());
        assert!(inicio.elapsed() < Duration::from_secs(2));
    }
}
