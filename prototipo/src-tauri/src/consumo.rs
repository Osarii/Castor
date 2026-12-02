use fiber_rs::{objetivos::EstadoTarea, objetivos_store::JsonObjetivosStore};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::SystemTime,
};
use tauri::Manager;

#[derive(Serialize)]
pub struct FilaConsumo {
    run_id: String,
    objetivo_id: Option<String>,
    objetivo_titulo: Option<String>,
    fase: Option<String>,
    fecha: Option<u64>,
    en_curso: bool,
    invocaciones: u32,
    recibos: Vec<fiber_rs::evidence::ReciboInvocacion>,
}

#[derive(Serialize)]
pub struct ListadoConsumo { filas: Vec<FilaConsumo>, ilegibles: usize }

#[derive(Clone, Serialize, Deserialize)]
struct RegistroDirecto { proyecto: String, recibo: fiber_rs::evidence::ReciboInvocacion }

/// Subconjunto ligero de `EvidenciaCorrida`: omite `file_diffs`, `changed_files` y `extra`.
#[derive(Deserialize)]
struct EvidenciaConsumo {
    run_id: String,
    #[serde(default)]
    provider_invocations: u32,
    #[serde(default)]
    receipts: Vec<fiber_rs::evidence::ReciboInvocacion>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct FirmaArchivo {
    modificado: Option<SystemTime>,
    longitud: u64,
}

#[derive(Clone)]
enum EvidenciaCacheada {
    Valida {
        run_id: String,
        fecha: Option<u64>,
        invocaciones: u32,
        recibos: Vec<fiber_rs::evidence::ReciboInvocacion>,
    },
    Ilegible,
}

struct EntradaEvidencia {
    firma: FirmaArchivo,
    firma_actividad: Option<FirmaArchivo>,
    valor: EvidenciaCacheada,
}

struct EntradaDirecto {
    firma: FirmaArchivo,
    registro: Option<RegistroDirecto>,
}

#[derive(Default)]
struct CacheConsumo {
    evidencias: HashMap<PathBuf, EntradaEvidencia>,
    directos: HashMap<PathBuf, EntradaDirecto>,
}

static CACHE_CONSUMO: OnceLock<Mutex<CacheConsumo>> = OnceLock::new();

fn cache_consumo() -> &'static Mutex<CacheConsumo> {
    CACHE_CONSUMO.get_or_init(|| Mutex::new(CacheConsumo::default()))
}

fn firma_de_meta(meta: &std::fs::Metadata) -> FirmaArchivo {
    FirmaArchivo {
        modificado: meta.modified().ok(),
        longitud: meta.len(),
    }
}

fn firma_de_ruta(ruta: &Path) -> Option<FirmaArchivo> {
    std::fs::metadata(ruta).ok().map(|m| firma_de_meta(&m))
}

pub(crate) fn guardar_planificador(dir: &Path, repo: &Path, recibo: &fiber_rs::evidence::ReciboInvocacion) -> Result<(), String> {
    let carpeta = dir.join("consumo-directo");
    std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let proyecto = repo.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Proyecto".into());
    let registro = RegistroDirecto { proyecto, recibo: recibo.clone() };
    let bytes = serde_json::to_vec(&registro).map_err(|e| e.to_string())?;
    std::fs::write(carpeta.join(format!("{}.json", uuid::Uuid::new_v4())), bytes).map_err(|e| e.to_string())
}

fn leer_evidencia_cacheada(dir: &Path, ruta: &Path, id: &str, meta: &std::fs::Metadata) -> EvidenciaCacheada {
    let firma = firma_de_meta(meta);
    let ruta_actividad = dir.join("objetivos-actividad").join(format!("{id}.jsonl"));
    let firma_actividad = firma_de_ruta(&ruta_actividad);

    if let Ok(cache) = cache_consumo().lock() {
        if let Some(entrada) = cache.evidencias.get(ruta) {
            if entrada.firma == firma && entrada.firma_actividad == firma_actividad {
                return entrada.valor.clone();
            }
        }
    }

    let valor = match std::fs::File::open(ruta)
        .ok()
        .and_then(|file| serde_json::from_reader::<_, EvidenciaConsumo>(BufReader::new(file)).ok())
    {
        Some(ev) => {
            let fecha = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            let mut recibos = ev.receipts;
            completar_desde_actividad(dir, id, &mut recibos);
            EvidenciaCacheada::Valida {
                run_id: ev.run_id,
                fecha,
                invocaciones: ev.provider_invocations,
                recibos,
            }
        }
        None => EvidenciaCacheada::Ilegible,
    };

    if let Ok(mut cache) = cache_consumo().lock() {
        if cache.evidencias.len() >= 4096 && !cache.evidencias.contains_key(ruta) {
            cache.evidencias.clear();
        }
        cache.evidencias.insert(
            ruta.to_path_buf(),
            EntradaEvidencia {
                firma,
                firma_actividad,
                valor: valor.clone(),
            },
        );
    }

    valor
}

fn leer_directo_cacheado(ruta: &Path, meta: &std::fs::Metadata) -> Option<RegistroDirecto> {
    let firma = firma_de_meta(meta);
    if let Ok(cache) = cache_consumo().lock() {
        if let Some(entrada) = cache.directos.get(ruta) {
            if entrada.firma == firma {
                return entrada.registro.clone();
            }
        }
    }

    let registro = std::fs::File::open(ruta)
        .ok()
        .and_then(|f| serde_json::from_reader::<_, RegistroDirecto>(BufReader::new(f)).ok());

    if let Ok(mut cache) = cache_consumo().lock() {
        if cache.directos.len() >= 4096 && !cache.directos.contains_key(ruta) {
            cache.directos.clear();
        }
        cache.directos.insert(
            ruta.to_path_buf(),
            EntradaDirecto {
                firma,
                registro: registro.clone(),
            },
        );
    }

    registro
}

fn leer_dir(dir: &Path, origen: &str, mapa: &HashMap<String, (String, String, String, bool)>, vistos: &mut HashSet<String>, filas: &mut Vec<FilaConsumo>, ilegibles: &mut usize) {
    let Ok(raiz) = std::fs::canonicalize(dir) else { return };
    let Ok(carpeta) = std::fs::canonicalize(dir.join(origen)) else { return };
    if !carpeta.starts_with(&raiz) { return }
    let Ok(entradas) = std::fs::read_dir(carpeta) else { return };
    for entrada in entradas.flatten() {
        let Ok(tipo) = entrada.file_type() else { *ilegibles += 1; continue };
        if !tipo.is_file() { continue }
        let ruta = entrada.path();
        if ruta.extension().and_then(|x| x.to_str()) != Some("json") { continue }
        let Some(id) = ruta.file_stem().and_then(|x| x.to_str()) else { *ilegibles += 1; continue };
        if uuid::Uuid::parse_str(id).is_err() { *ilegibles += 1; continue }
        let Ok(meta) = entrada.metadata() else { *ilegibles += 1; continue };
        match leer_evidencia_cacheada(dir, &ruta, id, &meta) {
            EvidenciaCacheada::Ilegible => { *ilegibles += 1; continue }
            EvidenciaCacheada::Valida { run_id, fecha, invocaciones, recibos } => {
                if run_id != id || !vistos.insert(id.to_owned()) { continue }
                let relacion = mapa.get(id);
                filas.push(FilaConsumo {
                    run_id: id.into(), objetivo_id: relacion.map(|r| r.0.clone()),
                    objetivo_titulo: relacion.map(|r| r.1.clone()), fase: relacion.map(|r| r.2.clone()),
                    fecha, en_curso: false, invocaciones, recibos,
                });
            }
        }
    }
}

// Los registros antiguos guardaban stdout por línea y un evento `fin` por invocación.
// Solo se recupera el uso si agente y rol permiten asociarlo sin ambigüedad al recibo.
fn completar_desde_actividad(dir: &Path, id: &str, recibos: &mut [fiber_rs::evidence::ReciboInvocacion]) {
    if recibos.iter().all(|r| r.uso.is_some() && r.fecha_ms.is_some()) { return }
    let Ok(file) = std::fs::File::open(dir.join("objetivos-actividad").join(format!("{id}.jsonl"))) else { return };
    let mut pendientes: HashMap<(String, String), String> = HashMap::new();
    let mut indices: HashMap<(String, String), usize> = HashMap::new();
    for linea in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(paso) = serde_json::from_str::<fiber_rs::actividad_corrida::PasoActividad>(&linea) else { continue };
        let (Some(agente), Some(rol)) = (paso.agente, paso.rol) else { continue };
        let clave = (agente, rol);
        if paso.tipo == "salida" {
            if let Some(cuerpo) = paso.cuerpo {
                let salida = pendientes.entry(clave).or_default();
                salida.push_str(&cuerpo);
                salida.push('\n');
            }
        } else if paso.tipo == "fin" {
            let desde = indices.entry(clave.clone()).or_default();
            let salida = pendientes.remove(&clave).unwrap_or_default();
            if let Some(recibo) = recibos.iter_mut().filter(|r| r.agent == clave.0 && r.role == clave.1).nth(*desde) {
                if recibo.uso.is_none() { recibo.uso = fiber_rs::provider_usage::parsear_uso_proveedor(&clave.0, &salida); }
                if recibo.modelo.is_none() { recibo.modelo = fiber_rs::provider_usage::modelo_reportado(&clave.0, &salida); }
                recibo.fecha_ms.get_or_insert(paso.ts.unwrap_or(0));
                if recibo.fecha_ms == Some(0) { recibo.fecha_ms = None; }
            }
            *desde += 1;
        }
    }
}

fn listar(dir: &Path) -> Result<ListadoConsumo, String> {
    let mut ilegibles = 0;
    let objetivos = match JsonObjetivosStore::listar_solo_lectura(dir) {
        Ok(objetivos) => objetivos,
        Err(e) if e.starts_with("STORE_LOCKED:") => return Err(e),
        Err(_) => { ilegibles += 1; Vec::new() }
    };
    let mut mapa = HashMap::new();
    for objetivo in objetivos {
        for tarea in objetivo.tareas {
            for id in tarea.historial_misiones.iter().chain(tarea.uso_intentos.iter().map(|u| &u.mision)).chain(tarea.mision.iter()) {
                mapa.insert(id.clone(), (objetivo.id.clone(), objetivo.titulo.clone(), tarea.entrada.criterio.clone(), tarea.estado == EstadoTarea::EnCurso && tarea.mision.as_ref() == Some(id)));
            }
        }
    }
    let mut filas = Vec::new();
    let mut vistos = HashSet::new();
    leer_dir(dir, "objetivos-resultados", &mapa, &mut vistos, &mut filas, &mut ilegibles);
    leer_dir(dir, "evidence", &mapa, &mut vistos, &mut filas, &mut ilegibles);
    if let Ok(entradas) = std::fs::read_dir(dir.join("consumo-directo")) {
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.extension().and_then(|x| x.to_str()) != Some("json") || !entrada.file_type().is_ok_and(|t| t.is_file()) { continue }
            let Ok(meta) = entrada.metadata() else { ilegibles += 1; continue };
            match leer_directo_cacheado(&ruta, &meta) {
                Some(registro) => filas.push(FilaConsumo {
                    run_id: entrada.file_name().to_string_lossy().into_owned(), objetivo_id: None,
                    objetivo_titulo: Some(registro.proyecto), fase: Some("Planificación".into()),
                    fecha: registro.recibo.fecha_ms.map(|n| n / 1000), en_curso: false,
                    invocaciones: 1, recibos: vec![registro.recibo],
                }),
                None => ilegibles += 1,
            }
        }
    }
    for (id, (objetivo_id, objetivo_titulo, fase, en_curso)) in mapa {
        if !vistos.contains(&id) {
            filas.push(FilaConsumo { run_id: id, objetivo_id: Some(objetivo_id), objetivo_titulo: Some(objetivo_titulo), fase: Some(fase), fecha: None, en_curso, invocaciones: 0, recibos: Vec::new() });
        }
    }
    filas.sort_by_key(|f| std::cmp::Reverse(f.fecha.unwrap_or(0)));
    Ok(ListadoConsumo { filas, ilegibles })
}

#[tauri::command]
pub async fn listar_consumo(app: tauri::AppHandle) -> Result<ListadoConsumo, String> {
    let dir = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    tauri::async_runtime::spawn_blocking(move || {
        for _ in 0..20 {
            match listar(&dir) {
                Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(20)),
                resultado => return resultado,
            }
        }
        listar(&dir)
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archivos_corruptos_y_enlaces_no_tumban_listado() {
        let dir = std::env::temp_dir().join(format!("consumo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("evidence")).unwrap();
        std::fs::write(dir.join("evidence").join(format!("{}.json", uuid::Uuid::new_v4())), "{").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/passwd", dir.join("evidence").join(format!("{}.json", uuid::Uuid::new_v4()))).unwrap();
        let mut filas = Vec::new();
        let mut vistos = HashSet::new();
        let mut ilegibles = 0;
        leer_dir(&dir, "evidence", &HashMap::new(), &mut vistos, &mut filas, &mut ilegibles);
        assert_eq!(ilegibles, 1);
        assert!(filas.is_empty());
        std::fs::write(dir.join("objetivos.json"), "{").unwrap();
        assert_eq!(listar(&dir).unwrap().ilegibles, 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn recupera_uso_exactamente_de_un_fin_asociado() {
        let dir = std::env::temp_dir().join(format!("consumo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("objetivos-actividad")).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let evento = |tipo: &str, cuerpo: Option<&str>| serde_json::json!({
            "id":"1","tipo":tipo,"titulo":"Codex","subtitulo":null,"ruta":null,
            "duracion_ms":null,"fallo":false,"en_curso":false,"cuerpo_tipo":"texto",
            "cuerpo":cuerpo,"comando":null,"codigo_salida":0,"agente":"codex",
            "rol":"implementer","ts":1000
        }).to_string();
        std::fs::write(dir.join("objetivos-actividad").join(format!("{id}.jsonl")), format!("{}\n{}\n",
            evento("salida", Some(r#"{"type":"turn.completed","usage":{"input_tokens":10,"cached_input_tokens":4,"output_tokens":2}}"#)),
            evento("fin", None))).unwrap();
        let mut recibos = vec![fiber_rs::evidence::ReciboInvocacion {
            agent: "codex".into(), role: "implementer".into(), executable: "codex".into(),
            exit_code: 0, termination: "CONFIRMED".into(), start_ms: None, end_ms: None,
            uso: None, modelo: None, fecha_ms: None,
        }];
        completar_desde_actividad(&dir, &id, &mut recibos);
        assert_eq!(recibos[0].uso.as_ref().unwrap().entrada, Some(6));
        assert_eq!(recibos[0].fecha_ms, Some(1000));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn cachea_evidencia_ligera_e_invalida_al_cambiar() {
        let dir = std::env::temp_dir().join(format!("consumo-cache-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("evidence")).unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let ruta = dir.join("evidence").join(format!("{id}.json"));
        let ev1 = serde_json::json!({
            "run_id": id,
            "provider_invocations": 1,
            "file_diffs": [{"path": "a.rs", "patch": "x".repeat(4096)}],
            "extra": {"pesado": true},
            "receipts": [{
                "agent": "codex", "role": "implementer", "executable": "codex",
                "exit_code": 0, "termination": "CONFIRMED", "fecha_ms": 2000
            }]
        });
        std::fs::write(&ruta, ev1.to_string()).unwrap();

        let primero = listar(&dir).unwrap();
        assert_eq!(primero.filas.len(), 1);
        assert_eq!(primero.filas[0].invocaciones, 1);

        // Segunda llamada reutiliza la entrada cacheada
        let ruta_canon = std::fs::canonicalize(&ruta).unwrap();
        assert!(cache_consumo().lock().unwrap().evidencias.contains_key(&ruta_canon));
        let segundo = listar(&dir).unwrap();
        assert_eq!(segundo.filas.len(), 1);
        assert_eq!(segundo.filas[0].invocaciones, 1);

        // Cambiar el tamaño/contenido invalida la caché y devuelve el nuevo valor
        let ev2 = serde_json::json!({
            "run_id": id,
            "provider_invocations": 3,
            "receipts": []
        });
        std::fs::write(&ruta, ev2.to_string()).unwrap();
        let tercero = listar(&dir).unwrap();
        assert_eq!(tercero.filas[0].invocaciones, 3);
        let _ = std::fs::remove_dir_all(dir);
    }
}
