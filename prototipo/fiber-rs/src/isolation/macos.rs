//! Implementación de aislamiento en macOS mediante `sandbox-exec` (Seatbelt)
//! y acceso opt-in al llavero vía `/usr/bin/security` solo para Antigravity.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::isolation::{Aislamiento, ModoAislamiento, SalidaAislada, SolicitudAislada};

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
    ];

    for ruta in &solicitud.escritura_rw {
        let s = escapar_sb(&ruta.to_string_lossy());
        lineas.push(format!("(allow file-write* (subpath \"{s}\"))"));
    }

    if !solicitud.permitir_red {
        lineas.push("(deny network*)".to_string());
    }

    if solicitud.modo == ModoAislamiento::TokenRestringidoAgy && !solicitud.permitir_llavero_agy {
        lineas.push("(deny process-exec (literal \"/usr/bin/security\"))".to_string());
    }

    lineas.join("\n")
}

impl Aislamiento for AislamientoMacOs {
    fn nombre(&self) -> &'static str {
        "macos-sandbox-exec"
    }

    fn ejecutar(&self, solicitud: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let perfil = construir_perfil_seatbelt(solicitud);
        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-p")
            .arg(&perfil)
            .arg(&solicitud.programa)
            .args(&solicitud.args)
            .current_dir(&solicitud.cwd)
            .stdin(Stdio::null());

        for (k, v) in &solicitud.env {
            cmd.env(k, v);
        }

        let salida = cmd
            .output()
            .map_err(|e| format!("MACOS_SANDBOX_EXEC: no se pudo lanzar sandbox-exec: {e}"))?;

        Ok(SalidaAislada {
            exit_code: salida.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&salida.stdout).to_string(),
            stderr: String::from_utf8_lossy(&salida.stderr).to_string(),
        })
    }

    fn ejecutar_cancelable(
        &self,
        solicitud: &SolicitudAislada,
        cancelado: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        if cancelado.load(Ordering::SeqCst) {
            return Err("CANCELLED".into());
        }
        let perfil = construir_perfil_seatbelt(solicitud);
        let mut cmd = Command::new("/usr/bin/sandbox-exec");
        cmd.arg("-p")
            .arg(&perfil)
            .arg(&solicitud.programa)
            .args(&solicitud.args)
            .current_dir(&solicitud.cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);

        for (k, v) in &solicitud.env {
            cmd.env(k, v);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("MACOS_SANDBOX_EXEC: no se pudo lanzar sandbox-exec: {e}"))?;
        let pid = child.id();

        loop {
            if cancelado.load(Ordering::SeqCst) {
                let _ = Command::new("/bin/kill")
                    .args(["-KILL", &format!("-{pid}")])
                    .output();
                let _ = child.kill();
                let _ = child.wait();
                return Err("CANCELLED".into());
            }
            match child.try_wait() {
                Ok(Some(status)) => {
                    let mut stdout_buf = Vec::new();
                    let mut stderr_buf = Vec::new();
                    if let Some(mut out) = child.stdout.take() {
                        let _ = out.read_to_end(&mut stdout_buf);
                    }
                    if let Some(mut err) = child.stderr.take() {
                        let _ = err.read_to_end(&mut stderr_buf);
                    }
                    return Ok(SalidaAislada {
                        exit_code: status.code().unwrap_or(-1),
                        stdout: String::from_utf8_lossy(&stdout_buf).to_string(),
                        stderr: String::from_utf8_lossy(&stderr_buf).to_string(),
                    });
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(15)),
                Err(e) => return Err(format!("MACOS_SANDBOX_WAIT: {e}")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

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
            permitir_llavero_agy: false,
            env: vec![],
        };
        let perfil = construir_perfil_seatbelt(&sol);
        assert!(perfil.contains("(deny file-write*)"));
        assert!(perfil.contains("(allow file-write* (subpath \"/tmp/worktree-1\"))"));
        assert!(perfil.contains("(deny network*)"));
    }

    #[test]
    fn perfil_agy_bloquea_security_sin_opt_in() {
        let mut sol = SolicitudAislada {
            programa: "/bin/true".into(),
            args: vec![],
            cwd: PathBuf::from("/tmp"),
            lectura_rx: vec![],
            escritura_rw: vec![],
            permitir_red: true,
            modo: ModoAislamiento::TokenRestringidoAgy,
            permitir_llavero_agy: false,
            env: vec![],
        };
        assert!(construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));

        sol.permitir_llavero_agy = true;
        assert!(!construir_perfil_seatbelt(&sol).contains("/usr/bin/security"));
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
            permitir_llavero_agy: false,
            env: vec![],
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
            permitir_llavero_agy: false,
            env: vec![],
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
                permitir_llavero_agy: false,
                env: vec![],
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
