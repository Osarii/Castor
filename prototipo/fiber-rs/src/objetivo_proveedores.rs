//! Diagnóstico de disponibilidad de proveedores (Claude, Codex y Antigravity) para objetivos persistentes.
//!
//! Evalúa:
//! - Existencia y permisos de ejecución del binario.
//! - Salida de `--version` con tiempo límite acotado.
//! - Estado de sesión para Claude (`auth status --json`) y Codex (`login status`).
//!
//! PRIVACIDAD: Las categorías de diagnóstico devueltas NUNCA contienen correos, identificadores
//! de usuario, tokens ni datos personales o de la cuenta.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const ENV_CLAUDE_BIN: &str = "ORCHESTOR_CLAUDE_BIN";
pub const ENV_CODEX_BIN: &str = "ORCHESTOR_CODEX_BIN";
pub const ENV_AGY_BIN: &str = "ORCHESTOR_AGY_BIN";

/// Variables del entorno que se pasan a los CLI aunque se limpie el resto.
const VARS_HEREDADAS: &[&str] = &[
    "HOME",
    "USER",
    "LOGNAME",
    "USERPROFILE",
    "SystemRoot",
    "SYSTEMROOT",
    "windir",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
    "TEMP",
    "TMP",
    "COMSPEC",
    "PATHEXT",
];

pub const TIMEOUT_MS_DEFECTO: u64 = 5000;
pub const MAX_BYTES_SALIDA: usize = 8192;

/// Categorías de estado de sesión.
pub const SESION_ACTIVA: &str = "sesion_activa";
pub const SIN_SESION: &str = "sin_sesion";
pub const NO_COMPROBABLE: &str = "no_comprobable";
pub const NO_INSTALADO: &str = "no_instalado";
pub const ERROR_DE_EJECUCION: &str = "error_de_ejecucion";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticoProveedor {
    pub id: String,
    pub disponible: bool,
    pub binario: Option<String>,
    pub version_ok: bool,
    pub estado_sesion: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticoProveedores {
    pub claude: DiagnosticoProveedor,
    pub codex: DiagnosticoProveedor,
    pub antigravity: DiagnosticoProveedor,
}

#[derive(Debug, Clone)]
struct SalidaAcotada {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
    spawn_error: bool,
}

/// Ejecuta un comando acotado con límite estricto de tiempo y captura acotada de salida.
fn ejecutar_acotado(
    ejecutable: &Path,
    args: &[&str],
    timeout_ms: u64,
    env_vars: Option<&HashMap<String, String>>,
) -> SalidaAcotada {
    let path_val = path_para_cli(Some(ejecutable), std::env::var_os("PATH").as_deref());

    let mut cmd = Command::new(ejecutable);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_clear()
        .env("PATH", path_val)
        .env("LANG", "C")
        .env("LC_ALL", "C");
    // Solo se heredan variables de sistema imprescindibles: sin `SystemRoot`,
    // `APPDATA` y similares, los CLI de Windows (Bun) abortan antes de responder.
    for clave in VARS_HEREDADAS {
        if let Some(valor) = std::env::var_os(clave) {
            cmd.env(clave, valor);
        }
    }

    if let Some(extra_env) = env_vars {
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
    }

    match crate::proceso::ejecutar(&mut cmd, MAX_BYTES_SALIDA, Some(Duration::from_millis(timeout_ms))) {
        Ok(salida) => SalidaAcotada {
            exit_code: salida.status.code(),
            stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
            timed_out: false,
            spawn_error: false,
        },
        Err(error) => SalidaAcotada {
            exit_code: None,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: error.kind() == std::io::ErrorKind::TimedOut,
            spawn_error: error.kind() != std::io::ErrorKind::TimedOut,
        },
    }
}

/// PATH para ejecutar un CLI de agente desde la app de escritorio.
///
/// Al abrirse desde el Finder, macOS entrega un PATH mínimo (`/usr/bin:/bin:…`).
/// Codex se instala como script `#!/usr/bin/env node`, así que sin la carpeta de
/// `node` termina con «env: node: No such file or directory» y la sesión parece
/// no comprobable. Se antepone la carpeta del binario (y la de su destino real si
/// es un enlace) y se agregan las ubicaciones habituales que falten.
pub fn path_para_cli(binario: Option<&Path>, heredado: Option<&std::ffi::OsStr>) -> std::ffi::OsString {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut agregar = |d: PathBuf| { if !d.as_os_str().is_empty() && !dirs.contains(&d) { dirs.push(d); } };
    if let Some(bin) = binario {
        if let Some(padre) = bin.parent() { agregar(padre.to_path_buf()); }
        if let Some(padre) = std::fs::canonicalize(bin).ok().as_deref().and_then(Path::parent) { agregar(padre.to_path_buf()); }
    }
    for d in std::env::split_paths(heredado.unwrap_or_default()) { agregar(d); }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        agregar(home.join(".local").join("bin"));
        agregar(home.join(".bun").join("bin"));
    }
    if cfg!(target_os = "macos") {
        agregar(PathBuf::from("/opt/homebrew/bin"));
        agregar(PathBuf::from("/opt/local/bin"));
    }
    if cfg!(unix) {
        for d in ["/usr/local/bin", "/usr/bin", "/bin"] { agregar(PathBuf::from(d)); }
    }
    std::env::join_paths(dirs).unwrap_or_default()
}

/// Comprueba si una ruta corresponde a un archivo ejecutable.
pub fn es_archivo_ejecutable(ruta: &Path) -> bool {
    if !ruta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = ruta.metadata() {
            return metadata.permissions().mode() & 0o111 != 0;
        }
        false
    }
    #[cfg(windows)]
    {
        true
    }
}

/// Resuelve la ruta al ejecutable de un proveedor considerando variables de entorno o PATH.
pub fn resolver_binario(id: &str, env: Option<&HashMap<String, String>>) -> Option<PathBuf> {
    let agente = crate::registro_agentes::agente(id)?;
    let clave_env = agente.env_binario;
    if clave_env.is_empty() {
        return (id == "personalizado").then(|| crate::agente_personalizado::leer().ok().flatten()).flatten()
            .filter(|p| p.salida.is_some()).map(|p| p.ejecutable).filter(|p| es_archivo_ejecutable(p));
    }
    let nombre_defecto = agente.binario;
    // 1. Revisar si está en el mapa `env` provisto
    if let Some(mapa) = env {
        if let Some(val) = mapa.get(clave_env) {
            let p = PathBuf::from(val.trim());
            if !val.trim().is_empty() && es_archivo_ejecutable(&p) {
                return Some(p);
            }
        }
    }

    if let Some(path) = env.and_then(|e| e.get("PATH")) {
        if let Some(bin) = en_path(nombre_defecto, path.as_ref()) { return Some(bin); }
        // Un entorno explícito no consulta las ubicaciones del proceso.
        return None;
    }

    // 2. Revisar variable de entorno del proceso
    if let Ok(val) = std::env::var(clave_env) {
        let p = PathBuf::from(val.trim());
        if !val.trim().is_empty() && es_archivo_ejecutable(&p) {
            return Some(p);
        }
    }

    // 3. Buscar en directorios del PATH
    if let Some(bin) = std::env::var_os("PATH").and_then(|p| en_path(nombre_defecto, &p)) {
        return Some(bin);
    }

    // 4. Ubicaciones de instalación habituales que no siempre están en el PATH
    //    (una app de escritorio hereda un PATH reducido, y en Windows los
    //    instaladores de Claude, Codex y Antigravity no lo modifican).
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    candidatos_instalacion(nombre_defecto, home.as_deref(), local.as_deref())
        .into_iter()
        .find(|c| es_archivo_ejecutable(c))
}

fn en_path(nombre: &str, path: &std::ffi::OsStr) -> Option<PathBuf> {
    std::env::split_paths(path).find_map(|dir| {
        let bin = dir.join(nombre);
        if es_archivo_ejecutable(&bin) { return Some(bin); }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{nombre}.exe"));
            if es_archivo_ejecutable(&exe) { return Some(exe); }
        }
        None
    })
}

/// Rutas donde cada proveedor suele instalarse fuera del PATH, en orden de preferencia.
pub fn candidatos_instalacion(
    nombre: &str,
    home: Option<&Path>,
    local_appdata: Option<&Path>,
) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(h) = home {
        dirs.push(h.join(".local").join("bin"));
        if nombre == "agy" {
            dirs.push(h.join(".gemini").join("bin"));
        }
    }
    if cfg!(target_os = "macos") {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }
    if nombre == "codex" {
        if let Some(l) = local_appdata {
            // %LOCALAPPDATA%\OpenAI\Codex\bin\<hash>\codex.exe
            let base = l.join("OpenAI").join("Codex").join("bin");
            if let Ok(entradas) = std::fs::read_dir(&base) {
                let mut subs: Vec<PathBuf> = entradas
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect();
                subs.sort();
                dirs.extend(subs);
            }
        }
    }
    let mut cands = Vec::new();
    for d in dirs {
        cands.push(d.join(nombre));
        cands.push(d.join(format!("{nombre}.exe")));
    }
    cands
}

/// Comprueba la versión del ejecutable invocando `--version` con un tiempo límite.
pub fn verificar_version(ejecutable: &Path, timeout_ms: u64) -> bool {
    let salida = ejecutar_acotado(ejecutable, &["--version"], timeout_ms, None);
    !salida.timed_out && !salida.spawn_error && salida.exit_code == Some(0)
}

/// Lee solo un número de versión del CLI, sin exponer su salida diagnóstica.
pub fn version_cli(ejecutable: &Path) -> Option<String> {
    let salida = ejecutar_acotado(ejecutable, &["--version"], TIMEOUT_MS_DEFECTO, None);
    if salida.timed_out || salida.exit_code != Some(0) {
        return None;
    }
    let version = salida.stdout.split_whitespace().chain(salida.stderr.split_whitespace())
        .take(16)
        .filter(|s| s.len() <= 64)
        .find_map(|s| {
            let s = s.trim_start_matches('v');
            let mut partes = s.split('.');
            (partes.clone().count() == 3 && partes.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())))
                .then(|| s.to_owned())
        });
    version
}

/// Comprueba el estado de sesión de un proveedor acotadamente.
///
/// Solo se devuelve la categoría de diagnóstico. La salida del comando nunca
/// es devuelta directamente ya que puede contener información de cuenta o tokens.
pub fn sesion(id: &str, binario: Option<&Path>) -> &'static str {
    if crate::revision_api::admite(id) {
        return if crate::revision_api::disponible(id) { SESION_ACTIVA } else { SIN_SESION };
    }
    if binario.is_some_and(es_archivo_ejecutable) && crate::api_cli::usa_llave(id) {
        return SESION_ACTIVA;
    }
    sesion_con_entorno(id, binario, None)
}

pub fn sesion_codex_en(binario: Option<&Path>, codex_home: &Path) -> &'static str {
    let env = HashMap::from([("CODEX_HOME".into(), codex_home.to_string_lossy().into_owned())]);
    sesion_con_entorno("codex", binario, Some(&env))
}

/// `agy` no ofrece un comando de estado de autenticación; no se consulta el modelo.
pub fn sesion_agy(binario: Option<&Path>) -> &'static str {
    if binario.is_some_and(es_archivo_ejecutable) { NO_COMPROBABLE } else { NO_INSTALADO }
}

pub fn sesion_con_entorno(id: &str, binario: Option<&Path>, env: Option<&HashMap<String, String>>) -> &'static str {
    let Some(ruta) = binario.filter(|r| es_archivo_ejecutable(r)) else {
        return NO_INSTALADO;
    };

    #[cfg(target_os = "macos")]
    if id == "claude" && env.and_then(|env| env.get("CLAUDE_CONFIG_DIR"))
        .and_then(|dir| crate::agents::claude_oauth::leer(Path::new(dir))).is_some()
    {
        return SESION_ACTIVA;
    }

    let args: &[&str] = match id {
        "claude" => &["auth", "status", "--json"],
        "codex" => &["login", "status"],
        "antigravity" | "agy" => return NO_COMPROBABLE,
        _ => return NO_COMPROBABLE,
    };

    let res = ejecutar_acotado(ruta, args, TIMEOUT_MS_DEFECTO, env);

    if res.timed_out {
        return NO_COMPROBABLE;
    }
    if res.spawn_error
        || res
            .stderr
            .to_ascii_lowercase()
            .contains("permission denied")
        || res
            .stderr
            .to_ascii_lowercase()
            .contains("permiso denegado")
    {
        return ERROR_DE_EJECUCION;
    }

    match id {
        "claude" => {
            match serde_json::from_str::<Value>(&res.stdout)
                .ok()
                .and_then(|v| v.get("loggedIn").and_then(Value::as_bool))
            {
                Some(true) if res.exit_code == Some(0) => SESION_ACTIVA,
                Some(false) => SIN_SESION,
                _ => NO_COMPROBABLE,
            }
        }
        "codex" => {
            let salida = format!("{}\n{}", res.stdout, res.stderr).to_ascii_lowercase();
            if salida.lines().any(|l| l.trim().starts_with("not logged in")) {
                SIN_SESION
            } else if res.exit_code == Some(0)
                && salida.lines().any(|l| l.trim().starts_with("logged in"))
            {
                SESION_ACTIVA
            } else {
                NO_COMPROBABLE
            }
        }
        _ => NO_COMPROBABLE,
    }
}

/// Diagnostica un proveedor específico.
/// Permite inyectar directamente la ruta del binario (útil en pruebas con scripts falsos).
pub fn diagnosticar_proveedor(
    id: &str,
    binario_inyectado: Option<&Path>,
    env: Option<&HashMap<String, String>>,
) -> DiagnosticoProveedor {
    let ruta_res = match binario_inyectado {
        Some(p) if es_archivo_ejecutable(p) => Some(p.to_path_buf()),
        _ => resolver_binario(id, env),
    };

    let Some(bin_path) = ruta_res else {
        return DiagnosticoProveedor {
            id: id.to_string(),
            disponible: false,
            binario: None,
            version_ok: false,
            estado_sesion: NO_INSTALADO.to_string(),
        };
    };

    let version_ok = verificar_version(&bin_path, TIMEOUT_MS_DEFECTO);
    let estado_ses = sesion(id, Some(&bin_path));

    let disponible = version_ok
        && (estado_ses == SESION_ACTIVA
            || estado_ses == SIN_SESION
            || estado_ses == NO_COMPROBABLE);

    DiagnosticoProveedor {
        id: id.to_string(),
        disponible,
        binario: Some(bin_path.to_string_lossy().to_string()),
        version_ok,
        estado_sesion: estado_ses.to_string(),
    }
}

/// Realiza el diagnóstico completo de todos los proveedores soportados (Claude, Codex, Antigravity).
pub fn diagnosticar_proveedores(env: Option<&HashMap<String, String>>) -> DiagnosticoProveedores {
    // Cada proveedor lanza su CLI (versión y sesión): se comprueban en paralelo.
    std::thread::scope(|s| {
        let claude = s.spawn(|| diagnosticar_proveedor("claude", None, env));
        let codex = s.spawn(|| diagnosticar_proveedor("codex", None, env));
        let antigravity = diagnosticar_proveedor("antigravity", None, env);
        let falla = |id: &str| DiagnosticoProveedor {
            id: id.to_string(),
            disponible: false,
            binario: None,
            version_ok: false,
            estado_sesion: ERROR_DE_EJECUCION.to_string(),
        };
        DiagnosticoProveedores {
            claude: claude.join().unwrap_or_else(|_| falla("claude")),
            codex: codex.join().unwrap_or_else(|_| falla("codex")),
            antigravity,
        }
    })
}


#[cfg(test)]
mod tests {
    #[test]
    fn path_para_cli_agrega_la_carpeta_del_binario_y_las_habituales_al_path_minimo() {
        let path = super::path_para_cli(Some(std::path::Path::new("/opt/agentes/bin/codex")), Some(std::ffi::OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin")));
        let dirs: Vec<_> = std::env::split_paths(&path).collect();
        assert_eq!(dirs[0], std::path::PathBuf::from("/opt/agentes/bin"));
        assert!(dirs.contains(&std::path::PathBuf::from("/usr/sbin")));
        #[cfg(unix)]
        assert!(dirs.contains(&std::path::PathBuf::from("/usr/local/bin")));
        assert_eq!(dirs.iter().filter(|d| d.as_path() == std::path::Path::new("/usr/bin")).count(), 1);
    }

    use super::*;

    #[test]
    fn candidatos_incluyen_rutas_de_instalacion_fuera_del_path() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-cand-{}", Uuid::new_v4()));
        let hash = dir.join("OpenAI").join("Codex").join("bin").join("abc123");
        fs::create_dir_all(&hash).unwrap();
        let home = dir.join("home");
        let c_codex = candidatos_instalacion("codex", Some(&home), Some(&dir));
        assert!(c_codex.contains(&hash.join("codex.exe")));
        assert!(c_codex.contains(&home.join(".local").join("bin").join("codex")));
        let c_agy = candidatos_instalacion("agy", Some(&home), Some(&dir));
        assert!(c_agy.contains(&home.join(".gemini").join("bin").join("agy.exe")));
        let c_claude = candidatos_instalacion("claude", Some(&home), Some(&dir));
        assert!(c_claude.contains(&home.join(".local").join("bin").join("claude.exe")));
        let _ = fs::remove_dir_all(&dir);
    }
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use uuid::Uuid;

    fn crear_script_falso(contenido: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fiber-rs-prov-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let script = dir.join("fake_agent.sh");
        fs::write(&script, format!("#!/bin/sh\n{contenido}\n")).unwrap();
        #[cfg(unix)]
        {
            let mut perms = fs::metadata(&script).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&script, perms).unwrap();
        }
        script
    }

    #[cfg(unix)]
    #[test]
    fn sesion_claude_con_identidad_heredada() {
        // El subproceso evita cambiar el entorno global de pruebas concurrentes.
        if std::env::var("USER").as_deref() != Ok("quimera-p31") {
            let salida = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "objetivo_proveedores::tests::sesion_claude_con_identidad_heredada", "--nocapture"])
                .env("USER", "quimera-p31").env("LOGNAME", "quimera-p31")
                .env("ANTHROPIC_API_KEY", "no-heredar").env("CLAUDE_CONFIG_DIR", "/ajena")
                .output().unwrap();
            assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stdout));
            return;
        }
        let script = crear_script_falso(r#"
if [ "$USER" = quimera-p31 ] && [ "$LOGNAME" = quimera-p31 ] &&
   [ "${ANTHROPIC_API_KEY+x}" != x ] && [ "${CLAUDE_CONFIG_DIR+x}" != x ]; then
    echo '{"loggedIn":true}'
else
    echo '{"loggedIn":false}'
fi
"#);
        let estado = sesion("claude", Some(&script));
        let sin_usuario = sesion_con_entorno("claude", Some(&script), Some(&HashMap::from([("USER".into(), String::new())])));
        fs::remove_dir_all(script.parent().unwrap()).unwrap();
        assert_eq!(estado, SESION_ACTIVA);
        assert_eq!(sin_usuario, SIN_SESION);
    }

    // Usa un script `sh` falso: solo se ejecuta en sistemas Unix.
    #[cfg(unix)]
    #[test]
    fn sesion_claude_activa_y_sin_sesion_sin_exponer_datos_de_cuenta() {
        // Claude con sesión activa devolviendo datos sensibles de cuenta
        let script_activo = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "claude 1.2.3"
    exit 0
elif [ "$1" = "auth" ] && [ "$2" = "status" ]; then
    echo '{"loggedIn": true, "email": "privado@empresa.com", "organizationId": "org-999"}'
    exit 0
fi
exit 1
"#);

        let diag = diagnosticar_proveedor("claude", Some(&script_activo), None);
        assert!(diag.disponible);
        assert!(diag.version_ok);
        assert_eq!(diag.estado_sesion, SESION_ACTIVA);

        // Validamos que ningún dato de cuenta esté en el struct serializado
        let json_str = serde_json::to_string(&diag).unwrap();
        assert!(!json_str.contains("privado@empresa.com"));
        assert!(!json_str.contains("org-999"));

        // Claude sin sesión
        let script_inactivo = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "claude 1.2.3"
    exit 0
elif [ "$1" = "auth" ] && [ "$2" = "status" ]; then
    echo '{"loggedIn": false}'
    exit 0
fi
exit 1
"#);

        let diag_inactivo = diagnosticar_proveedor("claude", Some(&script_inactivo), None);
        assert!(diag_inactivo.disponible);
        assert!(diag_inactivo.version_ok);
        assert_eq!(diag_inactivo.estado_sesion, SIN_SESION);

        let _ = fs::remove_dir_all(script_activo.parent().unwrap());
        let _ = fs::remove_dir_all(script_inactivo.parent().unwrap());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn sesion_claude_detecta_token_local_para_la_cuenta() {
        use std::os::unix::fs::PermissionsExt;
        let script = crear_script_falso("echo '{\"loggedIn\":false}'");
        let dir = script.parent().unwrap();
        let env = HashMap::from([("CLAUDE_CONFIG_DIR".into(), dir.to_string_lossy().into_owned())]);
        assert_eq!(sesion_con_entorno("claude", Some(&script), Some(&env)), SIN_SESION);
        let archivo = dir.join(crate::agents::claude_oauth::ARCHIVO);
        fs::write(&archivo, "token-sintetico").unwrap();
        fs::set_permissions(&archivo, fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(sesion_con_entorno("claude", Some(&script), Some(&env)), SESION_ACTIVA);
        fs::remove_dir_all(dir).unwrap();
    }

    // Usa un script `sh` falso: solo se ejecuta en sistemas Unix.
    #[cfg(unix)]
    #[test]
    fn sesion_codex_activa_y_sin_sesion_sin_exponer_datos_de_cuenta() {
        let script_activo = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "codex 0.4.0"
    exit 0
elif [ "$1" = "login" ] && [ "$2" = "status" ]; then
    echo "Logged in to organization ACME Corp (token: sk-secret-12345)"
    exit 0
fi
exit 1
"#);

        let home = script_activo.parent().unwrap().join("codex-home");
        let diag = diagnosticar_proveedor("codex", Some(&script_activo), Some(&HashMap::from([("CODEX_HOME".into(), home.to_string_lossy().into_owned())])));
        assert!(diag.disponible);
        assert!(diag.version_ok);
        assert_eq!(diag.estado_sesion, SESION_ACTIVA);

        let json_str = serde_json::to_string(&diag).unwrap();
        assert!(!json_str.contains("ACME Corp"));
        assert!(!json_str.contains("sk-secret-12345"));

        let script_inactivo = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "codex 0.4.0"
    exit 0
elif [ "$1" = "login" ] && [ "$2" = "status" ]; then
    echo "Not logged in"
    exit 0
fi
exit 1
"#);

        let diag_inactivo = diagnosticar_proveedor("codex", Some(&script_inactivo), None);
        assert!(diag_inactivo.disponible);
        assert!(diag_inactivo.version_ok);
        assert_eq!(diag_inactivo.estado_sesion, SIN_SESION);

        let _ = fs::remove_dir_all(script_activo.parent().unwrap());
        let _ = fs::remove_dir_all(script_inactivo.parent().unwrap());
    }

    // Usa un script `sh` falso: solo se ejecuta en sistemas Unix.
    #[cfg(unix)]
    #[test]
    fn agy_reporta_version_y_sesion_no_comprobable() {
        let script = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "agy 2.0.0"
    exit 0
fi
exit 1
"#);

        let diag = diagnosticar_proveedor("antigravity", Some(&script), None);
        assert!(diag.disponible);
        assert!(diag.version_ok);
        assert_eq!(diag.estado_sesion, NO_COMPROBABLE);

        let _ = fs::remove_dir_all(script.parent().unwrap());
    }

    // Usa un script `sh` falso: solo se ejecuta en sistemas Unix.
    #[cfg(unix)]
    #[test]
    fn inyeccion_por_variable_de_entorno() {
        let script = crear_script_falso(r#"
if [ "$1" = "--version" ]; then
    echo "codex 1.0"
    exit 0
fi
exit 1
"#);

        let mut env = HashMap::new();
        env.insert(ENV_CODEX_BIN.to_string(), script.to_string_lossy().to_string());

        let diag = diagnosticar_proveedor("codex", None, Some(&env));
        assert!(diag.disponible);
        assert_eq!(diag.binario, Some(script.to_string_lossy().to_string()));

        let _ = fs::remove_dir_all(script.parent().unwrap());
    }

    #[test]
    fn timeout_de_version_o_comando_invalido_devuelve_no_disponible() {
        let script_lento = crear_script_falso(r#"
sleep 5
echo "demasiado tarde"
exit 0
"#);

        // Usamos verificar_version con timeout pequeño de 100 ms
        assert!(!verificar_version(&script_lento, 100));

        let _ = fs::remove_dir_all(script_lento.parent().unwrap());
    }

    #[test]
    fn proveedor_no_instalado_devuelve_categoria_correcta() {
        let diag = diagnosticar_proveedor("proveedor_fantasma", None, None);
        assert!(!diag.disponible);
        assert_eq!(diag.estado_sesion, NO_INSTALADO);
    }
}
