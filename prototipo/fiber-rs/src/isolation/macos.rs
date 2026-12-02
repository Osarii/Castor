//! Implementación de aislamiento en macOS mediante `sandbox-exec` (Seatbelt)
//! con lectura por lista positiva y sin acceso al llavero del usuario.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::isolation::{Aislamiento, CanalSalida, SalidaAislada, SolicitudAislada};

pub struct AislamientoMacOs;

fn escapar_sb(ruta: &str) -> String {
    ruta.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Construye el perfil Seatbelt equivalente a `buildTestSandboxProfile` y `agy-provider.mjs`.
pub fn construir_perfil_seatbelt(solicitud: &SolicitudAislada) -> String {
    let mut lineas = vec![
        "(version 1)".to_string(),
        "(allow default)".to_string(),
        "(deny file-write*)".to_string(),
        "(allow file-write* (literal \"/dev/null\"))".to_string(),
        "(allow file-write* (literal \"/dev/tty\"))".to_string(),
        "(allow file-write* (regex #\"^/dev/fd/\"))".to_string(),
    ];

    for ruta in &solicitud.escritura_rw {
        let s = escapar_sb(&ruta.to_string_lossy());
        lineas.push(format!("(allow file-write* (subpath \"{s}\"))"));
    }

    if !solicitud.permitir_red {
        lineas.push("(deny network*)".to_string());
    }

    if !solicitud.permitir_llavero_agy {
        lineas.push("(deny process-exec (literal \"/usr/bin/security\"))".to_string());
    }

    lineas.push(super::privado::perfil(solicitud));
    for ruta in &solicitud.denegadas {
        lineas.push(format!("(deny file-read* file-write* (subpath \"{}\"))", escapar_sb(&ruta.to_string_lossy())));
    }
    lineas.join("\n")
}

const OUTPUT_LIMIT: usize = 8_000_000;
type OutputCallback = Arc<dyn Fn(CanalSalida, &str) + Send + Sync + 'static>;

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

fn grupo_vivo(pgid: i32) -> bool {
    // EPERM también significa que todavía hay un miembro del grupo.
    unsafe { kill(-pgid, 0) == 0 || std::io::Error::last_os_error().raw_os_error() == Some(1) }
}

fn terminar_grupo(pgid: i32, child: &mut std::process::Child, timeout: bool) -> Result<(), String> {
    if timeout {
        unsafe { kill(-pgid, 15); }
        let inicio = std::time::Instant::now();
        while grupo_vivo(pgid) && inicio.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    if grupo_vivo(pgid) { unsafe { kill(-pgid, 9); } }
    child.wait().map_err(|e| format!("MACOS_SANDBOX_WAIT: {e}"))?;
    let inicio = std::time::Instant::now();
    while grupo_vivo(pgid) && inicio.elapsed() < Duration::from_secs(1) {
        std::thread::sleep(Duration::from_millis(20));
    }
    if grupo_vivo(pgid) {
        return Err("TERMINATION_UNCONFIRMED: quedan descendientes".into());
    }
    Ok(())
}

fn leer_salida(mut pipe: impl Read + Send + 'static, bytes: std::sync::Arc<std::sync::atomic::AtomicUsize>, excedido: std::sync::Arc<AtomicBool>, canal: CanalSalida, callback: Option<OutputCallback>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut salida = Vec::new();
        let mut trozo = [0; 8192];
        let mut linea = Vec::new();
        while let Ok(n) = pipe.read(&mut trozo) {
            if n == 0 { break; }
            let previo = bytes.fetch_add(n, Ordering::SeqCst);
            if previo + n > OUTPUT_LIMIT { excedido.store(true, Ordering::SeqCst); }
            if salida.len() < OUTPUT_LIMIT {
                salida.extend_from_slice(&trozo[..n.min(OUTPUT_LIMIT - salida.len())]);
            }
            if let Some(callback) = &callback {
                for byte in &trozo[..n] {
                    if *byte == b'\n' {
                        callback(canal, &String::from_utf8_lossy(&linea));
                        linea.clear();
                    } else { linea.push(*byte); }
                }
            }
        }
        if !linea.is_empty() { if let Some(callback) = &callback { callback(canal, &String::from_utf8_lossy(&linea)); } }
        salida
    })
}

impl Aislamiento for AislamientoMacOs {
    fn nombre(&self) -> &'static str { "macos-sandbox-exec" }

    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable(solicitud, &AtomicBool::new(false))
    }

    fn ejecutar_cancelable(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable_interno(solicitud, cancelado, None)
    }

    fn ejecutar_cancelable_con_lineas(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool, callback: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
        let (tx, rx) = std::sync::mpsc::channel::<(CanalSalida, String)>();
        std::thread::scope(|scope| {
            let lector = scope.spawn(|| for (canal, linea) in rx { callback(canal, &linea); });
            let salida = self.ejecutar_cancelable_interno(solicitud, cancelado, Some(Arc::new(move |canal, linea| { let _ = tx.send((canal, linea.to_owned())); })));
            lector.join().map_err(|_| "MACOS_CALLBACK_PANIC")?;
            salida
        })
    }
}

impl AislamientoMacOs {
    fn ejecutar_cancelable_interno(&self, solicitud: &SolicitudAislada, cancelado: &AtomicBool, callback: Option<OutputCallback>) -> Result<SalidaAislada, String> {
        if cancelado.load(Ordering::SeqCst) { return Err("CANCELLED".into()); }
        if let Some((_, sesion)) = solicitud.env.iter().find(|(k, _)| k == "CLAUDE_CONFIG_DIR") {
            if !std::path::Path::new(sesion).join(".credentials.json").is_file() {
                return Err("CLAUDE_PRIVATE_SESSION_REQUIRED: usa una sesión por archivo; se mantiene el bloqueo de carpetas privadas".into());
            }
        }
        if solicitud.permitir_llavero_agy {
            return Err("KEYCHAIN_ISOLATION_UNSUPPORTED: usa una sesión por archivo; el llavero no puede exponerse al proceso aislado".into());
        }
        // También cubre el proceso padre del sandbox nativo; nunca se degrada sin Seatbelt.
        // shortcut: Codex puede rechazar Seatbelt anidado; habilitar compatibilidad solo con protección equivalente.
        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-p").arg(construir_perfil_seatbelt(solicitud)).arg(&solicitud.programa);
        cmd.args(&solicitud.args).current_dir(&solicitud.cwd).stdin(Stdio::null())
            .stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0).env_clear();
        for clave in ["PATH", "HOME", "TMPDIR", "USER", "LOGNAME"] {
            if let Some(valor) = std::env::var_os(clave) { cmd.env(clave, valor); }
        }
        cmd.env("LANG", std::env::var_os("LANG").unwrap_or_else(|| "en_US.UTF-8".into()))
            .env("TERM", "dumb").env("NO_COLOR", "1");
        for (k, v) in &solicitud.env { cmd.env(k, v); }
        let mut child = cmd.spawn().map_err(|e| format!("MACOS_SANDBOX_EXEC: no se pudo lanzar {}: {e}", solicitud.programa))?;
        let pgid = child.id() as i32;
        let bytes = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let excedido = std::sync::Arc::new(AtomicBool::new(false));
        let stdout = leer_salida(child.stdout.take().unwrap(), bytes.clone(), excedido.clone(), CanalSalida::Stdout, callback.clone());
        let stderr = leer_salida(child.stderr.take().unwrap(), bytes, excedido.clone(), CanalSalida::Stderr, callback);
        let inicio = std::time::Instant::now();
        let estado = loop {
            let motivo = if cancelado.load(Ordering::SeqCst) { Some("CANCELLED".to_string()) }
                else if excedido.load(Ordering::SeqCst) { Some("OUTPUT_LIMIT".to_string()) }
                else if solicitud.timeout_ms.is_some_and(|ms| inicio.elapsed() >= Duration::from_millis(ms)) {
                    Some(format!("TIMEOUT: {} excedió {} ms", solicitud.programa, solicitud.timeout_ms.unwrap()))
                } else { None };
            if let Some(motivo) = motivo {
                terminar_grupo(pgid, &mut child, motivo.starts_with("TIMEOUT:"))?;
                stdout.join().map_err(|_| "MACOS_STDOUT_PANIC")?;
                stderr.join().map_err(|_| "MACOS_STDERR_PANIC")?;
                return Err(motivo);
            }
            match child.try_wait() {
                Ok(Some(estado)) => {
                    if grupo_vivo(pgid) {
                        terminar_grupo(pgid, &mut child, false)?;
                        return Err("TERMINATION_LEAK: el hijo salió con descendientes activos".into());
                    }
                    break estado;
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(15)),
                Err(e) => { terminar_grupo(pgid, &mut child, false)?; return Err(format!("MACOS_SANDBOX_WAIT: {e}")); }
            }
        };
        let stdout = stdout.join().map_err(|_| "MACOS_STDOUT_PANIC")?;
        let stderr = stderr.join().map_err(|_| "MACOS_STDERR_PANIC")?;
        if excedido.load(Ordering::SeqCst) { return Err("OUTPUT_LIMIT".into()); }
        Ok(SalidaAislada { exit_code: estado.code().unwrap_or(-1), stdout: String::from_utf8_lossy(&stdout).to_string(), stderr: String::from_utf8_lossy(&stderr).to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::ModoAislamiento;
    use std::path::PathBuf;

    fn solicitud(programa: &str, args: &[&str]) -> SolicitudAislada {
        SolicitudAislada {
            programa: programa.into(), args: args.iter().map(|s| (*s).into()).collect(),
            cwd: PathBuf::from("/tmp"), lectura_rx: vec![], escritura_rw: vec![],
            permitir_red: false, modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None,
        }
    }

    #[test]
    fn streaming_emite_lineas_antes_del_fin_y_conserva_stdout() {
        let dir = std::env::temp_dir().join(format!("quimera-stream-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let mut sol = solicitud(
            "/bin/sh",
            &[
                "-c",
                "printf 'uno\\n'; while [ ! -f \"$1/paso1\" ]; do sleep 0.01; done; printf 'dos\\n'; while [ ! -f \"$1/paso2\" ]; do sleep 0.01; done; printf 'tres\\n'",
                "stream-test",
                &dir.to_string_lossy(),
            ],
        );
        sol.lectura_rx.push(dir.clone());
        sol.timeout_ms = Some(5000);
        let vistos = std::sync::Mutex::new(Vec::new());
        let resultado = AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, &AtomicBool::new(false), &|canal, linea| {
            if canal == CanalSalida::Stdout {
                vistos.lock().unwrap().push(linea.to_owned());
                if linea == "uno" {
                    std::fs::write(dir.join("paso1"), b"1").unwrap();
                } else if linea == "dos" {
                    std::fs::write(dir.join("paso2"), b"1").unwrap();
                }
            }
        });
        let _ = std::fs::remove_dir_all(&dir);
        let salida = resultado.unwrap();
        let vistos = vistos.into_inner().unwrap();
        assert_eq!(vistos, ["uno", "dos", "tres"]);
        assert_eq!(salida.stdout, "uno\ndos\ntres\n");
    }

    #[test]
    fn llavero_falla_cerrado_incluso_con_opt_in() {
        let mut sol = solicitud("claude", &[]);
        let apagado = construir_perfil_seatbelt(&sol);
        assert!(apagado.contains("(deny process-exec (literal \"/usr/bin/security\"))"));
        sol.permitir_llavero_agy = true;
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));
        assert!(AislamientoMacOs.ejecutar(&sol).unwrap_err().contains("KEYCHAIN_ISOLATION_UNSUPPORTED"));
    }

    #[test]
    fn timeout_mata_grupo_sin_huerfanos() {
        let mut sol = solicitud("/bin/sh", &["-c", "sleep 30 & echo $!; wait"]);
        sol.timeout_ms = Some(1000);
        let inicio = std::time::Instant::now();
        let err = AislamientoMacOs.ejecutar(&sol).unwrap_err();
        assert!(err.contains("TIMEOUT"), "{err}");
        assert!(inicio.elapsed() < Duration::from_secs(8));
    }

    #[test]
    fn entorno_no_hereda_secretos() {
        // Variable de prueba única: evita interferir con el entorno normal del usuario.
        let clave = format!("FIBER_SECRET_TEST_{}", std::process::id());
        std::env::set_var(&clave, "secreto");
        let salida = AislamientoMacOs.ejecutar(&solicitud("/usr/bin/env", &[])).unwrap();
        std::env::remove_var(&clave);
        assert!(!salida.stdout.contains(&clave));
        assert!(salida.stdout.contains("NO_COLOR=1"));
    }

    #[test]
    fn modo_nativo_conserva_seatbelt_entorno_limpio_y_timeout() {
        let clave = format!("FIBER_SECRET_NATIVE_{}", std::process::id());
        std::env::set_var(&clave, "secreto");
        let mut sol = solicitud("/bin/sh", &["-c", "printf '%s|' \"$0\"; /usr/bin/env", "marcador"]);
        sol.modo = ModoAislamiento::NativoDelAgente;
        let salida = AislamientoMacOs.ejecutar(&sol).unwrap();
        std::env::remove_var(&clave);
        assert!(salida.stdout.starts_with("marcador|"), "{}", salida.stdout);
        assert!(!salida.stdout.contains(&clave));
        sol.args = vec!["-c".into(), "sleep 30".into()];
        sol.timeout_ms = Some(100);
        assert!(AislamientoMacOs.ejecutar(&sol).unwrap_err().contains("TIMEOUT"));
    }

    #[test]
    fn limita_salida_total() {
        let mut sol = solicitud("/usr/bin/yes", &[]);
        sol.timeout_ms = Some(5000);
        assert_eq!(AislamientoMacOs.ejecutar(&sol).unwrap_err(), "OUTPUT_LIMIT");
    }

    #[test]
    fn perfil_seatbelt_niega_escritura_global_y_permite_worktree() {
        let sol = SolicitudAislada {
            programa: "/bin/echo".into(),
            args: vec!["hola".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![PathBuf::from("/tmp/worktree-1")],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None,
        };
        let perfil = construir_perfil_seatbelt(&sol);
        assert!(perfil.contains("(deny file-write*)"));
        for dispositivo in ["(literal \"/dev/null\")", "(literal \"/dev/tty\")", "(regex #\"^/dev/fd/\")"] {
            assert!(perfil.contains(&format!("(allow file-write* {dispositivo})")));
        }
        assert!(perfil.contains("(allow file-write* (subpath \"/tmp/worktree-1\"))"));
        assert!(perfil.contains("(deny network*)"));
    }

    #[test]
    fn perfil_agy_bloquea_security_en_ambos_casos() {
        let mut sol = SolicitudAislada {
            programa: "/bin/true".into(),
            args: vec![],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: true,
            modo: ModoAislamiento::TokenRestringidoAgy,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None,
        };
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));

        sol.permitir_llavero_agy = true;
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));
    }

    #[test]
    fn ejecuta_comando_benigno_bajo_sandbox_exec() {
        let sol = SolicitudAislada {
            programa: "/bin/echo".into(),
            args: vec!["fiber-macos-ok".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None,
        };
        let res = AislamientoMacOs.ejecutar(&sol).expect("debe ejecutar echo");
        assert_eq!(res.exit_code, 0);
        assert_eq!(res.stdout.trim(), "fiber-macos-ok");
    }

    #[test]
    fn cancelar_mata_proceso_sleep_rapido_sin_esperar() {
        use std::sync::Arc;
        use std::time::Instant;

        let sol = SolicitudAislada {
            programa: "/bin/sleep".into(),
            args: vec!["30".into()],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![],
            timeout_ms: None,
        };
        let cancelado = Arc::new(AtomicBool::new(false));
        let c_hilo = cancelado.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            c_hilo.store(true, Ordering::SeqCst);
        });

        let inicio = Instant::now();
        let err = AislamientoMacOs.ejecutar_cancelable(&sol, &cancelado).unwrap_err();
        assert_eq!(err, "CANCELLED");
        assert!(inicio.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn stdin_abierto_del_padre_no_bloquea_al_agente() {
        use std::time::Instant;

        if std::env::var_os("FIBER_TEST_STDIN_ABIERTO").is_some() {
            let sol = SolicitudAislada {
                programa: "/bin/cat".into(),
                args: vec![],
                cwd: PathBuf::from("/tmp"),
                lectura_rx: vec![],
                escritura_rw: vec![],
                permitir_red: false,
                modo: ModoAislamiento::ContenedorEstricto,
                denegadas: vec![], permitir_llavero_agy: false,
                env: vec![],
            timeout_ms: None,
            };
            for resultado in [
                AislamientoMacOs.ejecutar(&sol),
                AislamientoMacOs.ejecutar_cancelable(&sol, &AtomicBool::new(false)),
            ] {
                let salida = resultado.expect("cat debe terminar al leer EOF");
                assert_eq!(salida.exit_code, 0);
                assert!(salida.stdout.is_empty());
            }
            return;
        }

        let mut hijo = Command::new(std::env::current_exe().unwrap())
            .arg("stdin_abierto_del_padre_no_bloquea_al_agente")
            .env("FIBER_TEST_STDIN_ABIERTO", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let inicio = Instant::now();
        loop {
            if let Some(estado) = hijo.try_wait().unwrap() {
                assert!(estado.success());
                break;
            }
            if inicio.elapsed() > Duration::from_secs(3) {
                hijo.kill().unwrap();
                hijo.wait().unwrap();
                panic!("el agente quedó bloqueado por stdin abierto");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
