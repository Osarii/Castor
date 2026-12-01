//! Reutiliza la consulta por cuenta existente; ninguna respuesta del proveedor entra por IPC.
use serde_json::{json, Value};
use std::path::PathBuf;
use fiber_rs::{cuentas_agente::{validar_id, Proveedor}, cerebro::cupos};

pub(super) async fn ejecutar(app: tauri::AppHandle, data: PathBuf, accion: String, datos: Value) -> Result<Value, String> {
    let p = datos["proveedor"].as_str().ok_or("CEREBRO_CUPOS: falta proveedor")?.to_owned();
    let id = datos["cuenta"].as_str().ok_or("CEREBRO_CUPOS: falta cuenta")?.to_owned();
    validar_id(&id)?;
    let tipo = match p.as_str() { "codex" => Proveedor::Codex, "claude" => Proveedor::Claude, "agy" => Proveedor::Agy, _ => return Err("CEREBRO_CUPOS: proveedor inválido".into()) };
    let almacen = crate::cuentas_codex::almacen_agente(&app, tipo)?;
    let id_perfil = id.clone();
    let perfil = tauri::async_runtime::spawn_blocking(move || almacen.ruta(&id_perfil))
        .await.map_err(|_| "CEREBRO_CUPOS: falló la lectura de cuenta")??;
    let lectura = if accion == "cupos_consultar" {
        Some(serde_json::to_value(crate::cuotas::cuota_cuenta(app, p.clone(), id).await?).map_err(|e| e.to_string())?)
    } else { None };
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(v) = &lectura { cupos::confirmar_lectura(&data, &p, &perfil, v)?; }
        Ok(json!({ "clave": cupos::clave(&p, &perfil), "lectura": lectura,
            "estado": cupos::comando(&data, "cupos_estado", Value::Null)? }))
    }).await.map_err(|_| "CEREBRO_CUPOS: falló la consulta".to_owned())?
}
