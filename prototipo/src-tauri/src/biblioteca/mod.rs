//! Acciones nativas de biblioteca. No se inicia ningún servicio en Fase 0.
use serde_json::Value;
#[tauri::command]
pub async fn biblioteca(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    use tauri::Manager;
    let data = app.path().app_data_dir().map_err(|e| format!("BIBLIOTECA_DATOS: {e}"))?.join("biblioteca");
    tauri::async_runtime::spawn_blocking(move || fiber_rs::biblioteca::comando(&data, &accion, datos))
        .await.map_err(|_| "BIBLIOTECA_FALLO: falló el módulo".to_string())?
}
