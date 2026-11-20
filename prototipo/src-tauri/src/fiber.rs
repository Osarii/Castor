use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use fiber_rs::{
    agents::ejecutor_desde_env,
    api::{EstadoApi, ServidorFiber, crear_estado_api, enlazar_loopback, servir_hasta_parar},
    evidence::leer_evidencia,
    mission::{ManifiestoMision, cargar_y_validar_manifiesto, validar_manifiesto},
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

fn ejecutor(manifiesto: ManifiestoMision) -> Result<Arc<dyn EjecutorMision>, String> {
    ejecutor_desde_env(manifiesto, &std::env::vars().collect::<HashMap<_, _>>())
}

pub fn iniciar(app: &tauri::AppHandle) -> Result<Fiber, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("fiber");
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

#[tauri::command]
pub fn estado_fiber(fiber: tauri::State<Fiber>) -> Value {
    json!({"conectado": true, "configurado": manifiesto_base().is_ok(), "puerto": fiber.puerto})
}

#[tauri::command]
pub async fn iniciar_mision_fiber(
    fiber: tauri::State<'_, Fiber>,
    trabajo_id: String,
    lanzamiento_id: String,
    objetivo: String,
    access_token: String,
) -> Result<Value, String> {
    validar_sesion(&access_token, &trabajo_id, &lanzamiento_id, &objetivo).await?;
    let mut manifiesto = manifiesto_base()?;
    manifiesto.project.id = trabajo_id;
    manifiesto.objective = objetivo;
    validar_manifiesto(&manifiesto)?;
    let ejecutor = ejecutor(manifiesto.clone())?;
    let ejecutor_vivo = ejecutor.clone();
    tomar_lanzamiento(&access_token, &lanzamiento_id).await?;
    let mut activo = fiber.activo.lock().map_err(|e| e.to_string())?;
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    if activo.as_ref().and_then(|id| estado.runner.obtener_corrida(id))
        .is_some_and(|corrida| corrida.status == "RUNNING") {
        return Err("Ya hay una misión Fiber en curso".into());
    }
    let corrida = estado
        .runner
        .iniciar_mision_con_manifiesto("tauri", &manifiesto, ejecutor)?;
    *activo = Some(corrida.id.clone());
    if let Ok(mut vivo) = fiber.ejecutor_activo.lock() {
        *vivo = Some(ejecutor_vivo);
    }
    Ok(json!({"run_id": corrida.id, "status": corrida.status, "project_id": corrida.project_id}))
}

async fn tomar_lanzamiento(token: &str, id: &str) -> Result<(), String> {
    let url = std::env::var("ORCHESTOR_SUPABASE_URL").map_err(|_| "Falta ORCHESTOR_SUPABASE_URL")?;
    let clave = std::env::var("ORCHESTOR_SUPABASE_ANON_KEY").map_err(|_| "Falta ORCHESTOR_SUPABASE_ANON_KEY")?;
    let filas: Value = reqwest::Client::new()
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
    let cliente = reqwest::Client::new();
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
    let perfil = consultar("perfiles", format!("eq.{uid}"))
        .map_err(|e| e.to_string())?;
    let perfil: Value = cliente.execute(perfil).await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|_| "No se pudo validar el perfil")?
        .json().await.map_err(|e| e.to_string())?;
    if perfil[0]["rol"] != "fde" {
        return Err("Se requiere una sesión FDE".into());
    }
    let trabajo = consultar("trabajos", format!("eq.{trabajo_id}"))
        .map_err(|e| e.to_string())?;
    let trabajo: Value = cliente.execute(trabajo).await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|_| "No se pudo validar el trabajo")?
        .json().await.map_err(|e| e.to_string())?;
    if trabajo[0]["fde_id"] != uid {
        return Err("El trabajo no está asignado al FDE".into());
    }
    let lanzamiento = consultar("lanzamientos", format!("eq.{lanzamiento_id}"))
        .map_err(|e| e.to_string())?;
    let lanzamiento: Value = cliente.execute(lanzamiento).await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|_| "No se pudo validar el lanzamiento")?
        .json().await.map_err(|e| e.to_string())?;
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
pub fn evidencia_fiber(fiber: tauri::State<Fiber>, run_id: String) -> Result<Value, String> {
    let estado = fiber.estado.lock().map_err(|e| e.to_string())?;
    let corrida = estado
        .runner
        .obtener_corrida(&run_id)
        .ok_or("Corrida desconocida")?;
    if corrida.owner != "tauri" {
        return Err("Corrida ajena".into());
    }
    serde_json::to_value(leer_evidencia(&fiber.data_dir, &run_id)?).map_err(|e| e.to_string())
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
pub fn corridas_fiber(fiber: tauri::State<Fiber>) -> Result<Value, String> {
    serde_json::to_value(listar_evidencias(&fiber.data_dir)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use fiber_rs::evidence::{guardar_evidencia, EvidenciaCorrida};

    fn evidencia(id: &str) -> EvidenciaCorrida {
        EvidenciaCorrida {
            run_id: id.into(), project_id: "p1".into(), mode: "mission".into(), status: "VERIFIED".into(),
            objective: "o".into(), changed_files: vec![], provider_invocations: 0, receipts: vec![],
            audit_verdict: Some("PASS".into()), error: None, extra: json!({}),
        }
    }

    #[test]
    fn lista_evidencias_reales_y_vacio_si_no_hay_carpeta() {
        let dir = std::env::temp_dir().join(format!("castor-ev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(listar_evidencias(&dir).is_empty());
        guardar_evidencia(&dir, &evidencia("a")).unwrap();
        std::fs::write(dir.join("evidence").join("roto.json"), "no es json").unwrap();
        let lista = listar_evidencias(&dir);
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].run_id, "a");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
