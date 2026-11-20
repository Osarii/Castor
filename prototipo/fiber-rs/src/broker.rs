//! Broker de comandos con validación de raíz permitida y límite de salida
//! (port de `src/broker.mjs`).

use std::path::Path;
use std::process::Command;

pub const OUTPUT_LIMIT_DEFECTO: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoBroker {
    pub outcome: String,
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

/// Ejecuta `argv` dentro de `cwd` (verificando que esté contenido en `allowed_root`)
/// con límite de bytes en salida y entorno limpio.
pub fn run_command(
    argv: &[String],
    cwd: &Path,
    allowed_root: &Path,
    max_output_bytes: usize,
) -> Result<ResultadoBroker, String> {
    let (programa, args) = argv
        .split_first()
        .ok_or_else(|| "BROKER_EMPTY_ARGV: comando vacío".to_string())?;

    let cwd_real = std::fs::canonicalize(cwd)
        .map_err(|e| format!("BROKER_CWD_INVALID: {e}"))?;
    let root_real = std::fs::canonicalize(allowed_root)
        .map_err(|e| format!("BROKER_ROOT_INVALID: {e}"))?;
    if !cwd_real.starts_with(&root_real) {
        return Err("BROKER_CWD_ESCAPE: cwd fuera de la raíz permitida".into());
    }

    let salida = Command::new(programa)
        .args(args)
        .current_dir(&cwd_real)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("LANG", "C")
        .output()
        .map_err(|e| format!("BROKER_EXEC_FAILED: {e}"))?;

    let limite = if max_output_bytes == 0 {
        OUTPUT_LIMIT_DEFECTO
    } else {
        max_output_bytes
    };
    let mut truncated = false;
    let stdout_bytes = if salida.stdout.len() > limite {
        truncated = true;
        &salida.stdout[..limite]
    } else {
        &salida.stdout[..]
    };
    let stderr_bytes = if salida.stderr.len() > limite {
        truncated = true;
        &salida.stderr[..limite]
    } else {
        &salida.stderr[..]
    };

    let code = salida.status.code().unwrap_or(-1);
    let outcome = if code == 0 { "COMPLETED" } else { "FAILED" }.to_string();

    Ok(ResultadoBroker {
        outcome,
        code,
        stdout: String::from_utf8_lossy(stdout_bytes).to_string(),
        stderr: String::from_utf8_lossy(stderr_bytes).to_string(),
        truncated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn ejecuta_comando_y_trunca_salida_si_excede_limite() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-brk-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        #[cfg(unix)]
        let orden: [String; 2] = ["echo".into(), "0123456789abcdef".into()];
        // En Windows `echo` no es un ejecutable: se usa git, que sí lo es.
        #[cfg(windows)]
        let orden: [String; 2] = ["git".into(), "--version".into()];
        let res = run_command(
            &orden,
            &dir,
            &dir,
            5,
        )
        .unwrap();
        assert_eq!(res.outcome, "COMPLETED");
        assert!(res.truncated);
        assert_eq!(res.stdout.len(), 5);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
