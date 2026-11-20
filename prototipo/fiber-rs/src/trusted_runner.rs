//! Ejecutor confiable de comandos de verificación (port de `src/trusted-runner.mjs`).
//! Solo ejecuta comandos explícitamente permitidos dentro de una raíz autorizada.

use std::path::Path;
use std::process::Command;

pub const COMANDOS_PERMITIDOS_DEFECTO: &[&str] = &["true", "false", "cargo", "git", "echo"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoComando {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Verifica que `cwd` esté contenido dentro de `allowed_root` (usando rutas canónicas).
pub fn verificar_cwd_en_raiz(cwd: &Path, allowed_root: &Path) -> Result<(), String> {
    let cwd_real = std::fs::canonicalize(cwd)
        .map_err(|e| format!("TRUSTED_CWD_INVALID: {e}"))?;
    let root_real = std::fs::canonicalize(allowed_root)
        .map_err(|e| format!("TRUSTED_ROOT_INVALID: {e}"))?;
    if !cwd_real.starts_with(&root_real) {
        return Err("TRUSTED_CWD_ESCAPE: el directorio de trabajo escapa de la raíz permitida".into());
    }
    Ok(())
}

/// Ejecuta un comando cuya cabeza esté en `permitidos`, con entorno limpio y `cwd` validado.
pub fn ejecutar_verificacion(
    argv: &[&str],
    cwd: &Path,
    allowed_root: &Path,
    permitidos: &[&str],
) -> Result<ResultadoComando, String> {
    let (&programa, args) = argv
        .split_first()
        .ok_or_else(|| "TRUSTED_EMPTY_ARGV: comando vacío".to_string())?;

    if !permitidos.contains(&programa) {
        return Err(format!("TRUSTED_COMMAND_DENIED: comando '{programa}' no permitido"));
    }

    verificar_cwd_en_raiz(cwd, allowed_root)?;

    let salida = Command::new(programa)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("LANG", "C")
        .output()
        .map_err(|e| format!("TRUSTED_EXEC_FAILED: {e}"))?;

    Ok(ResultadoComando {
        exit_code: salida.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&salida.stdout).to_string(),
        stderr: String::from_utf8_lossy(&salida.stderr).to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn ejecuta_comando_en_lista_blanca_y_rechaza_desconocidos() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-tr-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        #[cfg(unix)]
        let (orden, esperado): (&[&str], &str) = (&["echo", "verificacion-ok"], "verificacion-ok");
        // En Windows `echo` no es un ejecutable: se usa git, que sí lo es.
        #[cfg(windows)]
        let (orden, esperado): (&[&str], &str) = (&["git", "--version"], "git version");
        let ok = ejecutar_verificacion(
            orden,
            &dir,
            &dir,
            COMANDOS_PERMITIDOS_DEFECTO,
        )
        .unwrap();
        assert_eq!(ok.exit_code, 0);
        assert!(ok.stdout.trim().starts_with(esperado));

        let denegado = ejecutar_verificacion(
            &["rm", "-rf", "/"],
            &dir,
            &dir,
            COMANDOS_PERMITIDOS_DEFECTO,
        );
        assert!(denegado.unwrap_err().contains("TRUSTED_COMMAND_DENIED"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_cwd_fuera_de_raiz_permitida() {
        let base = std::env::temp_dir().join(format!("fiber-rs-tr-root-{}", Uuid::new_v4()));
        let fuera = std::env::temp_dir().join(format!("fiber-rs-tr-out-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&fuera).unwrap();

        let err = ejecutar_verificacion(&["true"], &fuera, &base, COMANDOS_PERMITIDOS_DEFECTO);
        assert!(err.unwrap_err().contains("TRUSTED_CWD_ESCAPE"));

        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&fuera);
    }
}
