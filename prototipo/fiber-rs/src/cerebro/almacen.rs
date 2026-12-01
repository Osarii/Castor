use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::{Path, PathBuf}, sync::Mutex};
use crate::objetivos_store::{BloqueoArchivo, JsonObjetivosStore};
use super::notas::Nota;
const MAX_ARCHIVO: usize = 512 * 1024;
pub const MAX_NOTAS: usize = 200;
static CERROJO: Mutex<()> = Mutex::new(());
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Documento { pub version: u8, pub activo: bool, pub notas: Vec<Nota> }

pub fn leer_limitado(ruta: &Path, max: usize) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(ruta).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > max as u64 { return Err("Archivo inválido o demasiado grande".into()); }
    let mut bytes = Vec::new();
    fs::File::open(ruta).map_err(|e| e.to_string())?.take(max as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > max { return Err("Archivo demasiado grande".into()); }
    Ok(bytes)
}
pub fn ruta(data: &Path, repo: &Path) -> Result<PathBuf, String> {
    let comun = crate::safe_git::git_seguro(repo, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    let comun = fs::canonicalize(comun.trim()).map_err(|_| "No se pudo identificar el proyecto")?;
    Ok(data.join(format!("{:x}.json", Sha256::digest(comun.to_string_lossy().as_bytes()))))
}
fn segura(data: &Path, ruta: &Path) -> Result<(), String> {
    if let Ok(m) = fs::symlink_metadata(data) { if !m.is_dir() || m.file_type().is_symlink() { return Err("Carpeta de memoria inválida".into()); } }
    if let Ok(m) = fs::symlink_metadata(ruta) { if !m.is_file() || m.file_type().is_symlink() { return Err("Archivo de memoria inválido".into()); } }
    Ok(())
}
pub fn leer(data: &Path, ruta: &Path) -> Result<Documento, String> {
    segura(data, ruta)?;
    if !ruta.try_exists().map_err(|e| e.to_string())? { return Ok(Documento { version: 1, ..Default::default() }); }
    let mut d: Documento = serde_json::from_slice(&leer_limitado(ruta, MAX_ARCHIVO)?).map_err(|_| "Memoria dañada; se conserva el archivo")?;
    if d.version != 1 || d.notas.len() > MAX_NOTAS { return Err("Versión o tamaño de memoria incompatible".into()); }
    for n in &mut d.notas { n.validar()?; n.redactar(); n.validar()?; }
    d.notas.retain(|n| n.caduca.is_none_or(|c| c > super::lecciones::ahora()));
    Ok(d)
}
pub fn cambiar(data: &Path, ruta: &Path, f: impl FnOnce(&mut Documento) -> Result<(), String>) -> Result<Documento, String> {
    let _hilo = CERROJO.lock().map_err(|_| "Almacén ocupado")?;
    segura(data, ruta)?;
    let _bloqueo = BloqueoArchivo::adquirir(&ruta.with_extension("lock"))?;
    let mut d = leer(data, ruta)?;
    f(&mut d)?;
    for n in &mut d.notas { n.redactar(); n.validar()?; }
    if d.notas.len() > MAX_NOTAS { return Err("La memoria admite 200 notas por proyecto; borra algunas para continuar".into()); }
    let bytes = serde_json::to_vec(&d).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_ARCHIVO { return Err("La memoria supera 512 KiB; borra algunas notas".into()); }
    JsonObjetivosStore::escribir_atomico(ruta, &bytes)?;
    Ok(d)
}
pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let repo = v["repo"].as_str().filter(|r| !r.is_empty() && r.len() <= 4096).ok_or("Falta la ruta del proyecto")?;
    let ruta = ruta(data, Path::new(repo))?;
    let d = match accion {
        "listar" => leer(data, &ruta)?,
        "activar" => {
            let activo = v["activo"].as_bool().ok_or("Falta activo")?;
            cambiar(data, &ruta, |d| { d.activo = activo; Ok(()) })?
        }
        "borrar" => {
            let id = v["id"].as_str().ok_or("Falta la nota")?;
            cambiar(data, &ruta, |d| { d.notas.retain(|n| n.id != id); Ok(()) })?
        }
        _ => return Err("Acción desconocida".into()),
    };
    Ok(json!(d))
}
