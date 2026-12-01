use super::*;
use crate::objetivos_store::{BloqueoArchivo, JsonObjetivosStore};
use std::{fs, path::PathBuf, sync::Mutex};
static CERROJO: Mutex<()> = Mutex::new(());
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Documento { version: u8, pub activo: bool, pub respuestas: Vec<Respuesta> }
fn ruta(data: &Path, repo: &Path) -> Result<PathBuf, String> {
    let comun = super::super::directorio::lectura::comun(repo)?;
    use sha2::{Digest, Sha256};
    Ok(data.join("seguridad").join(format!("{:x}.json", Sha256::digest(comun.to_string_lossy().as_bytes()))))
}
fn leer_ruta(data: &Path, ruta: &Path) -> Result<Documento, String> {
    for p in [data, ruta.parent().ok_or("Falta carpeta de seguridad")?, ruta] {
        match fs::symlink_metadata(p) {
            Ok(m) if m.file_type().is_symlink() || (p == ruta && !m.is_file()) || (p != ruta && !m.is_dir()) => return Err("Almacén de seguridad inválido".into()),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err("No se pudo leer seguridad".into()),
            _ => {}
        }
    }
    if !ruta.try_exists().map_err(|_| "No se pudo leer seguridad")? { return Ok(Documento { version: 1, activo: false, respuestas: vec![] }); }
    let d: Documento = serde_json::from_slice(&super::super::almacen::leer_limitado(ruta, 128 * 1024)?)
        .map_err(|_| "Seguridad dañada; se conserva el archivo")?;
    if d.version != 1 || d.respuestas.len() > 100 || d.respuestas.iter().any(|r| !paquetes::valido(&r.paquete)) { return Err("Datos de seguridad inválidos".into()); }
    Ok(d)
}
pub fn leer(data: &Path, repo: &Path) -> Result<Documento, String> {
    match fs::symlink_metadata(data.join("seguridad")) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Documento { version: 1, activo: false, respuestas: vec![] }),
        Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {},
        _ => return Err("Carpeta de seguridad inválida o inaccesible".into()),
    }
    leer_ruta(data, &ruta(data, repo)?)
}
pub fn cambiar(data: &Path, repo: &Path, f: impl FnOnce(&mut Documento) -> Result<(), String>) -> Result<Documento, String> {
    let _hilo = CERROJO.lock().map_err(|_| "Seguridad ocupada")?;
    let ruta = ruta(data, repo)?;
    leer_ruta(data, &ruta)?;
    let _bloqueo = BloqueoArchivo::adquirir(&ruta.with_extension("lock"))?;
    let mut d = leer_ruta(data, &ruta)?;
    f(&mut d)?;
    if d.respuestas.len() > 100 || d.respuestas.iter().any(|r| !paquetes::valido(&r.paquete)) { return Err("Respuesta de seguridad inválida".into()); }
    let bytes = serde_json::to_vec(&d).map_err(|_| "No se pudo guardar seguridad")?;
    if bytes.len() > 128 * 1024 { return Err("Seguridad supera 128 KiB".into()); }
    JsonObjetivosStore::escribir_atomico(&ruta, &bytes)?;
    Ok(d)
}
