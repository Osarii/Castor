//! Operaciones Git seguras con entorno limpio (port de `src/safe-git.mjs`).

use std::path::Path;
use std::process::Command;

/// Ejecuta `git` en `cwd` con un entorno mínimo controlado, sin heredar variables peligrosas.
pub fn git_seguro(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(cwd)
        .args(args)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CONFIG_NOSYSTEM", "1");

    let salida = cmd
        .output()
        .map_err(|e| format!("ORCH_GIT_EXEC: no se pudo ejecutar git: {e}"))?;

    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_string();
        return Err(format!("ORCH_GIT_FAILED ({}): {stderr}", salida.status));
    }
    Ok(String::from_utf8_lossy(&salida.stdout).trim().to_string())
}

/// Valida que un texto sea un SHA hexadecimal de Git de 40 caracteres.
pub fn es_sha_git(texto: &str) -> bool {
    texto.len() == 40 && texto.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Devuelve el SHA actual de `HEAD` en el repositorio indicado.
pub fn head_sha(repo: &Path) -> Result<String, String> {
    let sha = git_seguro(repo, &["rev-parse", "HEAD"])?;
    if !es_sha_git(&sha) {
        return Err(format!("ORCH_GIT_SHA: salida inválida '{sha}'"));
    }
    Ok(sha)
}

/// Lista los archivos modificados o sin seguimiento respecto a `HEAD`.
pub fn archivos_modificados(repo: &Path) -> Result<Vec<String>, String> {
    let salida = git_seguro(repo, &["status", "--porcelain", "-uall"])?;
    let mut lista = Vec::new();
    for linea in salida.lines() {
        if linea.len() >= 4 {
            let ruta = linea[3..].trim();
            if !ruta.is_empty() {
                lista.push(ruta.to_string());
            }
        }
    }
    Ok(lista)
}

/// Inicializa un repositorio desechable limpio con un commit inicial vacío.
pub fn inicializar_repo_desechable(ruta: &Path) -> Result<String, String> {
    std::fs::create_dir_all(ruta)
        .map_err(|e| format!("ORCH_REPO_MKDIR: no se pudo crear directorio: {e}"))?;
    git_seguro(ruta, &["init", "-b", "main"])?;
    git_seguro(ruta, &["config", "user.name", "Castor Fiber"])?;
    git_seguro(ruta, &["config", "user.email", "fiber@local.invalid"])?;
    git_seguro(ruta, &["commit", "--allow-empty", "-m", "Base inicial"])?;
    head_sha(ruta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn inicializa_repo_desechable_y_detecta_archivos_modificados() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-git-{}", Uuid::new_v4()));
        let sha = inicializar_repo_desechable(&dir).expect("debe inicializar repo");
        assert!(es_sha_git(&sha));
        assert!(archivos_modificados(&dir).unwrap().is_empty());

        std::fs::write(dir.join("hola.txt"), "prueba").unwrap();
        let modifs = archivos_modificados(&dir).unwrap();
        assert_eq!(modifs, vec!["hola.txt"]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_sha_invalido() {
        assert!(!es_sha_git("corto"));
        assert!(!es_sha_git("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
    }
}
