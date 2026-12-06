//! Lecturas sin candado con caché en memoria y notificación de cambios para `JsonObjetivosStore`.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};
use std::time::{Duration, SystemTime};

use super::{DocumentoObjetivos, ESQUEMA_OBJETIVOS_JSON};
use crate::objetivos::Objetivo;

#[derive(Clone, Debug, PartialEq, Eq)]
struct ClaveArchivo {
    modificado: Option<SystemTime>,
    longitud: u64,
    #[cfg(unix)]
    inodo: u64,
}

struct EntradaCache {
    clave: ClaveArchivo,
    objetivos: Arc<[Objetivo]>,
}

static CACHE_OBJETIVOS: OnceLock<RwLock<HashMap<PathBuf, EntradaCache>>> = OnceLock::new();

fn cache() -> &'static RwLock<HashMap<PathBuf, EntradaCache>> {
    CACHE_OBJETIVOS.get_or_init(|| RwLock::new(HashMap::new()))
}

fn clave_archivo(ruta: &Path) -> Result<Option<ClaveArchivo>, String> {
    match fs::metadata(ruta) {
        Ok(meta) => {
            #[cfg(unix)]
            let inodo = {
                use std::os::unix::fs::MetadataExt;
                meta.ino()
            };
            Ok(Some(ClaveArchivo {
                modificado: meta.modified().ok(),
                longitud: meta.len(),
                #[cfg(unix)]
                inodo,
            }))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("STORE_READ_FAILED: no se pudo leer objetivos.json: {e}")),
    }
}

pub(super) fn leer_documento_desde(ruta: &Path) -> Result<DocumentoObjetivos, String> {
    if !ruta.exists() {
        return Ok(DocumentoObjetivos {
            esquema: ESQUEMA_OBJETIVOS_JSON.to_string(),
            version: 1,
            objetivos: Vec::new(),
        });
    }
    let archivo = File::open(ruta)
        .map_err(|e| format!("STORE_READ_FAILED: no se pudo leer objetivos.json: {e}"))?;

    let doc: DocumentoObjetivos = serde_json::from_reader(BufReader::new(archivo)).map_err(|e| {
        format!(
            "STORE_CORRUPTED: el archivo '{}' contiene JSON inválido o corrupto ({e}). NO se sobrescribe para proteger datos.",
            ruta.display()
        )
    })?;

    if doc.esquema != ESQUEMA_OBJETIVOS_JSON {
        return Err(format!(
            "STORE_SCHEMA_MISMATCH: versión de esquema incompatible '{}' (esperada: '{}'). Archivo conservado sin sobreescribir.",
            doc.esquema, ESQUEMA_OBJETIVOS_JSON
        ));
    }

    Ok(doc)
}

pub(super) fn leer_objetivos_cacheados(ruta: &Path) -> Result<Vec<Objetivo>, String> {
    objetivos_cacheados(ruta).map(|objetivos| objetivos.to_vec())
}

pub(super) fn obtener_objetivo(ruta: &Path, id: &str) -> Result<Objetivo, String> {
    objetivos_cacheados(ruta)?.iter().find(|o| o.id == id).cloned()
        .ok_or_else(|| format!("Objetivo con id '{id}' no encontrado"))
}

pub(super) fn version_archivo(ruta: &Path) -> Result<String, String> {
    Ok(format!("{:?}", clave_archivo(ruta)?))
}

fn objetivos_cacheados(ruta: &Path) -> Result<Arc<[Objetivo]>, String> {
    let Some(clave) = clave_archivo(ruta)? else {
        if let Ok(mut mapa) = cache().write() {
            mapa.remove(ruta);
        }
        return Ok(Arc::from([]));
    };

    if let Ok(mapa) = cache().read() {
        if let Some(entrada) = mapa.get(ruta) {
            if entrada.clave == clave {
                return Ok(entrada.objetivos.clone());
            }
        }
    }

    let objetivos: Arc<[Objetivo]> = leer_documento_desde(ruta)?.objetivos.into();
    if clave_archivo(ruta).ok().flatten().as_ref() == Some(&clave) {
        if let Ok(mut mapa) = cache().write() {
            if mapa.len() >= 64 && !mapa.contains_key(ruta) {
                mapa.clear();
            }
            mapa.insert(
                ruta.to_path_buf(),
                EntradaCache {
                    clave,
                    objetivos: objetivos.clone(),
                },
            );
        }
    }
    Ok(objetivos)
}

pub(super) fn actualizar_cache(ruta: &Path, objetivos: &[Objetivo]) {
    if let Ok(Some(clave)) = clave_archivo(ruta) {
        if let Ok(mut mapa) = cache().write() {
            if mapa.len() >= 64 && !mapa.contains_key(ruta) {
                mapa.clear();
            }
            mapa.insert(
                ruta.to_path_buf(),
                EntradaCache {
                    clave,
                    objetivos: Arc::from(objetivos),
                },
            );
        }
    }
}

struct SenalCambios {
    version: Mutex<u64>,
    cond: Condvar,
}

static SENAL: OnceLock<SenalCambios> = OnceLock::new();

fn senal() -> &'static SenalCambios {
    SENAL.get_or_init(|| SenalCambios {
        version: Mutex::new(0),
        cond: Condvar::new(),
    })
}

pub fn version_cambios() -> u64 {
    *senal().version.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn notificar_cambio() {
    let s = senal();
    let mut v = s.version.lock().unwrap_or_else(|e| e.into_inner());
    *v = v.wrapping_add(1);
    s.cond.notify_all();
}

pub fn esperar_cambio(desde: u64, limite: Duration) -> u64 {
    let s = senal();
    let v = s.version.lock().unwrap_or_else(|e| e.into_inner());
    let (v, _) = s
        .cond
        .wait_timeout_while(v, limite, |actual| *actual == desde)
        .unwrap_or_else(|e| e.into_inner());
    *v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reutiliza_el_documento_estable_e_invalida_una_sustitucion_atomica() {
        let dir = std::env::temp_dir().join(format!("objetivos-cache-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("objetivos.json");
        let documento = serde_json::json!({"esquema": ESQUEMA_OBJETIVOS_JSON, "version": 1, "objetivos": []});
        fs::write(&ruta, documento.to_string()).unwrap();
        let clave = version_archivo(&ruta).unwrap();
        let inicial = objetivos_cacheados(&ruta).unwrap();
        assert!(Arc::ptr_eq(&inicial, &objetivos_cacheados(&ruta).unwrap()));
        let nueva = dir.join("nueva.json");
        fs::write(&nueva, documento.to_string()).unwrap();
        fs::rename(nueva, &ruta).unwrap();
        assert_ne!(version_archivo(&ruta).unwrap(), clave);
        assert!(!Arc::ptr_eq(&inicial, &objetivos_cacheados(&ruta).unwrap()));
        fs::remove_dir_all(dir).unwrap();
    }
}
