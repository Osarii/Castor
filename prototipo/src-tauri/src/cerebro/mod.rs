//! Acciones nativas de cerebro bajo demanda, fuera del hilo de la ventana.
use serde_json::Value;
mod seguridad;
mod cupos;
#[tauri::command]
pub async fn cerebro(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    use tauri::Manager;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").or_else(|| std::env::var_os("CASTOR_DATA_DIR"))
        .map(std::path::PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|e| format!("CEREBRO_DATOS: {e}"))?.join("fiber"))
        .join("cerebro");
    if accion == "seguridad_consultar" { return seguridad::consultar(data, datos).await; }
    if matches!(accion.as_str(), "cupos_cuenta" | "cupos_consultar") { return cupos::ejecutar(app, data, accion, datos).await; }
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = matches!(accion.as_str(), "responder" | "cancelar_pregunta" | "veredicto_integrar")
            .then(|| crate::objetivos::CERROJO.lock().unwrap_or_else(|e| e.into_inner()));
        ejecutar(&data, &accion, datos, crate::objetivos::despacho::despertar)
    })
        .await.map_err(|_| "CEREBRO_FALLO: falló el módulo".to_string())?
}

fn ejecutar(
    data: &std::path::Path, accion: &str, datos: Value,
    despertar: impl FnOnce(std::path::PathBuf, String) -> Result<(), String>,
) -> Result<Value, String> {
    let id = datos["objetivo"].as_str().unwrap_or_default().to_owned();
    let resultado = fiber_rs::cerebro::comando(data, accion, datos)?;
    if accion == "responder" {
        let raiz = data.parent().ok_or("CEREBRO_DATOS: falta raíz del motor")?;
        if let Err(e) = despertar(raiz.to_path_buf(), id.clone()) {
            use fiber_rs::objetivos_store::ObjetivosStore;
            let mut store = fiber_rs::objetivos_store::JsonObjetivosStore::abrir(raiz)?;
            store.cambiar(&id, "respuesta_sin_despacho", &mut |o| { o.pausado = true; Ok(()) })?;
            return Err(format!("CEREBRO_DESPACHO: respuesta guardada; continúa el objetivo desde Tareas. {}", fiber_rs::secretos::redactar(&e)));
        }
    }
    Ok(resultado)
}

#[cfg(test)]
mod tests;
