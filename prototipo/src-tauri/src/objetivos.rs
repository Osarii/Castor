//! Comando Tauri `objetivos` para trabajo persistente en Castor.

use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

pub(crate) mod despacho;

/// Comando unificado de objetivos persistentes según el contrato.
///
/// Recibe `accion` y `datos`, delegando en el motor de autonomía de `fiber_rs`.
#[tauri::command]
pub async fn objetivos(
    app: tauri::AppHandle,
    accion: String,
    datos: Value,
) -> Result<Value, String> {
    validar_confirmacion(&accion, &datos)?;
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
        Arc::new(despacho::EjecutorPorManifiesto);

    // Un comando síncrono bloquea la ventana (hilo principal): se ejecuta en un hilo aparte.
    // El almacén usa un bloqueo exclusivo, así que las acciones que lo abren se serializan;
    // el diagnóstico de proveedores no lo usa y corre sin esperar.
    tauri::async_runtime::spawn_blocking(move || {
        if accion == "comprobar_proveedores" {
            return fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos);
        }
        let id = datos.get("id").and_then(Value::as_str).map(str::to_owned);
        if accion == "continuar" {
            despacho::prevalidar(&data_dir, id.as_deref().ok_or("Falta parámetro 'id'")?)?;
        }
        let _turno = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let resultado = comando_con_reintento(&data_dir, ejecutor, &accion, datos)?;
        if accion == "continuar" {
            if let Err(e) = despacho::despertar(data_dir.clone(), id.unwrap_or_default()) {
                let _ = comando_con_reintento(&data_dir, Arc::new(despacho::EjecutorPorManifiesto), "pausar", serde_json::json!({"id":resultado["id"]}));
                return Err(e);
            }
        } else if accion == "pausar" || accion == "cancelar" {
            despacho::cancelar_misiones_del_objetivo(&resultado);
        }
        Ok(resultado)
    })
    .await
    .map_err(|e| format!("Fallo interno del hilo de objetivos: {e}"))?
}

fn validar_confirmacion(accion: &str, datos: &Value) -> Result<(), String> {
    if accion == "continuar" && datos.get("confirmado") != Some(&Value::Bool(true)) {
        return Err("Continuar requiere confirmación explícita del operador".into());
    }
    Ok(())
}

fn comando_con_reintento(data: &std::path::Path, ejecutor: Arc<dyn fiber_rs::runner::EjecutorMision>, accion: &str, datos: Value) -> Result<Value, String> {
    for _ in 0..20 {
        match fiber_rs::autonomia::comando(data, ejecutor.clone(), accion, datos.clone()) {
            Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(20)),
            resultado => return resultado,
        }
    }
    fiber_rs::autonomia::comando(data, ejecutor, accion, datos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn continuar_requiere_confirmacion_explicita() {
        assert!(validar_confirmacion("continuar", &json!({"id":"uno"})).is_err());
        assert!(validar_confirmacion("continuar", &json!({"id":"uno","confirmado":false})).is_err());
        assert!(validar_confirmacion("continuar", &json!({"id":"uno","confirmado":true})).is_ok());
    }
}

pub(crate) static CERROJO: std::sync::Mutex<()> = std::sync::Mutex::new(());
