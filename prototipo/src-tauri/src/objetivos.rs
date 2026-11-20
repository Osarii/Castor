//! Comando Tauri `objetivos` para trabajo persistente en Castor.

use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

/// Comando unificado de objetivos persistentes según el contrato.
///
/// Recibe `accion` y `datos`, delegando en el motor de autonomía de `fiber_rs`.
#[tauri::command]
pub async fn objetivos(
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

    // Un comando síncrono bloquea la ventana (hilo principal): se ejecuta en un hilo aparte.
    // El almacén usa un bloqueo exclusivo, así que las acciones que lo abren se serializan;
    // el diagnóstico de proveedores no lo usa y corre sin esperar.
    tauri::async_runtime::spawn_blocking(move || {
        if accion == "comprobar_proveedores" {
            return fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos);
        }
        let _turno = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos)
    })
    .await
    .map_err(|e| format!("Fallo interno del hilo de objetivos: {e}"))?
}

pub(crate) static CERROJO: std::sync::Mutex<()> = std::sync::Mutex::new(());
