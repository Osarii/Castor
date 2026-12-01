//! Acciones nativas de apps. No se inicia ningún servicio en Fase 0.
use serde_json::Value;
#[tauri::command]
pub async fn apps(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    use tauri::Manager;
    let data = app.path().app_data_dir().map_err(|e| format!("APPS_DATOS: {e}"))?.join("apps");
    tauri::async_runtime::spawn_blocking(move || fiber_rs::apps::comando(&data, &accion, datos))
        .await.map_err(|_| "APPS_FALLO: falló el módulo".to_string())?
}
