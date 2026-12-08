//! Caché en disco de la biblioteca (versionada, atómica, acotada y sin seguir enlaces).
use crate::biblioteca::esquema::{
    CatalogoValidado, DatosEmpresas, DatosTendencias, RepositorioGithub, VERSION_CATALOGO,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const TTL_CATALOGO_SEGS: u64 = 24 * 60 * 60;
pub const TTL_TENDENCIAS_SEGS: u64 = 1_800;
pub const TTL_EMPRESAS_SEGS: u64 = 3_600;
pub const TTL_ARCHIVO_SEGS: u64 = 21_600;
pub const TTL_GITHUB_SEGS: u64 = 3_600;

const MAX_CACHE_CATALOGO_BYTES: u64 = 16 * 1024 * 1024;
const MAX_CACHE_TENDENCIAS_BYTES: u64 = 4 * 1024 * 1024;
const MAX_CACHE_EMPRESAS_BYTES: u64 = 2 * 1024 * 1024;
const MAX_CACHE_ARCHIVO_BYTES: u64 = 768 * 1024;
const MAX_CACHE_GITHUB_BYTES: u64 = 512 * 1024;
const MAX_ARCHIVOS_CACHE: usize = 64;
const MAX_GITHUB_CACHE: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheCatalogo {
    pub version: u32,
    pub fuente: String,
    pub actualizado_en: u64,
    pub catalogo: CatalogoValidado,
    #[serde(default)]
    pub validadores: ValidadoresCatalogo,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidadoresCatalogo {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

impl ValidadoresCatalogo {
    pub fn disponibles(&self) -> bool {
        self.etag.is_some() || self.last_modified.is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheTendencias {
    pub version: u32,
    pub fuente: String,
    pub actualizado_en: u64,
    pub datos: DatosTendencias,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheEmpresas {
    pub version: u32,
    pub fuente: String,
    pub actualizado_en: u64,
    pub datos: DatosEmpresas,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheArchivo {
    pub version: u32,
    pub clave: String,
    pub ruta_repo: String,
    pub nombre: String,
    pub fuente: String,
    pub actualizado_en: u64,
    pub sha256: String,
    #[serde(default)]
    pub sha256_original: Option<String>,
    pub bytes: usize,
    pub contenido: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheGithub {
    pub version: u32,
    pub clave: String,
    pub actualizado_en: u64,
    pub parcial: bool,
    pub repos: Vec<RepositorioGithub>,
}

pub fn ahora_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn es_vigente(actualizado_en: u64, ahora: u64, ttl_segs: u64) -> bool {
    ahora >= actualizado_en && ahora.saturating_sub(actualizado_en) < ttl_segs
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub(super) fn validar_no_enlace(ruta: &Path) -> Result<(), String> {
    match fs::symlink_metadata(ruta) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err("BIBLIOTECA_CACHE: se rechazó un enlace simbólico en la caché".into())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("BIBLIOTECA_CACHE: no se pudo inspeccionar la ruta de caché".into()),
    }
}

fn leer_json<T: DeserializeOwned>(ruta: &Path, max_bytes: u64) -> Option<T> {
    let meta = fs::symlink_metadata(ruta).ok()?;
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > max_bytes {
        return None;
    }
    let archivo = File::open(ruta).ok()?;
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(max_bytes as usize));
    archivo.take(max_bytes.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > max_bytes {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn escribir_json<T: Serialize>(ruta: &Path, valor: &T) -> Result<(), String> {
    let Some(carpeta) = ruta.parent() else {
        return Err("BIBLIOTECA_CACHE: ruta sin carpeta padre".into());
    };
    validar_no_enlace(carpeta)?;
    fs::create_dir_all(carpeta).map_err(|_| "BIBLIOTECA_CACHE: no se pudo crear la carpeta de caché".to_string())?;
    validar_no_enlace(carpeta)?;
    validar_no_enlace(ruta)?;
    let bytes = serde_json::to_vec(valor)
        .map_err(|_| "BIBLIOTECA_CACHE: no se pudo serializar el elemento de caché".to_string())?;
    let temporal = carpeta.join(format!(".tmp-{}.json", uuid::Uuid::new_v4()));
    fs::write(&temporal, bytes).map_err(|_| "BIBLIOTECA_CACHE: no se pudo escribir archivo temporal".to_string())?;
    #[cfg(windows)]
    if ruta.exists() {
        let _ = fs::remove_file(ruta);
    }
    if fs::rename(&temporal, ruta).is_err() {
        let _ = fs::remove_file(&temporal);
        return Err("BIBLIOTECA_CACHE: no se pudo confirmar el archivo de caché".into());
    }
    Ok(())
}

fn podar_carpeta(carpeta: &Path, maximo: usize) {
    let Ok(entradas) = fs::read_dir(carpeta) else { return; };
    let mut archivos: Vec<(std::time::SystemTime, PathBuf)> = entradas
        .filter_map(Result::ok)
        .filter_map(|e| {
            let ruta = e.path();
            let meta = fs::symlink_metadata(&ruta).ok()?;
            if meta.file_type().is_symlink() || !meta.is_file() {
                return None;
            }
            if ruta.extension().and_then(|x| x.to_str()) != Some("json") {
                return None;
            }
            let fecha = meta.modified().unwrap_or(UNIX_EPOCH);
            Some((fecha, ruta))
        })
        .collect();
    if archivos.len() <= maximo {
        return;
    }
    archivos.sort_by_key(|(fecha, _)| *fecha);
    let sobrantes = archivos.len() - maximo;
    for (_, ruta) in archivos.into_iter().take(sobrantes) {
        let _ = fs::remove_file(ruta);
    }
}

pub fn huella_catalogo(catalogo: &CatalogoValidado) -> Result<String, String> {
    serde_json::to_vec(catalogo).map(|bytes| sha256_hex(&bytes))
        .map_err(|_| "BIBLIOTECA_CACHE: no se pudo calcular la huella del catálogo".into())
}

pub fn ruta_catalogo(data: &Path) -> PathBuf {
    data.join("catalogo.json")
}

pub fn leer_catalogo(data: &Path) -> Option<CacheCatalogo> {
    let cache: CacheCatalogo = leer_json(&ruta_catalogo(data), MAX_CACHE_CATALOGO_BYTES)?;
    (cache.version == VERSION_CATALOGO && cache.catalogo.version == VERSION_CATALOGO).then_some(cache)
}

pub fn guardar_catalogo(data: &Path, fuente: &str, actualizado_en: u64, catalogo: &CatalogoValidado) -> Result<(), String> {
    guardar_catalogo_validado(data, fuente, actualizado_en, catalogo, ValidadoresCatalogo::default())
}

pub fn guardar_catalogo_validado(data: &Path, fuente: &str, actualizado_en: u64, catalogo: &CatalogoValidado, validadores: ValidadoresCatalogo) -> Result<(), String> {
    let registro = CacheCatalogo {
        version: VERSION_CATALOGO,
        fuente: fuente.to_string(),
        actualizado_en,
        catalogo: catalogo.clone(),
        validadores,
    };
    escribir_json(&ruta_catalogo(data), &registro)
}

pub fn ruta_tendencias(data: &Path) -> PathBuf {
    data.join("tendencias.json")
}

pub fn leer_tendencias(data: &Path) -> Option<CacheTendencias> {
    let cache: CacheTendencias = leer_json(&ruta_tendencias(data), MAX_CACHE_TENDENCIAS_BYTES)?;
    (cache.version == VERSION_CATALOGO && cache.datos.version == VERSION_CATALOGO).then_some(cache)
}

pub fn guardar_tendencias(data: &Path, fuente: &str, actualizado_en: u64, datos: &DatosTendencias) -> Result<(), String> {
    let registro = CacheTendencias {
        version: VERSION_CATALOGO,
        fuente: fuente.to_string(),
        actualizado_en,
        datos: datos.clone(),
    };
    escribir_json(&ruta_tendencias(data), &registro)
}

pub fn ruta_empresas(data: &Path) -> PathBuf {
    data.join("empresas.json")
}

pub fn leer_empresas(data: &Path) -> Option<CacheEmpresas> {
    let cache: CacheEmpresas = leer_json(&ruta_empresas(data), MAX_CACHE_EMPRESAS_BYTES)?;
    (cache.version == VERSION_CATALOGO && cache.datos.version == VERSION_CATALOGO).then_some(cache)
}

pub fn guardar_empresas(data: &Path, fuente: &str, actualizado_en: u64, datos: &DatosEmpresas) -> Result<(), String> {
    let registro = CacheEmpresas {
        version: VERSION_CATALOGO,
        fuente: fuente.to_string(),
        actualizado_en,
        datos: datos.clone(),
    };
    escribir_json(&ruta_empresas(data), &registro)
}

fn ruta_archivo(data: &Path, clave: &str) -> PathBuf {
    data.join("archivos").join(format!("{}.json", sha256_hex(clave.as_bytes())))
}

pub fn leer_archivo(data: &Path, clave: &str) -> Option<CacheArchivo> {
    let cache: CacheArchivo = leer_json(&ruta_archivo(data, clave), MAX_CACHE_ARCHIVO_BYTES)?;
    (cache.version == VERSION_CATALOGO && cache.clave == clave).then_some(cache)
}

pub fn guardar_archivo(data: &Path, registro: &CacheArchivo) -> Result<(), String> {
    let destino = ruta_archivo(data, &registro.clave);
    escribir_json(&destino, registro)?;
    podar_carpeta(&data.join("archivos"), MAX_ARCHIVOS_CACHE);
    Ok(())
}

fn ruta_github(data: &Path, clave: &str) -> PathBuf {
    data.join("github").join(format!("{}.json", sha256_hex(clave.as_bytes())))
}

pub fn leer_github(data: &Path, clave: &str) -> Option<CacheGithub> {
    let cache: CacheGithub = leer_json(&ruta_github(data, clave), MAX_CACHE_GITHUB_BYTES)?;
    (cache.version == VERSION_CATALOGO && cache.clave == clave).then_some(cache)
}

pub fn guardar_github(data: &Path, registro: &CacheGithub) -> Result<(), String> {
    let destino = ruta_github(data, &registro.clave);
    escribir_json(&destino, registro)?;
    podar_carpeta(&data.join("github"), MAX_GITHUB_CACHE);
    Ok(())
}

pub fn limpiar_cache(data: &Path) -> Result<(), String> {
    validar_no_enlace(data)?;
    for sub in [
        ruta_catalogo(data),
        ruta_tendencias(data),
        ruta_empresas(data),
        data.join("archivos"),
        data.join("github"),
    ] {
        let Ok(meta) = fs::symlink_metadata(&sub) else { continue; };
        if meta.file_type().is_symlink() {
            return Err("BIBLIOTECA_CACHE: se rechazó un enlace simbólico al limpiar".into());
        }
        if meta.is_dir() {
            fs::remove_dir_all(&sub).map_err(|_| "BIBLIOTECA_CACHE: no se pudo limpiar la caché".to_string())?;
        } else if meta.is_file() {
            fs::remove_file(&sub).map_err(|_| "BIBLIOTECA_CACHE: no se pudo eliminar el archivo de caché".to_string())?;
        }
    }
    Ok(())
}
