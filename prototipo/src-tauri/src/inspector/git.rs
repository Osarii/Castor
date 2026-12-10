use std::{path::Path, process::Command};

fn comando(root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    crate::asistente_proceso::ocultar_ventana(&mut cmd);
    cmd.current_dir(root).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(["--no-optional-locks", "--literal-pathspecs", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-c", "diff.ignoreSubmodules=all"])
        .args(args);
    for key in ["SYSTEMROOT", "USERPROFILE"] { if let Some(v) = std::env::var_os(key) { cmd.env(key, v); } }
    cmd
}

pub fn ejecutar(root: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = comando(root, args);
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


pub fn binario(root: &Path, objeto: &str, maximo: u64) -> Result<Vec<u8>, String> {
    use std::{io::Read, process::Stdio};
    let mut hijo = comando(root, &["cat-file", "blob", objeto])
        .stdout(Stdio::piped()).stderr(Stdio::null()).stdin(Stdio::null())
        .spawn().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let lectura = hijo.stdout.take().expect("salida configurada").take(maximo + 1).read_to_end(&mut bytes);
    if lectura.is_err() || bytes.len() as u64 > maximo {
        let _ = hijo.kill();
        let _ = hijo.wait();
        return Err("La imagen supera el límite de vista previa o no está disponible.".into());
    }
    if !hijo.wait().map_err(|e| e.to_string())?.success() {
        return Err("Esta versión del archivo no está disponible.".into());
    }
    Ok(bytes)
}
