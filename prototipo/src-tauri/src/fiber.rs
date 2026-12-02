use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use fiber_rs::{
    agents::ejecutor_desde_env,
    api::{EstadoApi, ServidorFiber, crear_estado_api, enlazar_loopback, servir_hasta_parar},
    evidence::leer_evidencia,
    mission::{AsignacionMision, ManifiestoMision, cargar_y_validar_manifiesto, validar_manifiesto},
    mission_orchestration::resolver_valores_directos,
    plantillas::{PlantillaInfo, archivos_destino, cargar_plantilla_local, listar_plantillas_locales},
    runner::EjecutorMision,
    security::generar_codigo_operador,
};
use serde_json::{Value, json};
use tauri::Manager;

pub struct Fiber {
    estado: Arc<Mutex<EstadoApi>>,
    data_dir: PathBuf,
    puerto: u16,
    _servidor: ServidorFiber,
    activo: Mutex<Option<String>>,
    ejecutor_activo: Mutex<Option<Arc<dyn EjecutorMision>>>,
}

fn manifiesto_base() -> Result<ManifiestoMision, String> {
    let ruta = std::env::var("ORCHESTOR_MISSION_MANIFEST")
        .map_err(|_| "Falta ORCHESTOR_MISSION_MANIFEST")?;
    let (manifiesto, _) = cargar_y_validar_manifiesto(PathBuf::from(ruta).as_path())?;
    Ok(manifiesto)
}

fn ejecutor(manifiesto: ManifiestoMision, data_dir: &std::path::Path) -> Result<Arc<dyn EjecutorMision>, String> {
    let mut entorno: HashMap<String, String> = std::env::vars().collect();
    entorno.entry("ORCHESTOR_DATA_DIR".into()).or_insert_with(|| data_dir.to_string_lossy().into_owned());
    if crate::config_agentes::permitir_llavero_claude(data_dir).unwrap_or(false) {
        entorno.insert("CASTOR_CLAUDE_KEYCHAIN".into(), "1".into());
    }
    if let Some(dir) = dir_plantillas() {
        entorno.insert("ORCHESTOR_PLANTILLAS_DIR".into(), dir.to_string_lossy().into_owned());
    }
    ejecutor_desde_env(manifiesto, &entorno)
}

/// Carpeta de plantillas `.zip`: `ORCHESTOR_PLANTILLAS_DIR`; en desarrollo, la carpeta `plantillas/` del repositorio.
fn dir_plantillas() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("ORCHESTOR_PLANTILLAS_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    cfg!(debug_assertions).then(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../plantillas"))
}

fn listar_plantillas_fiber_sync() -> Value {
    let Some(dir) = dir_plantillas() else {
        return json!({"plantillas": [], "errores": [], "configurada": false});
    };
    let (plantillas, errores) = listar_plantillas_locales(&dir);
    let plantillas: Vec<PlantillaInfo> = plantillas;
    json!({
        "plantillas": plantillas,
        "errores": errores.iter().map(|(n, e)| json!({"nombre": n, "error": e})).collect::<Vec<_>>(),
        "configurada": true,
    })
}

/// Plantillas disponibles con sus huecos: cuáles se rellenan directo con un dato del proyecto y cuáles redacta el agente.
#[tauri::command]
pub async fn listar_plantillas_fiber() -> Value {
    tauri::async_runtime::spawn_blocking(listar_plantillas_fiber_sync)
        .await
        .unwrap_or_else(|_| json!({"plantillas": [], "errores": [], "configurada": false}))
}

/// Aplica la plantilla elegida al manifiesto: nombre, datos del proyecto y alcance exacto de los archivos que escribe.
fn aplicar_plantilla(
    manifiesto: &mut ManifiestoMision,
    plantilla: &str,
    datos: Value,
) -> Result<(), String> {
    let dir = dir_plantillas().ok_or("Falta ORCHESTOR_PLANTILLAS_DIR")?;
    let cargada = cargar_plantilla_local(&dir, plantilla)?;
    resolver_valores_directos(&cargada, &datos)?;
    let archivos = archivos_destino(&cargada);
    manifiesto.plantilla = Some(plantilla.to_string());
    manifiesto.datos_proyecto = Some(datos);
    manifiesto.assignments = vec![AsignacionMision {
        id: format!("plantilla-{plantilla}"),
        agent: "codex".into(),
        write_scope: archivos.clone(),
        config: None,
    }];
    manifiesto.authorized_files = archivos;
    Ok(())
}

pub fn iniciar(app: &tauri::AppHandle) -> Result<Fiber, String> {
    let data_dir = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let (addr, listener) = enlazar_loopback(0)?;
    let estado = crear_estado_api(
        addr.port(),
        data_dir.clone(),
        generar_codigo_operador(),
        false,
        Arc::new(fiber_rs::runner::EjecutorFailClosed),
    )?;
    let servidor = servir_hasta_parar(listener, estado.clone())?;
    Ok(Fiber {
        estado,
        data_dir,
        puerto: addr.port(),
        _servidor: servidor,
        activo: Mutex::new(None),
        ejecutor_activo: Mutex::new(None),
    })
}

impl Fiber {
    /// Señaliza cancelación a todas las corridas activas de Fiber. Devuelve `true` si ya no quedan corridas activas.
    pub fn cancelar_activas(&self) -> bool {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        estado.runner.cancelar_todas()
    }
}

#[tauri::command]
pub async fn estado_fiber(fiber: tauri::State<'_, Fiber>) -> Result<Value, String> {
    let puerto = fiber.puerto;
    let configurado = tauri::async_runtime::spawn_blocking(|| manifiesto_base().is_ok())
        .await
        .unwrap_or(false);
    Ok(json!({"conectado": true, "configurado": configurado, "puerto": puerto}))
}

#[tauri::command]
pub async fn iniciar_mision_fiber(
    fiber: tauri::State<'_, Fiber>,
    trabajo_id: String,
    lanzamiento_id: String,
    objetivo: String,
    access_token: String,
    plantilla: Option<String>,
    datos_proyecto: Option<Value>,
) -> Result<Value, String> {
    validar_sesion(&access_token, &trabajo_id, &lanzamiento_id, &objetivo).await?;
    let data_dir = fiber.data_dir.clone();
    let (manifiesto, ejecutor) = tauri::async_runtime::spawn_blocking(move || {
        let mut manifiesto = manifiesto_base()?;
        manifiesto.project.id = trabajo_id;
        manifiesto.objective = objetivo;
        if let Some(nombre) = plantilla.filter(|n| !n.is_empty()) {
            aplicar_plantilla(&mut manifiesto, &nombre, datos_proyecto.unwrap_or(Value::Null))?;
        }
        validar_manifiesto(&manifiesto)?;
        let ejecutor = ejecutor(manifiesto.clone(), &data_dir)?;
        Ok::<_, String>((manifiesto, ejecutor))
    })
    .await
    .map_err(|e| e.to_string())??;
    let ocupado = hay_mision_en_curso(&fiber)?;
    reclamar_e_iniciar(
        ocupado,
        || tomar_lanzamiento(&access_token, &lanzamiento_id),
        || iniciar_mision_local(&fiber, &manifiesto, ejecutor),
        || liberar_lanzamiento(&access_token, &lanzamiento_id),
    )
    .await
}

fn hay_mision_en_curso(fiber: &Fiber) -> Result<bool, String> {
    let activo = fiber.activo.lock().map_err(|e| e.to_string())?;
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    Ok(activo
        .as_ref()
        .and_then(|id| estado.runner.obtener_corrida(id))
        .is_some_and(|corrida| corrida.status == "RUNNING"))
}

fn iniciar_mision_local(
    fiber: &Fiber,
    manifiesto: &ManifiestoMision,
    ejecutor: Arc<dyn EjecutorMision>,
) -> Result<Value, String> {
    let ejecutor_vivo = ejecutor.clone();
    let mut activo = fiber.activo.lock().map_err(|e| e.to_string())?;
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    if activo
        .as_ref()
        .and_then(|id| estado.runner.obtener_corrida(id))
        .is_some_and(|corrida| corrida.status == "RUNNING")
    {
        return Err("Ya hay una misión Fiber en curso".into());
    }
    let corrida = estado
        .runner
        .iniciar_mision_con_manifiesto("tauri", manifiesto, ejecutor)?;
    *activo = Some(corrida.id.clone());
    if let Ok(mut vivo) = fiber.ejecutor_activo.lock() {
        *vivo = Some(ejecutor_vivo);
    }
    Ok(json!({"run_id": corrida.id, "status": corrida.status, "project_id": corrida.project_id}))
}

async fn reclamar_e_iniciar<FTomar, FIniciar, FLiberar, FutTomar, FutLiberar>(
    ocupado: bool,
    tomar: FTomar,
    iniciar: FIniciar,
    liberar: FLiberar,
) -> Result<Value, String>
where
    FTomar: FnOnce() -> FutTomar,
    FutTomar: std::future::Future<Output = Result<(), String>>,
    FIniciar: FnOnce() -> Result<Value, String>,
    FLiberar: FnOnce() -> FutLiberar,
    FutLiberar: std::future::Future<Output = ()>,
{
    if ocupado {
        return Err("Ya hay una misión Fiber en curso".into());
    }
    tomar().await?;
    match iniciar() {
        Ok(res) => Ok(res),
        Err(err) => {
            liberar().await;
            Err(err)
        }
    }
}

static CLIENTE_SUPABASE: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();

fn cliente_supabase(url: &str) -> Result<reqwest::Client, String> {
    let url = reqwest::Url::parse(url).map_err(|_| "URL de Supabase inválida")?;
    if url.scheme() != "https" || url.host_str().is_none() {
        return Err("Supabase debe usar HTTPS".into());
    }
    if let Some(cliente) = CLIENTE_SUPABASE.get() {
        return Ok(cliente.clone());
    }
    let cliente = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let _ = CLIENTE_SUPABASE.set(cliente.clone());
    Ok(cliente)
}

async fn tomar_lanzamiento(token: &str, id: &str) -> Result<(), String> {
    let url = std::env::var("ORCHESTOR_SUPABASE_URL").map_err(|_| "Falta ORCHESTOR_SUPABASE_URL")?;
    let clave = std::env::var("ORCHESTOR_SUPABASE_ANON_KEY").map_err(|_| "Falta ORCHESTOR_SUPABASE_ANON_KEY")?;
    let filas: Value = cliente_supabase(&url)?
        .patch(format!("{url}/rest/v1/lanzamientos"))
        .header("apikey", clave).bearer_auth(token)
        .header("Prefer", "return=representation")
        .query(&[("id", format!("eq.{id}")), ("estado", "eq.pendiente".into())])
        .json(&json!({"estado": "tomado"}))
        .send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|_| "No se pudo tomar el lanzamiento")?
        .json().await.map_err(|e| e.to_string())?;
    if filas.as_array().is_none_or(Vec::is_empty) {
        return Err("El lanzamiento ya fue tomado".into());
    }
    Ok(())
}

async fn liberar_lanzamiento(token: &str, id: &str) {
    let (Ok(url), Ok(clave)) = (
        std::env::var("ORCHESTOR_SUPABASE_URL"),
        std::env::var("ORCHESTOR_SUPABASE_ANON_KEY"),
    ) else {
        return;
    };
    let Ok(cliente) = cliente_supabase(&url) else { return; };
    let _ = cliente
        .patch(format!("{url}/rest/v1/lanzamientos"))
        .header("apikey", clave)
        .bearer_auth(token)
        .query(&[("id", format!("eq.{id}")), ("estado", "eq.tomado".into())])
        .json(&json!({"estado": "pendiente"}))
        .send()
        .await;
}

async fn validar_sesion(
    token: &str,
    trabajo_id: &str,
    lanzamiento_id: &str,
    objetivo: &str,
) -> Result<(), String> {
    if objetivo.trim().is_empty() || objetivo.chars().count() > 1200 {
        return Err("Objetivo inválido".into());
    }
    let url = std::env::var("ORCHESTOR_SUPABASE_URL").map_err(|_| "Falta ORCHESTOR_SUPABASE_URL")?;
    let clave = std::env::var("ORCHESTOR_SUPABASE_ANON_KEY").map_err(|_| "Falta ORCHESTOR_SUPABASE_ANON_KEY")?;
    if !url.starts_with("https://") || token.trim().is_empty() {
        return Err("Configuración de Supabase o sesión inválida".into());
    }
    let cliente = cliente_supabase(&url)?;
    let usuario: Value = cliente.get(format!("{url}/auth/v1/user"))
        .header("apikey", &clave).bearer_auth(token).send().await
        .map_err(|e| e.to_string())?.error_for_status().map_err(|_| "Sesión FDE inválida")?
        .json().await.map_err(|e| e.to_string())?;
    let uid = usuario["id"].as_str().ok_or("Sesión FDE inválida")?;
    let consultar = |tabla: &str, filtro: String| {
        cliente.get(format!("{url}/rest/v1/{tabla}"))
            .header("apikey", &clave).bearer_auth(token)
            .query(&[("select", "*"), ("id", filtro.as_str())])
            .build()
    };
    let req_perfil = consultar("perfiles", format!("eq.{uid}")).map_err(|e| e.to_string())?;
    let req_trabajo = consultar("trabajos", format!("eq.{trabajo_id}")).map_err(|e| e.to_string())?;
    let req_lanzamiento = consultar("lanzamientos", format!("eq.{lanzamiento_id}")).map_err(|e| e.to_string())?;
    let obtener = |req: reqwest::Request, err_estado: &'static str| {
        let cliente = cliente.clone();
        async move {
            cliente.execute(req).await.map_err(|e| e.to_string())?
                .error_for_status().map_err(|_| err_estado.to_string())?
                .json::<Value>().await.map_err(|e| e.to_string())
        }
    };
    let (res_perfil, res_trabajo, res_lanzamiento) = tokio::join!(
        obtener(req_perfil, "No se pudo validar el perfil"),
        obtener(req_trabajo, "No se pudo validar el trabajo"),
        obtener(req_lanzamiento, "No se pudo validar el lanzamiento"),
    );
    let perfil = res_perfil?;
    if perfil[0]["rol"] != "fde" {
        return Err("Se requiere una sesión FDE".into());
    }
    let trabajo = res_trabajo?;
    if trabajo[0]["fde_id"] != uid {
        return Err("El trabajo no está asignado al FDE".into());
    }
    let lanzamiento = res_lanzamiento?;
    if lanzamiento[0]["fde_id"] != uid || lanzamiento[0]["trabajo_id"] != trabajo_id
        || lanzamiento[0]["objetivo"] != objetivo || lanzamiento[0]["estado"] != "pendiente" {
        return Err("Lanzamiento inválido o ya tomado".into());
    }
    Ok(())
}

#[tauri::command]
pub fn cancelar_mision_fiber(fiber: tauri::State<Fiber>, run_id: String) -> Result<bool, String> {
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    Ok(estado.runner.cancelar_mision(&run_id, "tauri"))
}

#[tauri::command]
pub fn eventos_fiber(fiber: tauri::State<Fiber>, run_id: String) -> Result<Value, String> {
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    let corrida = estado
        .runner
        .obtener_corrida(&run_id)
        .ok_or("Corrida desconocida")?;
    if corrida.owner != "tauri" {
        return Err("Corrida ajena".into());
    }
    Ok(json!({"status": corrida.status, "events": corrida.events}))
}

/// Progreso real de la corrida activa: invocaciones terminadas con sus tiempos y la que corre ahora.
#[tauri::command]
pub fn progreso_fiber(fiber: tauri::State<Fiber>) -> Result<Value, String> {
    let Some(run_id) = fiber.activo.lock().map_err(|e| e.to_string())?.clone() else {
        return Ok(Value::Null);
    };
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    let Some(corrida) = estado.runner.obtener_corrida(&run_id) else { return Ok(Value::Null) };
    let progreso = fiber.ejecutor_activo.lock().map_err(|e| e.to_string())?
        .as_ref().and_then(|e| e.progreso(&run_id));
    Ok(json!({
        "run_id": run_id,
        "project_id": corrida.project_id,
        "status": corrida.status,
        "progreso": progreso,
    }))
}

#[tauri::command]
pub async fn evidencia_fiber(fiber: tauri::State<'_, Fiber>, run_id: String) -> Result<Value, String> {
    let estado = fiber.estado.clone();
    let data_dir = fiber.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let estado = estado.lock().map_err(|e| e.to_string())?;
        let corrida = estado
            .runner
            .obtener_corrida(&run_id)
            .ok_or("Corrida desconocida")?;
        if corrida.owner != "tauri" {
            return Err("Corrida ajena".into());
        }
        drop(estado);
        serde_json::to_value(leer_evidencia(&data_dir, &run_id)?).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}


/// Evidencia de todas las corridas guardadas en disco (la más reciente primero).
/// Solo lee `evidence/*.json` del directorio de datos de Fiber; no inventa nada.
pub fn listar_evidencias(data_dir: &std::path::Path) -> Vec<fiber_rs::evidence::EvidenciaCorrida> {
    let Ok(entradas) = std::fs::read_dir(data_dir.join("evidence")) else { return Vec::new() };
    let mut con_fecha: Vec<(std::time::SystemTime, fiber_rs::evidence::EvidenciaCorrida)> = entradas
        .flatten()
        .filter_map(|e| {
            let ruta = e.path();
            if ruta.extension()? != "json" { return None; }
            let run_id = ruta.file_stem()?.to_str()?.to_string();
            let fecha = e.metadata().ok()?.modified().ok()?;
            leer_evidencia(data_dir, &run_id).ok().map(|ev| (fecha, ev))
        })
        .collect();
    con_fecha.sort_by_key(|a| std::cmp::Reverse(a.0));
    con_fecha.into_iter().map(|(_, ev)| ev).collect()
}

#[tauri::command]
pub async fn corridas_fiber(fiber: tauri::State<'_, Fiber>) -> Result<Value, String> {
    let data_dir = fiber.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || serde_json::to_value(listar_evidencias(&data_dir)).map_err(|e| e.to_string()))
        .await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cliente_supabase_exige_https() {
        assert!(cliente_supabase("http://example.test").is_err());
        assert!(cliente_supabase("invalida").is_err());
        assert!(cliente_supabase("https://example.test").is_ok());
    }

    fn manifiesto_prueba() -> ManifiestoMision {
        serde_json::from_value(json!({
            "schema": "orchestor.e2e-manifest/v1",
            "project": {"id": "t1", "repo": "/tmp/x", "base_commit": "abc"},
            "objective": "CRM",
            "assignments": [{"id": "a", "agent": "codex", "write_scope": ["src/otro.rs"]}],
            "authorized_files": ["src/otro.rs"]
        })).unwrap()
    }

    #[test]
    fn la_plantilla_fija_nombre_datos_y_alcance_exacto() {
        let mut m = manifiesto_prueba();
        let datos = json!({"empresa": {"nombre": "Taller Díaz", "rubro": "Mecánica"}, "contacto": {"nombre": "Marta"}});
        aplicar_plantilla(&mut m, "crm-basico", datos.clone()).unwrap();
        assert_eq!(m.plantilla.as_deref(), Some("crm-basico"));
        assert_eq!(m.datos_proyecto, Some(datos));
        assert!(m.authorized_files.contains(&"src/crm/index.html".to_string()));
        assert!(!m.authorized_files.contains(&"src/otro.rs".to_string()));
        validar_manifiesto(&m).unwrap();
    }

    #[test]
    fn la_plantilla_sin_datos_obligatorios_falla_y_no_toca_el_manifiesto() {
        let mut m = manifiesto_prueba();
        let e = aplicar_plantilla(&mut m, "crm-basico", json!({"empresa": {"nombre": "A"}})).unwrap_err();
        assert!(e.contains("proyecto.empresa.rubro"), "{e}");
        assert!(m.plantilla.is_none());
        assert!(aplicar_plantilla(&mut m, "../x", json!({})).is_err());
    }

    #[test]
    fn lista_la_plantilla_crm_con_sus_huecos() {
        let v = listar_plantillas_fiber_sync();
        let p = v["plantillas"].as_array().unwrap().iter().find(|p| p["nombre"] == "crm-basico").unwrap();
        assert_eq!(p["huecos"].as_array().unwrap().len(), 6);
    }
    use fiber_rs::evidence::{guardar_evidencia, EvidenciaCorrida};

    fn evidencia(id: &str) -> EvidenciaCorrida {
        EvidenciaCorrida {
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
            run_id: id.into(), project_id: "p1".into(), mode: "mission".into(), status: "VERIFIED".into(),
            objective: "o".into(), changed_files: vec![], provider_invocations: 0, receipts: vec![],
            audit_verdict: Some("PASS".into()), reason: None, error: None, extra: json!({}),
        }
    }

    #[test]
    fn lista_evidencias_reales_y_vacio_si_no_hay_carpeta() {
        let dir = std::env::temp_dir().join(format!("quimera-ev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(listar_evidencias(&dir).is_empty());
        guardar_evidencia(&dir, &evidencia("a")).unwrap();
        std::fs::write(dir.join("evidence").join("roto.json"), "no es json").unwrap();
        let lista = listar_evidencias(&dir);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].run_id, "a");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_reclama_lanzamiento_si_ya_hay_mision_en_curso() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let tomo = AtomicBool::new(false);
        let inicio = AtomicBool::new(false);
        let libero = AtomicBool::new(false);
        let err = tauri::async_runtime::block_on(reclamar_e_iniciar(
            true,
            || async { tomo.store(true, Ordering::SeqCst); Ok(()) },
            || { inicio.store(true, Ordering::SeqCst); Ok(json!({})) },
            || async { libero.store(true, Ordering::SeqCst); },
        ))
        .unwrap_err();
        assert_eq!(err, "Ya hay una misión Fiber en curso");
        assert!(!tomo.load(Ordering::SeqCst));
        assert!(!inicio.load(Ordering::SeqCst));
        assert!(!libero.load(Ordering::SeqCst));
    }

    #[test]
    fn libera_lanzamiento_si_falla_el_inicio_local() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let tomo = AtomicBool::new(false);
        let libero = AtomicBool::new(false);
        let err = tauri::async_runtime::block_on(reclamar_e_iniciar(
            false,
            || async { tomo.store(true, Ordering::SeqCst); Ok(()) },
            || Err("Fallo al crear corrida en disco".into()),
            || async { libero.store(true, Ordering::SeqCst); },
        ))
        .unwrap_err();
        assert_eq!(err, "Fallo al crear corrida en disco");
        assert!(tomo.load(Ordering::SeqCst));
        assert!(libero.load(Ordering::SeqCst));
    }

    #[test]
    fn no_libera_si_el_inicio_local_funciona_o_si_falla_tomar() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let libero = AtomicBool::new(false);
        let ok = tauri::async_runtime::block_on(reclamar_e_iniciar(
            false,
            || async { Ok(()) },
            || Ok(json!({"run_id": "r1"})),
            || async { libero.store(true, Ordering::SeqCst); },
        ))
        .unwrap();
        assert_eq!(ok["run_id"], "r1");
        assert!(!libero.load(Ordering::SeqCst));

        let inicio = AtomicBool::new(false);
        let err = tauri::async_runtime::block_on(reclamar_e_iniciar(
            false,
            || async { Err("El lanzamiento ya fue tomado".into()) },
            || { inicio.store(true, Ordering::SeqCst); Ok(json!({})) },
            || async { libero.store(true, Ordering::SeqCst); },
        ))
        .unwrap_err();
        assert_eq!(err, "El lanzamiento ya fue tomado");
        assert!(!inicio.load(Ordering::SeqCst));
        assert!(!libero.load(Ordering::SeqCst));
    }
}
