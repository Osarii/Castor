use super::ArchivoAportado;
use std::{fs, path::{Path, PathBuf}};

/// `ruta` es relativa a `.quimera/aportes/`, como fija el contrato.
pub fn ruta_aporte(copia: &Path, ruta: &str) -> Result<PathBuf, String> {
    if crate::secretos::contiene(ruta) { return Err("MODULOS_RUTA: la ruta contiene un secreto".into()); }
    if !crate::scope_audit::ruta_relativa_valida(ruta) {
        return Err("MODULOS_RUTA: el aporte debe estar dentro de .quimera/aportes/".into());
    }
    crate::scope_audit::ruta_segura(copia, &format!(".quimera/aportes/{ruta}"))
}

pub fn escribir(copia: &Path, archivo: &ArchivoAportado) -> Result<(), String> {
    let ruta = ruta_aporte(copia, &archivo.ruta)?;
    fs::create_dir_all(ruta.parent().ok_or("MODULOS_RUTA: falta directorio")?)
        .map_err(|e| format!("MODULOS_APORTE: {e}"))?;
    // Volver a validar después de crear los padres; nunca seguir enlaces preexistentes.
    let ruta = ruta_aporte(copia, &archivo.ruta)?;
    if let Ok(meta) = fs::symlink_metadata(&ruta) {
        #[cfg(unix)] {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() > 1 { return Err("MODULOS_APORTE: no se permiten enlaces físicos".into()); }
        }
        if !meta.is_file() { return Err("MODULOS_APORTE: se requiere un archivo regular".into()); }
    }
    // Reemplazar la entrada evita escribir a través de un enlace físico en Windows.
    let temporal = ruta.with_file_name(format!(".aporte-{}", uuid::Uuid::new_v4()));
    let resultado = (|| {
        use std::io::Write;
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&temporal).map_err(|e| e.to_string())?;
        f.write_all(crate::secretos::redactar(&archivo.contenido).as_bytes()).map_err(|e| e.to_string())?;
        drop(f);
        ruta_aporte(copia, &archivo.ruta)?;
        fs::rename(&temporal, ruta).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_file(temporal);
    resultado.map_err(|e| format!("MODULOS_APORTE: {e}"))
}
