use std::{fs, path::{Component, Path, PathBuf}};

pub fn secreto(ruta: &Path) -> bool {
    ruta.components().any(|c| {
        let n = c.as_os_str().to_string_lossy().to_ascii_lowercase();
        n.starts_with(".env") || n.starts_with("credentials.") || n.starts_with("secrets.") || n.starts_with("service-account") || matches!(n.as_str(), ".git" | ".ssh" | ".aws" | ".azure" | ".codex" | ".claude" | ".gemini" | ".gnupg" | "credentials" | "auth.json" | "token.json" | "id_rsa" | "id_ed25519" | "id_ecdsa" | "id_dsa" | ".npmrc" | ".netrc" | ".pypirc") || [".pem", ".key", ".p12", ".pfx", ".keystore", ".jks"].iter().any(|ext| n.ends_with(ext))
    })
}
pub fn raiz(repo: &str) -> Result<PathBuf, String> {
    if repo.trim().is_empty() { return Err("Configura la carpeta del proyecto.".into()); }
    let root = fs::canonicalize(repo).map_err(|_| "Proyecto no disponible")?;
    if secreto(&root) { return Err("La carpeta del proyecto está dentro de una ubicación protegida.".into()); }
    if !root.is_dir() { return Err("El proyecto debe ser una carpeta".into()); }
    Ok(root)
}
pub fn resolver(root: &Path, relativa: &str, borrado: bool) -> Result<PathBuf, String> {
    let rel = Path::new(relativa);
    if rel.is_absolute() || rel.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) { return Err("Ruta fuera del proyecto".into()); }
    if secreto(rel) { return Err("Archivo protegido: puede contener secretos. No se muestra su contenido.".into()); }
    let ruta = root.join(rel);
    // También se valida el destino físico de enlaces interiores, y los padres de archivos borrados.
    let fisica = if borrado && !ruta.exists() {
        fs::canonicalize(ruta.parent().ok_or("Ruta inválida")?).map_err(|_| "Carpeta no disponible")?.join(ruta.file_name().ok_or("Ruta inválida")?)
    } else { fs::canonicalize(&ruta).map_err(|_| "Archivo no disponible")? };
    let interior = fisica.strip_prefix(root).map_err(|_| "Enlace fuera del proyecto")?;
    if secreto(interior) { return Err("El enlace apunta a un archivo protegido que puede contener secretos.".into()); }
    // No se siguen enlaces en lectura: evita abrir dispositivos o destinos que cambian entre operaciones.
    let mut parte = root.to_path_buf();
    for c in rel.components() {
        parte.push(c);
        if fs::symlink_metadata(&parte).is_ok_and(|m| m.file_type().is_symlink()) { return Err("Enlace simbólico: por seguridad no se abre desde el inspector.".into()); }
    }
    Ok(fisica)
}
