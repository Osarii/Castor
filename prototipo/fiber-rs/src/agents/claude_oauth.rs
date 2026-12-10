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

/// Guarda el token de `claude setup-token` en la carpeta del perfil con permisos 0600.
/// Acepta el token copiado en varias líneas; nunca lo devuelve ni lo registra.
pub fn guardar(dir: &Path, token: &str) -> Result<(), String> {
    use std::io::Write;
    let token: String = token.chars().filter(|c| !c.is_whitespace()).collect();
    if token.len() < 80 {
        return Err(format!("El token parece incompleto ({} caracteres; uno completo tiene unos 108). Cópialo entero y vuelve a intentarlo.", token.len()));
    }
    if token.len() as u64 > LIMITE || token.chars().any(|c| c.is_control()) {
        return Err("El token supera el tamaño permitido o tiene caracteres no válidos.".into());
    }
    let meta = std::fs::symlink_metadata(dir).map_err(|_| "La carpeta de la cuenta no existe.")?;
    if !meta.is_dir() {
        return Err("La carpeta de la cuenta no es válida.".into());
    }
    let temporal = dir.join(format!(".{ARCHIVO}.{}", uuid::Uuid::new_v4().simple()));
    let resultado = (|| {
        let mut archivo = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&temporal)
            .map_err(|_| "No se pudo escribir el token en la carpeta de la cuenta.")?;
        archivo.write_all(token.as_bytes()).and_then(|_| archivo.sync_all()).map_err(|_| "No se pudo escribir el token.")?;
        std::fs::rename(&temporal, dir.join(ARCHIVO)).map_err(|_| "No se pudo guardar el token.")?;
        Ok::<(), &str>(())
    })();
    if resultado.is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
    resultado.map_err(str::to_owned)?;
    leer(dir).map(|_| ()).ok_or_else(|| "El token se guardó, pero no se pudo verificar.".into())
}

#[cfg(test)]
mod pruebas_guardar {
    use super::*;
    #[test]
    fn guarda_con_0600_une_lineas_y_rechaza_tokens_cortos() {
        let dir = std::env::temp_dir().join(format!("claude-oauth-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(guardar(&dir, "corto").is_err());
        let token = "a".repeat(60) + "\n" + &"b".repeat(48);
        guardar(&dir, &token).unwrap();
        assert_eq!(leer(&dir).unwrap(), "a".repeat(60) + &"b".repeat(48));
        assert_eq!(std::fs::metadata(dir.join(ARCHIVO)).unwrap().mode() & 0o777, 0o600);
        guardar(&dir, &"c".repeat(108)).unwrap();
        assert_eq!(leer(&dir).unwrap(), "c".repeat(108));
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
