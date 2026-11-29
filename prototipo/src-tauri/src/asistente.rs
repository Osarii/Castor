use crate::{asistente_acciones::{Contexto, Respuesta, INSTRUCCIONES, validar}, asistente_proceso::ejecutar};
use fiber_rs::{cuentas_agente::{AlmacenCuentas, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Command, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tauri::Manager;

static ACTIVA: Mutex<Option<(String, Arc<AtomicBool>)>> = Mutex::new(None);
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum IA { #[serde(skip_deserializing)] Codex, Claude }
impl IA {
    fn nombre(self) -> &'static str { match self { Self::Codex => "codex", Self::Claude => "claude" } }
    fn proveedor(self) -> Proveedor { match self { Self::Codex => Proveedor::Codex, Self::Claude => Proveedor::Claude } }
}
struct Carpeta(PathBuf);
impl Carpeta {
    fn nueva() -> Result<Self, String> {
        let ruta = std::env::temp_dir().join(format!("quimera-asistente-{}", uuid::Uuid::new_v4()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        { use std::os::unix::fs::DirBuilderExt; builder.mode(0o700); }
        builder.create(&ruta).map_err(|_| "No se pudo preparar la carpeta vacía")?;
        Ok(Self(ruta))
    }
}
impl Drop for Carpeta { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
fn comando(app: &tauri::AppHandle, ia: IA) -> Result<Command, String> {
    if ia == IA::Codex { return Err("Codex no ofrece una barrera verificada para desactivar todas sus herramientas en este asistente.".into()); }
    let bin = resolver_binario(ia.nombre(), None).ok_or("Herramienta no instalada")?;
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").or_else(|| std::env::var_os("CASTOR_DATA_DIR")).map(PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    let store = AlmacenCuentas::para(&data, &PathBuf::from(home), ia.proveedor());
    let cuenta = store.elegida()?.unwrap_or(PREDETERMINADA.into());
    let ruta = store.ruta(&cuenta)?;
    let mut cmd = Command::new(bin);
    cmd.env_clear();
    for key in ["HOME", "USERPROFILE", "PATH", "TMPDIR", "TEMP", "SystemRoot", "APPDATA", "LOCALAPPDATA"] {
        if let Some(v) = std::env::var_os(key) { cmd.env(key, v); }
    }
    cmd.env(if ia == IA::Codex { "CODEX_HOME" } else { "CLAUDE_CONFIG_DIR" }, ruta);
    cmd.env("DISABLE_AUTOUPDATER", "1").env("DISABLE_TELEMETRY", "1");
    cmd.args(["--safe-mode", "--setting-sources", "", "--settings", "{\"disableAllHooks\":true}"]);
    Ok(cmd)
}
fn suscripcion(ia: IA, s: &str) -> bool {
    match ia {
        IA::Codex => s.to_ascii_lowercase().contains("logged in using chatgpt"),
        IA::Claude => serde_json::from_str::<serde_json::Value>(s).ok().is_some_and(|v| v["loggedIn"] == true && v["authMethod"] == "claude.ai"),
    }
}
fn copiar_comando(base: &Command) -> Command {
    let mut cmd = Command::new(base.get_program());
    cmd.args(base.get_args());
    cmd.env_clear();
    for (key, value) in base.get_envs() { if let Some(value) = value { cmd.env(key, value); } }
    cmd
}
fn disponible(base: &Command, ia: IA, dir: &Carpeta, cancel: &Arc<AtomicBool>) -> bool {
    let mut cmd = copiar_comando(base);
    cmd.current_dir(&dir.0);
    if ia == IA::Codex { cmd.arg("exec"); }
    cmd.arg("--help");
    let Ok(help) = ejecutar(&mut cmd, cancel, Duration::from_secs(5)) else { return false; };
    let flags: &[&str] = match ia {
        IA::Codex => &["--ignore-user-config", "--ignore-rules", "--ephemeral"],
        IA::Claude => &["--safe-mode", "--tools", "--disallowedTools", "--strict-mcp-config", "--no-session-persistence", "--setting-sources", "--settings", "--disable-slash-commands", "--max-turns"],
    };
    // Versiones sin las barreras necesarias no se ofrecen.
    if flags.iter().any(|f| !help.contains(f)) { return false; }
    let mut cmd = copiar_comando(base);
    cmd.current_dir(&dir.0);
    match ia {
        IA::Codex => { cmd.args(["--ignore-user-config", "login", "status"]); }
        IA::Claude => { cmd.args(["auth", "status", "--json"]); }
    }
    ejecutar(&mut cmd, cancel, Duration::from_secs(5)).is_ok_and(|s| suscripcion(ia, &s))
}
#[tauri::command]
pub async fn asistente_proveedores(app: tauri::AppHandle, id: String) -> Result<Vec<IA>, String> {
    if !app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para comprobar los proveedores".into()); }
    let cancel = reservar(id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        Ok([IA::Codex, IA::Claude].into_iter().filter(|ia| comando(&app, *ia).is_ok_and(|base| disponible(&base, *ia, &dir, &cancel))).collect())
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
pub async fn asistente_consultar(app: tauri::AppHandle, id: String, proveedor: IA, mensaje: String, contexto: Contexto) -> Result<Respuesta, String> {
    if uuid::Uuid::parse_str(&id).is_err() || mensaje.trim().is_empty() || mensaje.len() > 4000 || !contexto.validar() { return Err("Consulta fuera de los límites".into()); }
    if !app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para consultar al asistente".into()); }
    let cancel = reservar(id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let mut cmd = comando(&app, proveedor)?;
        if !disponible(&cmd, proveedor, &dir, &cancel) { return Err("El proveedor no tiene una sesión de suscripción compatible".into()); }
        let datos = serde_json::json!({"mensaje":mensaje,"contexto":contexto}).to_string();
        cmd.current_dir(&dir.0);
        cmd.args(["--print", "--tools", "", "--disallowedTools", "*", "--strict-mcp-config", "--mcp-config", "{\"mcpServers\":{}}", "--no-session-persistence", "--disable-slash-commands", "--max-turns", "1", "--system-prompt", INSTRUCCIONES, "--", &datos]);
        let salida = ejecutar(&mut cmd, &cancel, Duration::from_secs(60))?;
        if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
        validar(salida.trim(), &contexto)
    }).await.map_err(|_| "No se pudo completar la consulta")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solo_suscripciones_y_proveedores_cerrados() {
        assert!(suscripcion(IA::Claude, r#"{"loggedIn":true,"authMethod":"claude.ai"}"#));
        assert!(!suscripcion(IA::Claude, r#"{"loggedIn":true,"authMethod":"api_key"}"#));
        assert!(!suscripcion(IA::Claude, r#"{"loggedIn":false,"authMethod":"claude.ai"}"#));
        assert!(serde_json::from_str::<IA>("\"shell\"").is_err());
        assert!(serde_json::from_str::<IA>("\"codex\"").is_err());
    }
    #[test]
    fn las_comprobaciones_conservan_el_entorno_y_las_barreras() {
        let mut base = Command::new("proveedor-de-prueba");
        base.env_clear().env("HOME", "/vacio").args(["--safe-mode", "--settings", "{\"disableAllHooks\":true}"]);
        let copia = copiar_comando(&base);
        assert_eq!(copia.get_args().collect::<Vec<_>>(), base.get_args().collect::<Vec<_>>());
        assert_eq!(copia.get_envs().collect::<Vec<_>>(), base.get_envs().collect::<Vec<_>>());
    }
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
