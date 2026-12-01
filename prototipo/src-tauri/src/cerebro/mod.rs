//! Acciones nativas de cerebro. No se inicia ningún servicio en Fase 0.
use serde_json::Value;
#[tauri::command]
pub async fn cerebro(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    use tauri::Manager;
    let data = app.path().app_data_dir().map_err(|e| format!("CEREBRO_DATOS: {e}"))?.join("cerebro");
    tauri::async_runtime::spawn_blocking(move || fiber_rs::cerebro::comando(&data, &accion, datos))
        .await.map_err(|_| "CEREBRO_FALLO: falló el módulo".to_string())?
}
