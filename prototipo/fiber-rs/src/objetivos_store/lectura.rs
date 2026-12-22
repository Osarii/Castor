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
pub(super) struct ClaveArchivo {
    modificado: Option<SystemTime>,
    longitud: u64,
    #[cfg(unix)]
    inodo: u64,
}

impl ClaveArchivo {
    pub(super) fn longitud(&self) -> u64 { self.longitud }
}

struct EntradaCache {
    clave: ClaveArchivo,
    objetivos: Arc<[Objetivo]>,
}

static CACHE_OBJETIVOS: OnceLock<RwLock<HashMap<PathBuf, EntradaCache>>> = OnceLock::new();

fn cache() -> &'static RwLock<HashMap<PathBuf, EntradaCache>> {
    CACHE_OBJETIVOS.get_or_init(|| RwLock::new(HashMap::new()))
}

pub(super) fn clave_archivo(ruta: &Path) -> Result<Option<ClaveArchivo>, String> {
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

    let mut doc: DocumentoObjetivos = serde_json::from_reader(BufReader::new(archivo)).map_err(|e| {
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

    for tarea in doc.objetivos.iter_mut().flat_map(|o| &mut o.tareas) {
        migrar_auditoria(tarea);
    }
    Ok(doc)
}

fn migrar_auditoria(tarea: &mut crate::objetivos::Tarea) {
    use crate::objetivos::EstadoTarea::*;
    if matches!(tarea.estado, EsperandoAprobacion | Fallida | Parcial) {
        if ["AUDIT_DIFF_TRUNCADO", "AUDIT_BUDGET_EXHAUSTED"].iter()
            .any(|codigo| tarea.motivo.split(": ").any(|parte| parte == *codigo))
        {
            tarea.estado = AuditoriaIncompleta;
        } else if tarea.motivo.starts_with("BLOCKED: AUDITOR_BLOCK:")
            || tarea.motivo.starts_with("BLOCKED: MAX_REPAIRS_EXCEEDED:")
        {
            tarea.estado = FallidaAuditoria;
        }
    }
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
    fn migra_truncado_historico_al_leer_sin_escribir_el_almacen() {
        let data = std::env::temp_dir().join(format!("audit-migracion-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&data).unwrap();
        let ruta = data.join("objetivos.json");
        let objetivo: crate::objetivos::NuevoObjetivo = serde_json::from_value(serde_json::json!({
            "solicitud_id": "migracion", "titulo": "Cambio",
            "tareas": [{"id": "uno", "criterio": "Revisar", "variantes": []}]
        })).unwrap();
        let mut objetivo = objetivo.construir();
        objetivo.tareas[0].estado = crate::objetivos::EstadoTarea::EsperandoAprobacion;
        objetivo.tareas[0].motivo = "BLOCKED: AUDIT_DIFF_TRUNCADO: 245116 caracteres en 51 archivos".into();
        let documento = serde_json::json!({"esquema": ESQUEMA_OBJETIVOS_JSON, "version": 1, "objetivos": [objetivo]}).to_string();
        fs::write(&ruta, &documento).unwrap();
        let tarea = leer_documento_desde(&ruta).unwrap().objetivos.remove(0).tareas.remove(0);
        assert_eq!(tarea.estado, crate::objetivos::EstadoTarea::AuditoriaIncompleta);
        assert_eq!(fs::read_to_string(ruta).unwrap(), documento);
        fs::remove_dir_all(data).unwrap();
    }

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
