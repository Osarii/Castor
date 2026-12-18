const CONCURRENCIA: &str = "concurrencia_fases.json";

use crate::rutas_datos::directorio_datos;
use fiber_rs::{agents::agy, despacho_real::entorno_base};

#[tauri::command]
pub fn sistema_macos() -> bool { cfg!(target_os = "macos") }

#[tauri::command]
pub fn llavero_antigravity(app: tauri::AppHandle) -> Result<agy::PermisoLlavero, String> {
    Ok(agy::ajuste_llavero(&entorno_base(&directorio_datos(&app)?, false)))
}

#[tauri::command]
pub fn guardar_llavero_antigravity(app: tauri::AppHandle, activo: bool) -> Result<agy::PermisoLlavero, String> {
    agy::guardar_ajuste_llavero(&entorno_base(&directorio_datos(&app)?, false), activo)
}

#[tauri::command]
pub fn concurrencia_fases_global(app: tauri::AppHandle) -> Result<u8, String> {
    let ruta = directorio_datos(&app)?.join(CONCURRENCIA);
    // Este límite controla cuántas fases se ejecutan a la vez; todas usan su propio worktree.
    if !ruta.exists() { return Ok(1); }
    let valor: u8 = serde_json::from_slice(&std::fs::read(ruta).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Ajuste de concurrencia inválido: {e}"))?;
    if !(1..=4).contains(&valor) { return Err("La concurrencia global debe estar entre 1 y 4".into()); }
    Ok(valor)
}

#[tauri::command]
pub fn guardar_concurrencia_fases_global(app: tauri::AppHandle, maximo: u8) -> Result<(), String> {
    if !(1..=4).contains(&maximo) { return Err("La concurrencia global debe estar entre 1 y 4".into()); }
    let ruta = directorio_datos(&app)?.join(CONCURRENCIA);
    std::fs::create_dir_all(ruta.parent().ok_or("Ruta de ajustes inválida")?).map_err(|e| e.to_string())?;
    let temporal = ruta.with_extension("tmp");
    std::fs::write(&temporal, serde_json::to_vec(&maximo).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(temporal, ruta).map_err(|e| e.to_string())?;
    crate::objetivos::despacho::fijar_concurrencia_global(maximo as usize);
    Ok(())
}

#[derive(serde::Serialize)]
pub struct AjusteRtk {
    activo: bool,
    disponible: bool,
}

#[tauri::command]
pub fn ajuste_rtk(app: tauri::AppHandle) -> Result<AjusteRtk, String> {
    let datos = directorio_datos(&app)?;
    Ok(AjusteRtk { activo: fiber_rs::rtk::activo(&datos), disponible: fiber_rs::rtk::disponible() })
}

#[tauri::command]
pub fn guardar_ajuste_rtk(app: tauri::AppHandle, activo: bool) -> Result<AjusteRtk, String> {
    fiber_rs::rtk::guardar(&directorio_datos(&app)?, activo)?;
    ajuste_rtk(app)
}

#[tauri::command]
pub fn ajuste_chat_nuevo(app: tauri::AppHandle) -> Result<bool, String> {
    Ok(fiber_rs::chat_nuevo::activo(&directorio_datos(&app)?))
}

#[tauri::command]
pub fn guardar_ajuste_chat_nuevo(app: tauri::AppHandle, activo: bool) -> Result<(), String> {
    fiber_rs::chat_nuevo::guardar(&directorio_datos(&app)?, activo)
}
