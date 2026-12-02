//! Ejecutor confiable de comandos de verificación (port de `src/trusted-runner.mjs`).
//! Solo ejecuta comandos explícitamente permitidos dentro de una raíz autorizada.

use std::path::Path;
use std::process::Command;

pub const COMANDOS_PERMITIDOS_DEFECTO: &[&str] = &["true", "false", "cargo", "git", "echo"];

/// Un argv literal: los operadores, expansiones y comillas de shell no se interpretan.
pub fn argv_pruebas(comando: &str) -> Result<Vec<String>, String> {
    if comando.chars().any(|c| !(c.is_ascii_alphanumeric() || " /._-:=@+,".contains(c))) {
        return Err("El comando de pruebas debe ser un ejecutable con argumentos, sin operadores ni expansiones de shell".into());
    }
    let argv: Vec<String> = comando.split_whitespace().map(str::to_owned).collect();
    if argv.is_empty() { return Err("Falta el comando de pruebas".into()); }
    Ok(argv)
}

/// Comandos que puede proponer el planificador, con opciones de pruebas acotadas.
pub fn validar_pruebas_planificador(comando: &str) -> Result<(), String> {
    let argv = argv_pruebas(comando)?;
    let args: Vec<_> = argv.iter().map(String::as_str).collect();
    let (resto, flags): (&[&str], &[&str]) = match args.as_slice() {
        ["cargo", "test", resto @ ..] => (resto, &["--offline", "--locked", "--frozen", "--workspace", "--all-targets", "--all-features", "--no-default-features", "--lib", "--bins", "--tests", "--benches", "--doc", "--release", "--quiet", "-q", "--package", "-p", "--test", "--bin", "--features"]),
        ["bun", "test", resto @ ..] | ["bun", "run", "test", resto @ ..] | ["bun", "--bun", "run", "test", resto @ ..] =>
            (resto, &["--timeout", "--bail", "--coverage", "--only", "--todo", "--test-name-pattern", "-t"]),
        _ => return Err("Indica cargo test, bun test o bun run test sin shell ni descargas en Avanzado".into()),
    };
    if resto.iter().any(|a| a.starts_with('-') && !flags.contains(a)) {
        return Err("El comando incluye una opción de pruebas no autorizada".into());
    }
    Ok(())
}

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
    fn pruebas_sin_shell_y_planificador_con_lista_positiva() {
        for comando in ["cargo test --offline", "bun test", "bun --bun run test", "cargo test -p fiber-rs --lib"] {
            assert!(validar_pruebas_planificador(comando).is_ok(), "{comando}");
            assert!(!argv_pruebas(comando).unwrap().iter().any(|a| a == "sh" || a == "cmd"));
        }
        for comando in ["", "rm archivo", "sh -c true", "cargo run", "bun x paquete", "bun test; id", "bun test && id", "bun test | cat", "bun test $(id)", "bun test >archivo", "bun test\nid", "cargo test --config runner=malicioso", "bun test --preload archivo", "bun test --eval codigo"] {
            assert!(validar_pruebas_planificador(comando).is_err(), "{comando}");
        }
    }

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
