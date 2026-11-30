use crate::{asistente_acciones::{Contexto, Respuesta, INSTRUCCIONES, esquema, validar_salida}, asistente_proceso::ejecutar};
use fiber_rs::{cuentas_agente::{AlmacenCuentas, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Command, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, time::Duration};
use tauri::{Emitter, Manager};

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
fn comando(app: &tauri::AppHandle, ia: IA, cuenta: Option<String>) -> Result<Command, String> {
    if ia == IA::Codex { return Err("Codex no ofrece una barrera verificada para desactivar todas sus herramientas en este asistente.".into()); }
    let bin = resolver_binario(ia.nombre(), None).ok_or("Claude Code no está instalado. Instálalo por separado y vuelve a comprobar.")?;
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").or_else(|| std::env::var_os("CASTOR_DATA_DIR")).map(PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|_| "No se pudo localizar la configuración de Quimera")?.join("fiber"));
    let store = AlmacenCuentas::para(&data, &PathBuf::from(home), ia.proveedor());
    let cuenta = match cuenta { Some(cuenta) => cuenta, None => store.elegida().map_err(|_| "Cuenta de Claude inválida. Revisa la cuenta elegida en Ajustes.")?.unwrap_or(PREDETERMINADA.into()) };
    let ruta = store.ruta(&cuenta).map_err(|_| "Cuenta de Claude inválida. Revisa la cuenta elegida en Ajustes.")?;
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
// Una entrada por ejecutable y revisión del archivo; nunca cachea la sesión.
static CAPACIDAD: Mutex<Option<(PathBuf, u64, std::time::SystemTime, String)>> = Mutex::new(None);
fn capacidades(base: &Command, dir: &Carpeta, cancel: &Arc<AtomicBool>) -> Result<String, String> {
    let bin = PathBuf::from(base.get_program());
    let meta = std::fs::metadata(&bin).map_err(|_| "Claude Code no está instalado. Instálalo por separado y vuelve a comprobar.")?;
    let revision = meta.modified().map_err(|_| "No se pudo comprobar el ejecutable de Claude Code")?;
    if let Ok(cache) = CAPACIDAD.lock() {
        if let Some((ruta, tam, fecha, version)) = cache.as_ref() {
            if ruta == &bin && *tam == meta.len() && *fecha == revision { return Ok(version.clone()); }
        }
    }
    let correr = |args: &[&str]| {
        let mut cmd = copiar_comando(base);
        cmd.current_dir(&dir.0).args(args);
        ejecutar(&mut cmd, cancel, Duration::from_secs(5))
    };
    let salida = correr(&["--version"])?;
    let version = salida.split_whitespace().next().filter(|v| v.len() <= 40 && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .ok_or("Versión de Claude Code no reconocida. Actualiza el CLI y vuelve a comprobar.")?.to_string();
    let help = correr(&["--help"])?;
    let flags = ["--safe-mode", "--tools", "--disallowedTools", "--strict-mcp-config", "--mcp-config", "--no-session-persistence", "--setting-sources", "--settings", "--disable-slash-commands", "--json-schema", "--output-format", "--system-prompt"];
    if flags.iter().any(|f| !help.contains(f)) {
        return Err(format!("Claude Code {version} incompatible: faltan barreras o salida estructurada. Actualiza el CLI y vuelve a comprobar."));
    }
    // auth help solo procesa argumentos: no lee una sesión ni consulta al modelo.
    let prueba = correr(&["--max-turns", "1", "auth", "help"]).map_err(|e| {
        if e == crate::asistente_proceso::FALLO_CLI { format!("Claude Code {version} incompatible: el parser rechaza --max-turns. Actualiza el CLI.") } else { e }
    })?;
    if !prueba.contains("auth") || !prueba.contains("status") {
        return Err(format!("Claude Code {version} incompatible: no se pudo verificar --max-turns. Actualiza el CLI."));
    }
    match correr(&["--quimera-opcion-inexistente", "auth", "help"]) {
        Err(e) if e == crate::asistente_proceso::FALLO_CLI => {},
        Err(e) => return Err(e),
        Ok(_) => return Err(format!("Claude Code {version} incompatible: el parser no rechaza opciones desconocidas.")),
    }
    if let Ok(mut cache) = CAPACIDAD.lock() { *cache = Some((bin, meta.len(), revision, version.clone())); }
    Ok(version)
}
fn disponible(base: &Command, ia: IA, dir: &Carpeta, cancel: &Arc<AtomicBool>) -> Result<(), String> {
    let version = capacidades(base, dir, cancel)?;
    let mut cmd = copiar_comando(base);
    cmd.current_dir(&dir.0).args(["auth", "status", "--json"]);
    let salida = ejecutar(&mut cmd, cancel, Duration::from_secs(5)).map_err(|e| {
        if e == crate::asistente_proceso::FALLO_CLI { format!("Claude Code {version}: no se pudo comprobar la sesión. Inicia sesión en el CLI con la cuenta elegida en Ajustes.") } else { e }
    })?;
    let datos: serde_json::Value = serde_json::from_str(&salida).map_err(|_| "Estado de sesión del CLI inválido. Actualiza Claude Code y vuelve a comprobar.")?;
    if datos["loggedIn"] != true { return Err(format!("Claude Code {version}: sesión ausente. Inicia sesión en el CLI y vuelve a comprobar.")); }
    if !suscripcion(ia, &salida) { return Err(format!("Claude Code {version}: cuenta incompatible. Elige una sesión de suscripción claude.ai en Ajustes.")); }
    Ok(())
}
#[derive(Serialize)]
pub struct Disponibilidad { proveedores: Vec<IA>, version: String }
#[tauri::command]
pub async fn asistente_proveedores(app: tauri::AppHandle, id: String) -> Result<Disponibilidad, String> {
    if !app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para comprobar los proveedores".into()); }
    let cancel = reservar(id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let base = comando(&app, IA::Claude, None)?;
        disponible(&base, IA::Claude, &dir, &cancel)?;
        Ok(Disponibilidad { proveedores: vec![IA::Claude], version: capacidades(&base, &dir, &cancel)? })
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
    if !app.get_webview_window("main").is_some_and(|w| w.is_focused().unwrap_or(false) && w.is_visible().unwrap_or(false)) { return Err("Vuelve a Quimera para consultar al asistente".into()); }
    let cancel = reservar(id.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = Turno;
        let dir = Carpeta::nueva()?;
        let mut cmd = comando(&app, proveedor, cuenta)?;
        disponible(&cmd, proveedor, &dir, &cancel)?;
        let datos = serde_json::json!({"mensaje":mensaje,"contexto":contexto}).to_string();
        cmd.current_dir(&dir.0);
        let instrucciones = if planificar == Some(true) { crate::coordinador::INSTRUCCIONES_PLAN } else { INSTRUCCIONES };
        cmd.args(["--print", "--tools", "", "--disallowedTools", "*", "--strict-mcp-config", "--mcp-config", "{\"mcpServers\":{}}", "--no-session-persistence", "--disable-slash-commands", "--max-turns", "1", "--output-format", "json", "--json-schema", &esquema(), "--system-prompt", instrucciones, "--", &datos]);
        let _ = app.emit_to("main", "asistente:pensando", serde_json::json!({"id":id}));
        let salida = ejecutar(&mut cmd, &cancel, Duration::from_secs(60))?;
        if cancel.load(Ordering::SeqCst) { return Err("Consulta cancelada".into()); }
        let respuesta = validar_salida(salida.trim(), &contexto)?;
        if planificar == Some(true) && !respuesta.acciones.is_empty() { return Err("La planificación solo admite un borrador sin acciones.".into()); }
        Ok(respuesta)
    }).await.map_err(|_| "No se pudo completar la consulta")?
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn parser_oculto_cache_incompatibilidad_y_sesion_sin_modelos() {
        use std::os::unix::fs::PermissionsExt;
        fn fixture(modo: &str) -> (Carpeta, Command) {
            let dir = Carpeta::nueva().unwrap();
            let bin = dir.0.join("claude-fixture");
            std::fs::write(&bin, r#"#!/bin/sh
printf '%s\n' "$*" >> "$REGISTRO"
case "$*" in
  *--version*) echo '2.1.312 (Claude Code)';;
  *--quimera-opcion-inexistente*)
    if [ "$MODO" = tolerante ]; then echo 'auth status'; else echo 'diagnóstico privado' >&2; exit 1; fi;;
  *--max-turns*)
    if [ "$MODO" = incompatible ]; then echo 'diagnóstico privado' >&2; exit 1; fi
    echo 'Usage: claude auth [options] [command] status';;
  *--help*) echo '--safe-mode --tools --disallowedTools --strict-mcp-config --mcp-config --no-session-persistence --setting-sources --settings --disable-slash-commands --json-schema --output-format --system-prompt';;
  *'auth status --json'*)
    case "$MODO" in
      ausente) echo '{"loggedIn":false}';;
      api) echo '{"loggedIn":true,"authMethod":"api_key"}';;
      corrupto) echo 'diagnóstico privado';;
      *) echo '{"loggedIn":true,"authMethod":"claude.ai"}';;
    esac;;
  *) echo 'Nunca consultar un modelo desde esta prueba' >&2; exit 1;;
esac
"#).unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
            let mut cmd = Command::new(bin);
            cmd.env_clear().env("REGISTRO", dir.0.join("invocaciones")).env("MODO", modo)
                .args(["--safe-mode", "--setting-sources", "", "--settings", "{\"disableAllHooks\":true}"]);
            (dir, cmd)
        }
        let cancel = Arc::new(AtomicBool::new(false));
        let (dir, base) = fixture("compatible");
        assert_eq!(capacidades(&base, &dir, &cancel).unwrap(), "2.1.312");
        assert_eq!(capacidades(&base, &dir, &cancel).unwrap(), "2.1.312");
        disponible(&base, IA::Claude, &dir, &cancel).unwrap();
        disponible(&base, IA::Claude, &dir, &cancel).unwrap();
        let log = std::fs::read_to_string(dir.0.join("invocaciones")).unwrap();
        assert_eq!(log.lines().count(), 6); // Cuatro pruebas de capacidad, dos de sesión.
        assert_eq!(log.matches("auth status --json").count(), 2);
        assert!(!log.contains("--print"));
        assert!(log.lines().all(|l| l.contains("--safe-mode") && l.contains("disableAllHooks")));
        // Un reemplazo del binario invalida la entrada, incluso con la misma ruta.
        let bin = PathBuf::from(base.get_program());
        let script = std::fs::read_to_string(&bin).unwrap();
        std::fs::write(&bin, script.replace("2.1.312", "2.1.9999")).unwrap();
        assert_eq!(capacidades(&base, &dir, &cancel).unwrap(), "2.1.9999");
        for (modo, motivo) in [("incompatible", "parser rechaza --max-turns"), ("tolerante", "parser no rechaza"), ("ausente", "sesión ausente"), ("api", "cuenta incompatible"), ("corrupto", "Estado de sesión del CLI inválido")] {
            let (dir, base) = fixture(modo);
            let error = disponible(&base, IA::Claude, &dir, &cancel).unwrap_err();
            assert!(error.contains(motivo), "{modo}: {error}");
            assert!(!error.contains("diagnóstico privado"));
        }
        let (dir, base) = fixture("compatible");
        cancel.store(true, Ordering::SeqCst);
        assert_eq!(capacidades(&base, &dir, &cancel).unwrap_err(), "Consulta cancelada");
    }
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
