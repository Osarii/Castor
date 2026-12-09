const CONCURRENCIA: &str = "concurrencia_fases.json";

use crate::rutas_datos::directorio_datos;

#[tauri::command]
pub fn sistema_macos() -> bool { cfg!(target_os = "macos") }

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
