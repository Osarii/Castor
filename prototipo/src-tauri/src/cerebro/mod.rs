//! Acciones nativas de cerebro bajo demanda, fuera del hilo de la ventana.
use serde_json::Value;
#[tauri::command]
pub async fn cerebro(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    use tauri::Manager;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").or_else(|| std::env::var_os("CASTOR_DATA_DIR"))
        .map(std::path::PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|e| format!("CEREBRO_DATOS: {e}"))?.join("fiber"))
        .join("cerebro");
    tauri::async_runtime::spawn_blocking(move || fiber_rs::cerebro::comando(&data, &accion, datos))
        .await.map_err(|_| "CEREBRO_FALLO: falló el módulo".to_string())?
}
