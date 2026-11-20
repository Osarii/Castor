//! Implementación de aislamiento en macOS mediante `sandbox-exec` (Seatbelt)
//! y acceso opt-in al llavero vía `/usr/bin/security` solo para Antigravity.

use std::process::Command;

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
            .current_dir(&solicitud.cwd);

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
}
