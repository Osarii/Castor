use crate::cuotas::LimitesCodex;

#[tauri::command]
pub async fn limites_codex(app: tauri::AppHandle) -> Result<LimitesCodex, String> {
    let copia = app.clone();
    let elegida = tauri::async_runtime::spawn_blocking(move || {
        crate::cuentas_codex::almacen_agente(&copia, fiber_rs::cuentas_agente::Proveedor::Codex)?.elegida()
    }).await.map_err(|_| "No se pudo leer la cuenta elegida")??.unwrap_or_else(|| "predeterminada".into());
    let lectura = crate::cuotas::cuota_cuenta(app, "codex".into(), elegida).await?;
    lectura.datos.ok_or_else(|| lectura.motivo.unwrap_or_else(|| "Codex no devolvió límites".into()))
}
