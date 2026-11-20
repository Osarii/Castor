//! Comando Tauri `objetivos` para trabajo persistente en Castor.

use std::path::PathBuf;
use std::sync::Arc;
use serde_json::Value;
use tauri::Manager;

/// Comando unificado de objetivos persistentes según el contrato.
///
/// Recibe `accion` y `datos`, delegando en el motor de autonomía de `fiber_rs`.
#[tauri::command]
pub fn objetivos(
    app: tauri::AppHandle,
    accion: String,
    datos: Value,
) -> Result<Value, String> {
    let data_dir = std::env::var_os("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or_else(|| {
            app.path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("/tmp/castor"))
                .join("fiber")
        });

    let ejecutor: Arc<dyn fiber_rs::runner::EjecutorMision> =
        Arc::new(fiber_rs::runner::EjecutorFailClosed);

    fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos)
}
