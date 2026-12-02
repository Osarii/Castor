//! Credencial de Quimera para Claude sin acceso al llavero.
use std::fs::OpenOptions;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

pub(crate) const ARCHIVO: &str = "oauth-token";
const LIMITE: u64 = 8192;

pub(crate) fn leer(dir: &Path) -> Option<String> {
    let archivo = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(dir.join(ARCHIVO))
        .ok()?;
    // Se comprueba el descriptor abierto para evitar carreras al reemplazar la ruta.
    let meta = archivo.metadata().ok()?;
    if !meta.is_file() || meta.mode() & 0o7777 != 0o600 || meta.uid() != unsafe { libc::geteuid() } {
        return None;
    }
    let mut contenido = String::new();
    archivo.take(LIMITE + 1).read_to_string(&mut contenido).ok()?;
    let token = contenido.trim();
    if contenido.len() as u64 > LIMITE || token.is_empty() || token.contains(['\0', '\r', '\n']) {
        return None;
    }
    Some(token.to_owned())
}
