use std::path::PathBuf;

use serde_json::{json, Value};
use tauri::Manager;

#[tauri::command]
pub async fn entrega_pr(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    tauri::async_runtime::spawn_blocking(move || {
        let id = datos.get("id").and_then(Value::as_str).ok_or("Falta el objetivo")?;
        if accion == "candidatos" { return Ok(json!(fiber_rs::entrega_pr::candidatos(&data, id)?)); }
        let tarea = datos.get("tarea").and_then(Value::as_str).ok_or("Falta la tarea")?;
        let commit = datos.get("commit").and_then(Value::as_str).filter(|s| !s.is_empty());
        let remoto = datos.get("remoto").and_then(Value::as_str).filter(|s| !s.is_empty());
        let politica = fiber_rs::entrega_pr::Politica::produccion()?;
        match accion.as_str() {
            "preparar" => Ok(json!(fiber_rs::entrega_pr::preparar(&politica, &data, id, tarea, commit, remoto)?)),
            "publicar" => {
                let confirmacion = serde_json::from_value(datos.get("confirmacion").cloned().ok_or("Falta confirmación")?)
                    .map_err(|_| "Confirmación inválida".to_string())?;
                Ok(json!(fiber_rs::entrega_pr::publicar(&politica, &data, id, tarea, commit, remoto, &confirmacion)?))
            }
            _ => Err("Acción de PR desconocida".into()),
        }
    }).await.map_err(|e| format!("Fallo interno de entrega PR: {e}"))?
}
