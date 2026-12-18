use fiber_rs::{objetivos::{EstadoTarea, UsoIntento}, objetivos_store::JsonObjetivosStore};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::SystemTime,
};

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
    proveedores_sin_recibo: BTreeMap<String, u32>,
}

struct Relacion {
    objetivo_id: String,
    titulo: String,
    fase: String,
    en_curso: bool,
    intento: Option<UsoIntento>,
}

fn proveedor(nombre: &str) -> &str {
    if nombre == "antigravity" { "agy" } else { nombre }
}

fn atribuir(
    invocaciones: u32,
    recibos: &[fiber_rs::evidence::ReciboInvocacion],
    intento: Option<&UsoIntento>,
    actividad: &BTreeMap<String, u64>,
) -> (u32, BTreeMap<String, u32>) {
    let mut observadas = actividad.clone();
    if let Some(uso) = intento.and_then(|i| i.uso_observado.as_ref()) {
        for (agente, cantidad) in &uso.invocaciones_por_proveedor {
            let n = observadas.entry(proveedor(agente).to_owned()).or_default();
            *n = (*n).max(*cantidad);
        }
    }
    let invocaciones = invocaciones.max(observadas.values().copied().fold(0, u64::saturating_add).min(u64::from(u32::MAX)) as u32);
    let mut faltan = invocaciones.saturating_sub(recibos.len() as u32);
    for recibo in recibos {
        if let Some(cantidad) = observadas.get_mut(proveedor(&recibo.agent)) {
            *cantidad = cantidad.saturating_sub(1);
        }
    }
    let mut atribuidas = BTreeMap::new();
    for (agente, n) in observadas {
        let cantidad = n.min(u64::from(faltan)) as u32;
        if cantidad > 0 {
            faltan -= cantidad;
            atribuidas.insert(agente, cantidad);
        }
    }
    // Una reserva no acredita que hubo llamadas. Solo identifica el proveedor cuando
    // el motor confirma la cantidad y el intento tiene una única atribución posible.
    if let Some(i) = intento.filter(|_| faltan > 0) {
        let mut candidatos = i.reservadas_por_proveedor.keys().map(|s| proveedor(s))
            .chain(std::iter::once(proveedor(&i.agente))).filter(|s| !s.is_empty());
        if let Some(unico) = candidatos.next().filter(|u| candidatos.all(|p| p == *u)) {
            if recibos.iter().all(|r| r.agent.is_empty() || proveedor(&r.agent) == unico)
                && atribuidas.keys().all(|p| p == unico)
            {
                *atribuidas.entry(unico.to_owned()).or_default() += faltan;
            }
        }
    }
    (invocaciones, atribuidas)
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
        actividad: BTreeMap<String, u64>,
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
    fiber_rs::datos_locales::crear_directorio(&carpeta).map_err(|e| e.to_string())?;
    let proyecto = repo.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Proyecto".into());
    let registro = RegistroDirecto { proyecto, recibo: recibo.clone() };
    let bytes = serde_json::to_vec(&registro).map_err(|e| e.to_string())?;
    use std::io::Write;
    fiber_rs::datos_locales::opciones_archivo().write(true).create_new(true)
        .open(carpeta.join(format!("{}.json", uuid::Uuid::new_v4())))
        .and_then(|mut archivo| archivo.write_all(&bytes)).map_err(|e| e.to_string())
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
            let actividad = completar_desde_actividad(dir, id, ev.provider_invocations, &mut recibos);
            EvidenciaCacheada::Valida {
                run_id: ev.run_id,
                fecha,
                invocaciones: ev.provider_invocations,
                recibos,
                actividad,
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

fn leer_dir(dir: &Path, origen: &str, mapa: &HashMap<String, Relacion>, vistos: &mut HashSet<String>, filas: &mut Vec<FilaConsumo>, ilegibles: &mut usize) {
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
            EvidenciaCacheada::Valida { run_id, fecha, invocaciones, recibos, actividad } => {
                if run_id != id || !vistos.insert(id.to_owned()) { continue }
                let relacion = mapa.get(id);
                let (invocaciones, proveedores_sin_recibo) = atribuir(invocaciones, &recibos, relacion.and_then(|r| r.intento.as_ref()), &actividad);
                filas.push(FilaConsumo {
                    run_id: id.into(), objetivo_id: relacion.map(|r| r.objetivo_id.clone()),
                    objetivo_titulo: relacion.map(|r| r.titulo.clone()), fase: relacion.map(|r| r.fase.clone()),
                    fecha, en_curso: false, invocaciones, recibos, proveedores_sin_recibo,
                });
            }
        }
    }
}

// Los registros antiguos guardaban stdout por línea y un evento `fin` por invocación.
// Solo se recupera el uso si agente y rol permiten asociarlo sin ambigüedad al recibo.
fn completar_desde_actividad(dir: &Path, id: &str, invocaciones: u32, recibos: &mut [fiber_rs::evidence::ReciboInvocacion]) -> BTreeMap<String, u64> {
    let mut conteos = BTreeMap::new();
    let recuperar_uso = recibos.iter().any(|r| r.uso.is_none() || r.fecha_ms.is_none());
    if !recuperar_uso && invocaciones > 0 && invocaciones as usize <= recibos.len() { return conteos; }
    if uuid::Uuid::parse_str(id).is_err() { return conteos; }
    let Ok(file) = std::fs::File::open(dir.join("objetivos-actividad").join(format!("{id}.jsonl"))) else { return conteos };
    let mut pendientes: HashMap<(String, String), String> = HashMap::new();
    let mut indices: HashMap<(String, String), usize> = HashMap::new();
    for linea in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(paso) = serde_json::from_str::<fiber_rs::actividad_corrida::PasoActividad>(&linea) else { continue };
        let Some(agente) = paso.agente.filter(|s| !s.is_empty()) else { continue };
        if paso.tipo == "fin" { *conteos.entry(proveedor(&agente).to_owned()).or_default() += 1; }
        let Some(rol) = paso.rol.filter(|_| recuperar_uso) else { continue };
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
    conteos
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
            let intentos: HashMap<_, _> = tarea.uso_intentos.into_iter().map(|i| (i.mision.clone(), i)).collect();
            for id in tarea.historial_misiones.iter().chain(intentos.keys()).chain(tarea.mision.iter()) {
                mapa.insert(id.clone(), Relacion {
                    objetivo_id: objetivo.id.clone(), titulo: objetivo.titulo.clone(), fase: tarea.entrada.criterio.clone(),
                    en_curso: tarea.estado == EstadoTarea::EnCurso && tarea.mision.as_ref() == Some(id),
                    intento: intentos.get(id).cloned(),
                });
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
                    invocaciones: 1, recibos: vec![registro.recibo], proveedores_sin_recibo: BTreeMap::new(),
                }),
                None => ilegibles += 1,
            }
        }
    }
    for (id, relacion) in mapa {
        if !vistos.contains(&id) {
            let actividad = if relacion.en_curso { BTreeMap::new() } else { completar_desde_actividad(dir, &id, 0, &mut []) };
            let (invocaciones, proveedores_sin_recibo) = atribuir(0, &[], relacion.intento.as_ref(), &actividad);
            filas.push(FilaConsumo { run_id: id, objetivo_id: Some(relacion.objetivo_id), objetivo_titulo: Some(relacion.titulo), fase: Some(relacion.fase), fecha: None, en_curso: relacion.en_curso, invocaciones, recibos: Vec::new(), proveedores_sin_recibo });
        }
    }
    filas.sort_by_key(|f| std::cmp::Reverse(f.fecha.unwrap_or(0)));
    Ok(ListadoConsumo { filas, ilegibles })
}

#[tauri::command]
pub async fn listar_consumo(app: tauri::AppHandle) -> Result<ListadoConsumo, String> {
    let dir = crate::rutas_datos::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || crate::objetivos::reintentar_si_bloqueado(|| listar(&dir)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atribuye_a_partir_de_observaciones_y_no_convierte_reservas_en_llamadas() {
        let mut intento = UsoIntento {
            mision: "mision".into(), agente: "antigravity".into(), reservadas: 3,
            reservadas_por_proveedor: BTreeMap::from([("agy".into(), 3)]), uso_observado: None,
        };
        assert_eq!(atribuir(0, &[], Some(&intento), &BTreeMap::new()), (0, BTreeMap::new()));
        assert_eq!(atribuir(2, &[], Some(&intento), &BTreeMap::new()), (2, BTreeMap::from([("agy".into(), 2)])));
        intento.reservadas_por_proveedor.insert("claude".into(), 2);
        assert_eq!(atribuir(2, &[], Some(&intento), &BTreeMap::new()), (2, BTreeMap::new()));
        intento.uso_observado = Some(fiber_rs::objetivos::UsoObservado {
            invocaciones_por_proveedor: BTreeMap::from([("claude".into(), 1)]), duracion_ms: None, rtk_tokens_ahorrados: None,
        });
        assert_eq!(atribuir(2, &[], Some(&intento), &BTreeMap::from([("claude".into(), 1)])),
            (2, BTreeMap::from([("claude".into(), 1)])));
    }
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
            uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None,
        }];
        let conteos = completar_desde_actividad(&dir, &id, 1, &mut recibos);
        assert_eq!(conteos.get("codex"), Some(&1));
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
