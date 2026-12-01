use super::*;
use crate::objetivos_store::{BloqueoArchivo, JsonObjetivosStore};
use std::{fs, sync::Mutex};
static CERROJO: Mutex<()> = Mutex::new(());
const MAX: usize = 128 * 1024;

fn ruta(data: &Path) -> PathBuf { data.join("cupos").join("estado.json") }
fn segura(data: &Path) -> Result<PathBuf, String> {
    let ruta = ruta(data);
    for p in [data, ruta.parent().unwrap(), &ruta, &ruta.with_extension("lock")] {
        match fs::symlink_metadata(p) {
            Ok(m) if m.file_type().is_symlink() || (p != ruta && p != ruta.with_extension("lock") && !m.is_dir()) => return Err("Almacén de cupos inválido".into()),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.to_string()),
            _ => (),
        }
    }
    Ok(ruta)
}
pub(super) fn leer(data: &Path) -> Result<Estado, String> {
    let ruta = segura(data)?;
    if !ruta.try_exists().map_err(|e| e.to_string())? { return Ok(Estado::default()); }
    let d: Estado = serde_json::from_slice(&super::super::almacen::leer_limitado(&ruta, MAX)?)
        .map_err(|_| "Cupos dañados; se conserva el archivo".to_string())?;
    d.validar()?;
    Ok(d)
}
pub(super) fn cambiar(data: &Path, f: impl FnOnce(&mut Estado) -> Result<(), String>) -> Result<Estado, String> {
    let _hilo = CERROJO.lock().map_err(|_| "Almacén de cupos ocupado")?;
    let ruta = segura(data)?;
    let _archivo = BloqueoArchivo::adquirir(&ruta.with_extension("lock"))?;
    let mut d = leer(data)?;
    f(&mut d)?;
    d.validar()?;
    let bytes = serde_json::to_vec(&d).map_err(|e| e.to_string())?;
    if bytes.len() > MAX { return Err("Cupos supera 128 KiB".into()); }
    JsonObjetivosStore::escribir_atomico(&ruta, &bytes)?;
    Ok(d)
}
