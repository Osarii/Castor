//! Entorno aislado y compatibilidad del CLI; no inicia consultas al modelo.
use crate::asistente_proceso::ejecutar;
use fiber_rs::{cuentas_agente::{AlmacenCuentas, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, process::Command, sync::{Arc, Mutex, atomic::AtomicBool}, time::Duration};
use tauri::Manager;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum IA { #[serde(skip_deserializing)] Codex, Claude }
impl IA {
    fn nombre(self) -> &'static str { match self { Self::Codex => "codex", Self::Claude => "claude" } }
    fn proveedor(self) -> Proveedor { match self { Self::Codex => Proveedor::Codex, Self::Claude => Proveedor::Claude } }
}
pub(super) struct Carpeta(pub(super) PathBuf);
impl Carpeta {
    pub(super) fn nueva() -> Result<Self, String> {
        let ruta = std::env::temp_dir().join(format!("quimera-asistente-{}", uuid::Uuid::new_v4()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        { use std::os::unix::fs::DirBuilderExt; builder.mode(0o700); }
        builder.create(&ruta).map_err(|_| "No se pudo preparar la carpeta vacía")?;
        Ok(Self(ruta))
    }
}
impl Drop for Carpeta { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
pub(super) fn comando(app: &tauri::AppHandle, ia: IA, cuenta: Option<String>) -> Result<Command, String> {
    if ia == IA::Codex { return Err("Codex no ofrece una barrera verificada para desactivar todas sus herramientas en este asistente.".into()); }
    let bin = resolver_binario(ia.nombre(), None).ok_or("Claude Code no está instalado. Instálalo por separado y vuelve a comprobar.")?;
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
    let data = std::env::var_os("ORCHESTOR_DATA_DIR").or_else(|| std::env::var_os("CASTOR_DATA_DIR")).map(PathBuf::from)
        .unwrap_or(app.path().app_data_dir().map_err(|_| "No se pudo localizar la configuración de Quimera")?.join("fiber"));
    let store = AlmacenCuentas::para(&data, &PathBuf::from(home), ia.proveedor());
    let cuenta = match cuenta { Some(cuenta) => cuenta, None => store.elegida().map_err(|_| "Cuenta de Claude inválida. Revisa la cuenta elegida en Ajustes.")?.unwrap_or(PREDETERMINADA.into()) };
    let ruta = store.ruta(&cuenta).map_err(|_| "Cuenta de Claude inválida. Revisa la cuenta elegida en Ajustes.")?;
    let mut cmd = Command::new(bin);
    entorno_cuenta(&mut cmd, &cuenta, &ruta);
    cmd.env("DISABLE_AUTOUPDATER", "1").env("DISABLE_TELEMETRY", "1");
    cmd.args(["--safe-mode", "--setting-sources", "", "--settings", "{\"disableAllHooks\":true}"]);
    Ok(cmd)
}
fn entorno_cuenta(cmd: &mut Command, cuenta: &str, ruta: &std::path::Path) {
    cmd.env_clear();
    for key in ["HOME", "USER", "LOGNAME", "USERPROFILE", "PATH", "TMPDIR", "TEMP", "SystemRoot", "APPDATA", "LOCALAPPDATA"] {
        if let Some(v) = std::env::var_os(key) { cmd.env(key, v); }
    }
    if cuenta != PREDETERMINADA { cmd.env("CLAUDE_CONFIG_DIR", ruta); }
}
pub(super) fn configurar_consulta(cmd: &mut Command, instrucciones: &str, datos: &str) {
    // El comodín de disallowedTools bloquea también StructuredOutput, usado por json-schema.
    cmd.args(["--print", "--tools", "", "--strict-mcp-config", "--mcp-config", "{\"mcpServers\":{}}", "--no-session-persistence", "--disable-slash-commands", "--max-turns", "1", "--output-format", "json", "--json-schema", &crate::asistente_acciones::esquema(), "--system-prompt", instrucciones, "--", datos]);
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
pub(super) fn capacidades(base: &Command, dir: &Carpeta, cancel: &Arc<AtomicBool>) -> Result<String, String> {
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
    let (res_ver, res_help, res_max, res_desc) = std::thread::scope(|s| {
        let h_ver = s.spawn(|| correr(&["--version"]));
        let h_help = s.spawn(|| correr(&["--help"]));
        // auth help solo procesa argumentos: no lee una sesión ni consulta al modelo.
        let h_max = s.spawn(|| correr(&["--max-turns", "1", "auth", "help"]));
        let h_desc = s.spawn(|| correr(&["--quimera-opcion-inexistente", "auth", "help"]));
        (
            h_ver.join().unwrap_or_else(|_| Err("Fallo interno al verificar versión de Claude Code".into())),
            h_help.join().unwrap_or_else(|_| Err("Fallo interno al verificar ayuda de Claude Code".into())),
            h_max.join().unwrap_or_else(|_| Err("Fallo interno al verificar --max-turns".into())),
            h_desc.join().unwrap_or_else(|_| Err("Fallo interno al verificar opciones desconocidas".into())),
        )
    });
    let salida = res_ver?;
    let version = salida.split_whitespace().next().filter(|v| v.len() <= 40 && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .ok_or("Versión de Claude Code no reconocida. Actualiza el CLI y vuelve a comprobar.")?.to_string();
    let help = res_help?;
    let flags = ["--safe-mode", "--tools", "--strict-mcp-config", "--mcp-config", "--no-session-persistence", "--setting-sources", "--settings", "--disable-slash-commands", "--json-schema", "--output-format", "--system-prompt"];
    if flags.iter().any(|f| !help.contains(f)) {
        return Err(format!("Claude Code {version} incompatible: faltan barreras o salida estructurada. Actualiza el CLI y vuelve a comprobar."));
    }
    let prueba = res_max.map_err(|e| {
        if e == crate::asistente_proceso::FALLO_CLI { format!("Claude Code {version} incompatible: el parser rechaza --max-turns. Actualiza el CLI.") } else { e }
    })?;
    if !prueba.contains("auth") || !prueba.contains("status") {
        return Err(format!("Claude Code {version} incompatible: no se pudo verificar --max-turns. Actualiza el CLI."));
    }
    match res_desc {
        Err(e) if e == crate::asistente_proceso::FALLO_CLI => {},
        Err(e) => return Err(e),
        Ok(_) => return Err(format!("Claude Code {version} incompatible: el parser no rechaza opciones desconocidas.")),
    }
    if let Ok(mut cache) = CAPACIDAD.lock() { *cache = Some((bin, meta.len(), revision, version.clone())); }
    Ok(version)
}
pub(super) fn disponible(base: &Command, ia: IA, dir: &Carpeta, cancel: &Arc<AtomicBool>) -> Result<(), String> {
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
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;
    #[cfg(unix)]
    #[test]
    fn consulta_estructurada_sin_bloquear_la_herramienta_interna() {
        let cancel = Arc::new(AtomicBool::new(false));
        let contexto = crate::asistente_acciones::Contexto { proyectos: vec![], tareas: vec![], ventanas: vec![] };
        for instrucciones in [crate::asistente_acciones::INSTRUCCIONES, crate::coordinador::INSTRUCCIONES_PLAN] {
            let mut cmd = Command::new("/bin/sh");
            cmd.args(["-c", r#"
tools=no; turns=no; schema=no; mcp=no
while [ "$#" -gt 0 ]; do
    case "$1" in
        --disallowedTools)
            if [ "$2" = '*' ]; then
                echo '{"type":"result","subtype":"error_max_turns","is_error":true}'
                exit 1
            fi;;
        --tools) [ "$2" = '' ] && tools=si;;
        --max-turns) [ "$2" = 1 ] && turns=si;;
        --json-schema) [ -n "$2" ] && schema=si;;
        --mcp-config) [ "$2" = '{"mcpServers":{}}' ] && mcp=si;;
    esac
    shift
done
[ "$tools$turns$schema$mcp" = sisisisi ] || exit 2
echo '{"type":"result","subtype":"success","is_error":false,"num_turns":2,"result":"","structured_output":{"texto":"Propuesta","acciones":[]}}'
"#, "claude-falso"]);
            configurar_consulta(&mut cmd, instrucciones, "{}");
            let salida = ejecutar(&mut cmd, &cancel, Duration::from_secs(2)).unwrap();
            assert_eq!(crate::asistente_acciones::validar_salida(&salida, &contexto).unwrap().texto, "Propuesta");
            cmd.args(["--disallowedTools", "*"]);
            assert!(ejecutar(&mut cmd, &cancel, Duration::from_secs(2)).unwrap_err().contains("máximo de turnos"));
        }
    }
    #[cfg(unix)]
    #[test]
    fn sesion_claude_con_identidad_heredada() {
        // El subproceso evita cambiar el entorno global de pruebas concurrentes.
        if std::env::var("USER").as_deref() != Ok("quimera-p31") {
            let salida = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "asistente::cli::tests::sesion_claude_con_identidad_heredada", "--nocapture"])
                .env("USER", "quimera-p31").env("LOGNAME", "quimera-p31")
                .env("ANTHROPIC_API_KEY", "no-heredar").env("CLAUDE_CONFIG_DIR", "/ajena")
                .output().unwrap();
            assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stdout));
            return;
        }
        let dir = Carpeta::nueva().unwrap();
        let mut base = Command::new("/bin/sh");
        entorno_cuenta(&mut base, PREDETERMINADA, &dir.0);
        base.args(["-c", r#"
if [ "$USER" = quimera-p31 ] && [ "$LOGNAME" = quimera-p31 ] &&
   [ "${ANTHROPIC_API_KEY+x}" != x ] && [ "${CLAUDE_CONFIG_DIR+x}" != x ]; then
    echo '{"loggedIn":true,"authMethod":"claude.ai"}'
else
    echo '{"loggedIn":false}'
fi
"#]);
        let salida = copiar_comando(&base).output().unwrap();
        assert!(salida.status.success());
        assert!(suscripcion(IA::Claude, &String::from_utf8_lossy(&salida.stdout)));
        base.env_remove("USER");
        let salida = copiar_comando(&base).output().unwrap();
        assert!(!suscripcion(IA::Claude, &String::from_utf8_lossy(&salida.stdout)));
    }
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
  *--help*) echo '--safe-mode --tools --strict-mcp-config --mcp-config --no-session-persistence --setting-sources --settings --disable-slash-commands --json-schema --output-format --system-prompt';;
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
    fn identidad_de_cuenta_sin_credenciales() {
        for cuenta in [PREDETERMINADA, "personalizada"] {
            let mut cmd = Command::new("claude");
            cmd.env_clear();
            entorno_cuenta(&mut cmd, cuenta, std::path::Path::new("/perfil"));
            assert_eq!(cmd.get_envs().any(|(k, _)| k == "CLAUDE_CONFIG_DIR"), cuenta != PREDETERMINADA);
            assert_eq!(copiar_comando(&cmd).get_envs().collect::<Vec<_>>(), cmd.get_envs().collect::<Vec<_>>());
        }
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
}
