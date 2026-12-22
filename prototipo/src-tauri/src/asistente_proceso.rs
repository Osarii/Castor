//! Proceso acotado y cancelable; nunca interpola texto en un shell.
use std::{io::Read, process::{Child, Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

pub const FALLO_CLI: &str = "El CLI terminó con error. Revisa su sesión, cuota o compatibilidad y vuelve a comprobar.";

pub(crate) const SESION_INVALIDA: &str = "La sesión de Claude no es válida o venció. Inicia sesión con la cuenta elegida en Ajustes.";

pub(crate) fn causa_error(sobre: &serde_json::Value) -> Option<&'static str> {
    let subtipo = sobre["subtype"].as_str().unwrap_or("");
    if sobre["is_error"] != true && !subtipo.starts_with("error_") { return None; }
    // Solo se muestran mensajes propios; stdout puede contener rutas, credenciales o el prompt.
    let diagnostico = serde_json::json!([sobre["errors"], sobre["error"], sobre["result"]]).to_string().to_ascii_lowercase();
    Some(match subtipo {
        "error_max_turns" => "Claude alcanzó el máximo de turnos sin completar la respuesta estructurada.",
        "error_max_budget_usd" => "Claude alcanzó el límite de presupuesto de la consulta.",
        "error_rate_limit" | "error_quota" => "Claude no pudo completar la consulta por su cuota o límite de uso. Revisa el consumo de la cuenta.",
        "error_authentication" | "error_session" => SESION_INVALIDA,
        _ if ["rate_limit", "rate limit", "quota", "usage limit", "credit balance", "hit your limit"].iter().any(|s| diagnostico.contains(s)) =>
            "Claude no pudo completar la consulta por su cuota o límite de uso. Revisa el consumo de la cuenta.",
        _ if ["authentication", "not logged in", "login required", "session expired", "invalid_api_key", "invalid api key", "oauth token"].iter().any(|s| diagnostico.contains(s)) =>
            SESION_INVALIDA,
        _ => FALLO_CLI,
    })
}

pub(crate) fn ocultar_ventana(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

static PROCESOS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
fn matar_grupo(pid: u32) {
    #[cfg(unix)]
    { let _ = Command::new("/bin/kill").args(["-KILL", &format!("-{pid}")]).stdout(Stdio::null()).stderr(Stdio::null()).status(); }
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        ocultar_ventana(&mut cmd);
        let _ = cmd.args(["/PID", &pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
pub fn cancelar_todos() {
    // Al salir no queda tiempo para que el hilo atienda la señal de cancelación.
    if let Ok(procesos) = PROCESOS.lock() { for pid in procesos.iter() { matar_grupo(*pid); } }
}

pub(crate) struct Hijo(pub(crate) Child, bool, bool);
impl Hijo {
    fn marcar_terminado(&mut self, pipes_cerrados: bool) {
        self.1 = true;
        self.2 = pipes_cerrados;
    }
}
impl Drop for Hijo {
    fn drop(&mut self) {
        let pid = self.0.id();
        if !(self.1 && self.2) {
            matar_grupo(pid);
        }
        if !self.1 {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
        if let Ok(mut procesos) = PROCESOS.lock() {
            procesos.retain(|p| *p != pid);
        }
    }
}
pub(crate) fn iniciar(cmd: &mut Command, cancel: Option<&AtomicBool>) -> Result<Hijo, String> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(cmd, 0);
    ocultar_ventana(cmd);
    let mut procesos = PROCESOS.lock().map_err(|_| "No se pudo registrar la herramienta de IA")?;
    if cancel.is_some_and(|c| c.load(Ordering::SeqCst)) { return Err("Consulta cancelada".into()); }
    let hijo = Hijo(cmd.spawn().map_err(|_| "No se pudo iniciar la herramienta de IA")?, false, false);
    procesos.push(hijo.0.id());
    Ok(hijo)
}

pub fn ejecutar(cmd: &mut Command, cancel: &Arc<AtomicBool>, plazo: Duration) -> Result<String, String> {
    let (exito, salida) = ejecutar_con_estado(cmd, cancel, plazo)?;
    if exito { Ok(salida) } else { Err(FALLO_CLI.into()) }
}

/// Igual que `ejecutar`, pero conserva la salida cuando el CLI termina con error.
/// `claude auth status` responde JSON y sale con código 1 si la cuenta no tiene sesión.
pub(crate) fn ejecutar_con_estado(cmd: &mut Command, cancel: &Arc<AtomicBool>, plazo: Duration) -> Result<(bool, String), String> {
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
    let status = loop {
        if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
        if inicio.elapsed() >= plazo { return Err("La herramienta excedió el tiempo límite".into()); }
        if let Some(status) = hijo.0.try_wait().map_err(|_| "No se pudo consultar la herramienta")? {
            while let Ok((i, resultado)) = rx.try_recv() {
                let bytes = resultado.map_err(|_| "No se pudo leer la respuesta")?;
                if bytes.len() > 65536 { return Err("Salida del proveedor demasiado larga".into()); }
                streams[i] = Some(bytes);
            }
            hijo.marcar_terminado(streams.iter().all(Option::is_some));
            break status;
        }
        if streams.iter().any(Option::is_none) {
            match rx.recv_timeout(Duration::from_millis(20)) {
                Ok((i, resultado)) => {
                    let bytes = resultado.map_err(|_| "No se pudo leer la respuesta")?;
                    if bytes.len() > 65536 { return Err("Salida del proveedor demasiado larga".into()); }
                    streams[i] = Some(bytes);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {}
            }
        } else {
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    drop(hijo);
    while streams.iter().any(Option::is_none) {
        let (i, resultado) = rx.recv_timeout(Duration::from_secs(1)).map_err(|_| "La herramienta dejó la salida abierta")?;
        let bytes = resultado.map_err(|_| "No se pudo leer la respuesta")?;
        if bytes.len() > 65536 { return Err("Salida del proveedor demasiado larga".into()); }
        streams[i] = Some(bytes);
    }
    let [stdout, stderr] = streams;
    if let Some(sobre) = stdout.as_deref().and_then(|s| serde_json::from_slice(s).ok())
        && let Some(causa) = causa_error(&sobre) { return Err(causa.into()); }
    let bytes = stdout.filter(|s| !s.is_empty()).or(stderr).unwrap_or_default();
    match String::from_utf8(bytes) {
        Ok(salida) => Ok((status.success(), salida)),
        Err(_) if !status.success() => Ok((false, String::new())),
        Err(_) => Err("Respuesta no válida".into()),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn diagnosticos_json_con_y_sin_codigo_de_error_no_exponen_datos() {
        let cancel = Arc::new(AtomicBool::new(false));
        for (subtipo, detalle, esperado) in [
            ("error_max_turns", "", "máximo de turnos"),
            ("error_max_budget_usd", "", "presupuesto"),
            ("error_during_execution", "You hit your limit", "cuota"),
            ("error_during_execution", "OAuth token expired", "sesión"),
            ("error_desconocido", "", FALLO_CLI),
            ("success", "quota exceeded", "cuota"),
        ] {
            let sobre = serde_json::json!({"type":"result", "subtype":subtipo, "is_error":true,
                "errors":[detalle, "/perfil/privado token=secreto correo@privado.test"], "result":"prompt privado"}).to_string();
            for rc in ["0", "1"] {
                let error = ejecutar(Command::new("/bin/sh").args(["-c", "printf '%s' \"$1\"; echo 'stderr privado' >&2; exit \"$2\"", "cli-falso", &sobre, rc]), &cancel, Duration::from_secs(2)).unwrap_err();
                assert!(error.contains(esperado), "{error}");
                assert!(!error.contains("privado") && !error.contains("secreto"));
                let contexto = crate::asistente_acciones::Contexto { proyectos: vec![], tareas: vec![], ventanas: vec![] };
                assert_eq!(crate::asistente_acciones::validar_salida(&sobre, &contexto).unwrap_err(), error);
            }
        }
        for salida in ["diagnóstico privado", "{json roto", r#"{"subtype":"privado","is_error":false}"#] {
            assert_eq!(ejecutar(Command::new("/bin/sh").args(["-c", "printf '%s' \"$1\"; exit 1", "cli-falso", salida]), &cancel, Duration::from_secs(2)).unwrap_err(), FALLO_CLI);
        }
    }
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
