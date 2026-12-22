mod cli;
pub use cli::IA;
use cli::{Carpeta, con_cuenta, comando, disponible, capacidades, configurar_consulta, configurar_consulta_con_esquema};
use crate::{asistente_acciones::{Contexto, Respuesta, INSTRUCCIONES, validar_salida}, asistente_proceso::ejecutar};
use serde::Serialize;
use std::{sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tauri::{Emitter, Manager};

static ACTIVA: Mutex<Option<(String, Arc<AtomicBool>)>> = Mutex::new(None);
#[derive(Serialize)]
pub struct Disponibilidad { proveedores: Vec<IA>, version: String, cuenta: String }
#[tauri::command]
pub async fn asistente_proveedores(app: tauri::AppHandle, id: String, cuenta: Option<String>) -> Result<Disponibilidad, String> {
    if !app.get_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para comprobar los proveedores".into()); }
    let cancel = reservar(id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let (base, cuenta) = comando(&app, IA::Claude, cuenta)?;
        disponible(&base, IA::Claude, &cuenta, &dir, &cancel)?;
        Ok(Disponibilidad { proveedores: vec![IA::Claude], version: capacidades(&base, &dir, &cancel)?, cuenta })
    }).await.map_err(|_| "No se pudieron comprobar los proveedores")?
}
struct Turno;
impl Drop for Turno { fn drop(&mut self) { if let Ok(mut a) = ACTIVA.lock() { *a = None; } } }
#[tauri::command]
pub fn asistente_cancelar(id: String) {
    if let Ok(a) = ACTIVA.lock() { if let Some((actual, cancel)) = a.as_ref() { if actual == &id { cancel.store(true, Ordering::SeqCst); } } }
}
pub fn cancelar_activa() {
    if let Ok(a) = ACTIVA.lock() { if let Some((_, cancel)) = a.as_ref() { cancel.store(true, Ordering::SeqCst); } }
}
fn reservar(id: String) -> Result<Arc<AtomicBool>, String> {
    if uuid::Uuid::parse_str(&id).is_err() { return Err("Identificador inválido".into()); }
    let cancel = Arc::new(AtomicBool::new(false));
    let mut a = ACTIVA.lock().map_err(|_| "Asistente ocupado")?;
    if a.is_some() { return Err("Ya hay una consulta en curso".into()); }
    *a = Some((id, cancel.clone()));
    Ok(cancel)
}
#[tauri::command]
pub async fn asistente_consultar(app: tauri::AppHandle, id: String, proveedor: IA, mensaje: String, contexto: Contexto, cuenta: Option<String>, planificar: Option<bool>, confirmado: Option<bool>) -> Result<Respuesta, String> {
    if planificar == Some(true) { crate::coordinador::validar_confirmacion(cuenta.as_deref(), confirmado)?; }
    if uuid::Uuid::parse_str(&id).is_err() || mensaje.trim().is_empty() || mensaje.len() > 4000 || !contexto.validar() { return Err("Consulta fuera de los límites".into()); }
    if !app.get_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para consultar al asistente".into()); }
    let cancel = reservar(id.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let (mut cmd, cuenta) = comando(&app, proveedor, cuenta)?;
        disponible(&cmd, proveedor, &cuenta, &dir, &cancel)?;
        let datos = serde_json::json!({"mensaje":mensaje,"contexto":contexto}).to_string();
        cmd.current_dir(&dir.0);
        let instrucciones = if planificar == Some(true) { crate::coordinador::INSTRUCCIONES_PLAN } else { INSTRUCCIONES };
        configurar_consulta(&mut cmd, instrucciones, &datos);
        let _ = app.emit_to("main", "asistente:pensando", serde_json::json!({"id":id}));
        let salida = ejecutar(&mut cmd, &cancel, Duration::from_secs(60)).map_err(|e| con_cuenta(e, &cuenta))?;
        if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
        let respuesta = validar_salida(salida.trim(), &contexto)?;
        if planificar == Some(true) && !respuesta.acciones.is_empty() { return Err("La planificación solo admite un borrador sin acciones.".into()); }
        Ok(respuesta)
    }).await.map_err(|_| "No se pudo completar la consulta")?
}

/// Ejecuta una consulta de solo lectura (sin herramientas ni acceso al repo) usando el
/// mismo proveedor y las mismas barreras de Conversar, devolviendo la salida cruda del CLI.
pub(crate) async fn ejecutar_consulta_estructurada(
    app: tauri::AppHandle,
    id: String,
    proveedor: IA,
    cuenta: Option<String>,
    instrucciones: String,
    esquema: String,
    datos: String,
) -> Result<String, String> {
    if !app.get_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) {
        return Err("Vuelve a Quimera para consultar al asistente".into());
    }
    let cancel = reservar(id.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let (mut cmd, cuenta) = comando(&app, proveedor, cuenta)?;
        disponible(&cmd, proveedor, &cuenta, &dir, &cancel)?;
        cmd.current_dir(&dir.0);
        configurar_consulta_con_esquema(&mut cmd, &instrucciones, &esquema, &datos);
        let _ = app.emit_to("main", "asistente:pensando", serde_json::json!({"id": id}));
        let salida = ejecutar(&mut cmd, &cancel, Duration::from_secs(60)).map_err(|e| con_cuenta(e, &cuenta))?;
        if cancel.load(Ordering::SeqCst) {
            return Err("Consulta cancelada".into());
        }
        Ok(salida)
    })
    .await
    .map_err(|_| "No se pudo completar la consulta".to_string())?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancela_tambien_la_comprobacion_y_no_admite_dos_procesos() {
        assert!(reservar("invalido".into()).is_err());
        let cancel = reservar(uuid::Uuid::new_v4().to_string()).unwrap();
        let _turno = Turno;
        assert!(reservar(uuid::Uuid::new_v4().to_string()).is_err());
        cancelar_activa();
        assert!(cancel.load(Ordering::SeqCst));
    }
}
