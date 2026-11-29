use std::{path::Path, process::Command};

pub fn ejecutar(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(root).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(["--no-optional-locks", "--literal-pathspecs", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-c", "diff.ignoreSubmodules=all"])
        .args(args);
    for key in ["SYSTEMROOT", "USERPROFILE"] { if let Some(v) = std::env::var_os(key) { cmd.env(key, v); } }
    let (ok, texto, _) = fiber_rs::safe_git::ejecutar_limitado(&mut cmd, "Git")?;
    if !ok { return Err("No se pudieron leer los cambios de Git en este proyecto.".into()); }
    if texto.len() >= 1024 * 1024 { return Err("Demasiados cambios para el inspector. Reduce el alcance del proyecto.".into()); }
    Ok(texto)
}
pub fn validar(root: &Path) -> Result<(), String> {
    let top = ejecutar(root, &["rev-parse", "--show-toplevel"])?;
    if std::fs::canonicalize(top.trim()).map_err(|_| "Repositorio no disponible")? != root { return Err("La carpeta del proyecto debe ser la raíz de su repositorio Git.".into()); }
    Ok(())
}
