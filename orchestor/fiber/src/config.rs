use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Directorio de datos compartido por todos los procesos de Weir.
pub fn default_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("WEIR_DATA_DIR") {
        let trimmed = dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("Weir");
    }
    if let Ok(home) = std::env::var("HOME") {
        let mac_dir = PathBuf::from(&home).join("Library/Application Support/Weir");
        if mac_dir.exists() || cfg!(target_os = "macos") {
            return mac_dir;
        }
    }
    PathBuf::from(".data")
}

/// Configuración de usuario persistida en disco (JSON).
/// Ubicación típica: `~/.config/weir/config.json` o `<data_dir>/config.json`.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Eq)]
pub struct WeirConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub castor_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub castor_url: Option<String>,
    /// URL de Ollama remoto o local (ej. `http://100.x.y.z:11434`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ollama_url: Option<String>,

    /// Campos adicionales para compatibilidad futura sin perder claves desconocidas.
    #[serde(flatten)]
    pub otros: HashMap<String, serde_json::Value>,
}

impl std::fmt::Debug for WeirConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WeirConfig")
            .field(
                "castor_token",
                &self.castor_token.as_ref().map(|_| "********"),
            )
            .field("castor_url", &self.castor_url)
            .field("ollama_url", &self.ollama_url)
            .finish()
    }
}

pub const DEFAULT_CASTOR_URL: &str = "http://127.0.0.1:8080";

pub fn resolver_castor_token(data_dir: Option<&Path>) -> (Option<String>, &'static str) {
    resolver_castor_token_con_env(data_dir, &|k| std::env::var(k).ok())
}

pub fn resolver_castor_token_con_env<F>(
    data_dir: Option<&Path>,
    get_env: &F,
) -> (Option<String>, &'static str)
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(token) = get_env("CASTOR_TOKEN").filter(|s| !s.is_empty()) {
        return (Some(token), "entorno");
    }
    if let Some(token) = leer_configuracion_con_env(data_dir, get_env)
        .castor_token
        .filter(|s| !s.is_empty())
    {
        return (Some(token), "archivo");
    }
    (None, "por_defecto")
}

#[cfg(test)]
mod token_tests {
    use super::*;

    #[test]
    fn precedencia_y_debug_sin_secreto() {
        let temp = tempfile::tempdir().unwrap();
        let env = |key: &str| {
            (key == "WEIR_CONFIG_PATH").then(|| {
                temp.path()
                    .join("config.json")
                    .to_string_lossy()
                    .to_string()
            })
        };
        let cfg = WeirConfig {
            castor_token: Some("secreto-archivo".into()),
            ..Default::default()
        };
        guardar_configuracion_con_env(Some(temp.path()), &cfg, &env).unwrap();
        assert_eq!(
            resolver_castor_token_con_env(Some(temp.path()), &env),
            (Some("secreto-archivo".into()), "archivo")
        );
        let entorno = |key: &str| {
            if key == "CASTOR_TOKEN" {
                Some("secreto-entorno".into())
            } else {
                env(key)
            }
        };
        assert_eq!(
            resolver_castor_token_con_env(Some(temp.path()), &entorno),
            (Some("secreto-entorno".into()), "entorno")
        );
        assert!(!format!("{cfg:?}").contains("secreto-archivo"));
    }
}

pub fn resolver_castor_url(data_dir: Option<&Path>) -> (String, &'static str) {
    resolver_castor_url_con_env(data_dir, &|k| std::env::var(k).ok())
}

pub fn resolver_castor_url_con_env<F>(
    data_dir: Option<&Path>,
    get_env: &F,
) -> (String, &'static str)
where
    F: Fn(&str) -> Option<String>,
{
    for key in ["CASTOR_URL", "ORCHESTOR_FIBER_CASTOR_URL"] {
        if let Some(url) = get_env(key).and_then(|u| validar_url_ollama(&u).ok()) {
            return (url, "entorno");
        }
    }
    if let Some(url) = leer_configuracion_con_env(data_dir, get_env)
        .castor_url
        .and_then(|u| validar_url_ollama(&u).ok())
    {
        return (url, "archivo");
    }
    (DEFAULT_CASTOR_URL.to_string(), "por_defecto")
}

/// Valida rigurosamente la URL de Ollama.
///
/// Reglas:
/// - Solo se aceptan esquemas `http` y `https`.
/// - Prohíbe credenciales (usuario/contraseña) dentro de la URL para evitar secretos en claro.
/// - Requiere un host o dirección de socket válida.
/// - Normaliza la URL removiendo diagonales finales redundantes.
pub fn validar_url_ollama(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("La URL no puede estar vacía.".to_string());
    }

    let parsed = reqwest::Url::parse(trimmed).map_err(|e| format!("URL inválida: {e}"))?;

    let scheme = parsed.scheme();
    if scheme != "http" && scheme != "https" {
        return Err(format!(
            "Esquema no permitido '{scheme}://'. Solo se admiten http:// o https://."
        ));
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("La URL no debe incluir credenciales de usuario ni contraseñas.".to_string());
    }

    if parsed.host().is_none() {
        return Err(
            "La URL debe incluir un nombre de equipo o dirección de host válida.".to_string(),
        );
    }

    let mut normalizada = format!("{}://{}", parsed.scheme(), parsed.authority());
    let path = parsed.path().trim_end_matches('/');
    if !path.is_empty() {
        normalizada.push_str(path);
    }

    Ok(normalizada)
}

/// Determina la ruta del archivo de configuración del usuario usando el entorno del proceso.
pub fn resolver_ruta_config(data_dir: Option<&Path>) -> PathBuf {
    resolver_ruta_config_con_env(data_dir, &|k| std::env::var(k).ok())
}

/// Determina la ruta del archivo de configuración del usuario con función inyectable de entorno.
///
/// Precedencia de ubicación:
/// 1. `WEIR_CONFIG_PATH` si la variable está definida.
/// 2. `<data_dir>/config.json` cuando el llamador proporciona el directorio.
/// 3. `<default_data_dir>/config.json` en los demás casos.
pub fn resolver_ruta_config_con_env<F>(data_dir: Option<&Path>, get_env: &F) -> PathBuf
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(custom) = get_env("WEIR_CONFIG_PATH") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    if let Some(dir) = data_dir {
        return dir.join("config.json");
    }

    default_data_dir().join("config.json")
}

/// Lee la configuración del usuario desde disco.
pub fn leer_configuracion(data_dir: Option<&Path>) -> WeirConfig {
    leer_configuracion_con_env(data_dir, &|k| std::env::var(k).ok())
}

/// Lee la configuración del usuario desde disco con función inyectable de entorno.
pub fn leer_configuracion_con_env<F>(data_dir: Option<&Path>, get_env: &F) -> WeirConfig
where
    F: Fn(&str) -> Option<String>,
{
    let ruta = resolver_ruta_config_con_env(data_dir, get_env);
    if !ruta.is_file() {
        return WeirConfig::default();
    }

    let contenido = match fs::read_to_string(&ruta) {
        Ok(c) => c,
        Err(_) => return WeirConfig::default(),
    };

    serde_json::from_str(&contenido).unwrap_or_default()
}

/// Guarda la configuración de usuario en disco en formato JSON.
/// Crea los directorios intermedios necesarios y asigna permisos restrictivos (0o600 en Unix).
pub fn guardar_configuracion(
    data_dir: Option<&Path>,
    config: &WeirConfig,
) -> Result<PathBuf, String> {
    guardar_configuracion_con_env(data_dir, config, &|k| std::env::var(k).ok())
}

/// Guarda la configuración con función inyectable de entorno para la resolución de ruta.
pub fn guardar_configuracion_con_env<F>(
    data_dir: Option<&Path>,
    config: &WeirConfig,
    get_env: &F,
) -> Result<PathBuf, String>
where
    F: Fn(&str) -> Option<String>,
{
    let ruta = resolver_ruta_config_con_env(data_dir, get_env);
    if let Some(padre) = ruta.parent() {
        fs::create_dir_all(padre)
            .map_err(|e| format!("No se pudo crear el directorio {}: {e}", padre.display()))?;
    }

    let json_str = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Error serializando configuración JSON: {e}"))?;

    escribir_atomico(&ruta, json_str.as_bytes())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&ruta, fs::Permissions::from_mode(0o600));
    }

    Ok(ruta)
}

fn escribir_atomico(ruta: &Path, contenido: &[u8]) -> Result<(), String> {
    let padre = ruta
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(padre)
        .map_err(|e| format!("No se pudo crear el directorio {}: {e}", padre.display()))?;

    let mut temporal = tempfile::NamedTempFile::new_in(padre).map_err(|e| {
        format!(
            "No se pudo crear un archivo temporal en {}: {e}",
            padre.display()
        )
    })?;
    temporal
        .write_all(contenido)
        .and_then(|_| temporal.as_file_mut().sync_all())
        .map_err(|e| {
            format!(
                "No se pudo escribir el archivo temporal para {}: {e}",
                ruta.display()
            )
        })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(temporal.path(), fs::Permissions::from_mode(0o600)).map_err(|e| {
            format!(
                "No se pudieron proteger los permisos temporales de {}: {e}",
                ruta.display()
            )
        })?;
    }

    reemplazar_archivo(temporal.path(), ruta)?;
    let _ = temporal.keep();
    Ok(())
}

#[cfg(not(windows))]
fn reemplazar_archivo(temporal: &Path, destino: &Path) -> Result<(), String> {
    fs::rename(temporal, destino).map_err(|e| {
        format!(
            "No se pudo reemplazar atómicamente {}: {e}",
            destino.display()
        )
    })
}

#[cfg(windows)]
fn reemplazar_archivo(temporal: &Path, destino: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    };

    let temporal_wide: Vec<u16> = temporal
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let destino_wide: Vec<u16> = destino
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let resultado = unsafe {
        MoveFileExW(
            temporal_wide.as_ptr(),
            destino_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if resultado == 0 {
        return Err(format!(
            "No se pudo reemplazar atómicamente {}: {}",
            destino.display(),
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Resuelve la URL de Ollama aplicando la precedencia estricta:
/// 1. Variable de entorno (`OLLAMA_URL` o `CASTOR_OLLAMA`)
/// 2. Archivo de configuración (`config.json`)
/// 3. Valor por defecto (`None`)
///
/// Devuelve la URL (si está definida y válida) y el origen correspondiente
/// ("entorno", "archivo", "por_defecto").
pub fn resolver_ollama_url(data_dir: Option<&Path>) -> (Option<String>, &'static str) {
    resolver_ollama_url_con_env(data_dir, &|k| std::env::var(k).ok())
}

/// Resuelve la URL de Ollama con función inyectable de entorno.
pub fn resolver_ollama_url_con_env<F>(
    data_dir: Option<&Path>,
    get_env: &F,
) -> (Option<String>, &'static str)
where
    F: Fn(&str) -> Option<String>,
{
    if let Some(env_val) = get_env("OLLAMA_URL") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            if let Ok(validada) = validar_url_ollama(trimmed) {
                return (Some(validada), "entorno");
            }
        }
    }

    if let Some(env_val) = get_env("CASTOR_OLLAMA") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            if let Ok(validada) = validar_url_ollama(trimmed) {
                return (Some(validada), "entorno");
            }
        }
    }

    let config = leer_configuracion_con_env(data_dir, get_env);
    if let Some(ref url) = config.ollama_url {
        let trimmed = url.trim();
        if !trimmed.is_empty() {
            if let Ok(validada) = validar_url_ollama(trimmed) {
                return (Some(validada), "archivo");
            }
        }
    }

    (None, "por_defecto")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn guarda_y_relee_ambas_urls_en_directorio_inexistente() {
        let temp = tempdir().unwrap();
        let data_dir = temp.path().join("nuevo").join("weir");
        let env = |_key: &str| None;
        let esperada = WeirConfig {
            castor_url: Some("http://127.0.0.1:8080".into()),
            ollama_url: Some("http://100.69.82.115:11434".into()),
            ..Default::default()
        };

        let ruta = guardar_configuracion_con_env(Some(&data_dir), &esperada, &env).unwrap();

        assert_eq!(ruta, data_dir.join("config.json"));
        assert_eq!(leer_configuracion_con_env(Some(&data_dir), &env), esperada);
    }

    #[test]
    fn reemplaza_atomicamente_un_config_existente() {
        let temp = tempdir().unwrap();
        let env = |_key: &str| None;
        let anterior = WeirConfig {
            ollama_url: Some("http://127.0.0.1:11434".into()),
            ..Default::default()
        };
        guardar_configuracion_con_env(Some(temp.path()), &anterior, &env).unwrap();
        let nueva = WeirConfig {
            castor_url: Some("http://127.0.0.1:8080".into()),
            ollama_url: Some("http://100.69.82.115:11434".into()),
            ..Default::default()
        };

        guardar_configuracion_con_env(Some(temp.path()), &nueva, &env).unwrap();

        assert_eq!(leer_configuracion_con_env(Some(temp.path()), &env), nueva);
        let temporales = fs::read_dir(temp.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name() != "config.json")
            .count();
        assert_eq!(temporales, 0);
    }

    #[test]
    fn castor_precedencia_y_url_invalida() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("config.json");
        let env = |key: &str| (key == "WEIR_CONFIG_PATH").then(|| path.display().to_string());
        assert_eq!(
            resolver_castor_url_con_env(Some(temp.path()), &env),
            (DEFAULT_CASTOR_URL.into(), "por_defecto")
        );
        guardar_configuracion_con_env(
            Some(temp.path()),
            &WeirConfig {
                castor_url: Some("http://100.64.0.2:8080/".into()),
                ..Default::default()
            },
            &env,
        )
        .unwrap();
        assert_eq!(
            resolver_castor_url_con_env(Some(temp.path()), &env),
            ("http://100.64.0.2:8080".into(), "archivo")
        );
        let with_env = |key: &str| {
            if key == "CASTOR_URL" {
                Some("http://100.64.0.3:8080".into())
            } else {
                env(key)
            }
        };
        assert_eq!(
            resolver_castor_url_con_env(Some(temp.path()), &with_env),
            ("http://100.64.0.3:8080".into(), "entorno")
        );
        let invalid = |key: &str| {
            if key == "CASTOR_URL" {
                Some("file:///etc/passwd".into())
            } else {
                env(key)
            }
        };
        assert_eq!(
            resolver_castor_url_con_env(Some(temp.path()), &invalid).1,
            "archivo"
        );
        assert!(validar_url_ollama("http://user:pass@100.64.0.2:8080").is_err());
    }

    #[test]
    fn test_validar_url_ollama_casos_exitosos() {
        assert_eq!(
            validar_url_ollama("http://100.64.0.10:11434").unwrap(),
            "http://100.64.0.10:11434"
        );
        assert_eq!(
            validar_url_ollama("http://100.64.0.10:11434/").unwrap(),
            "http://100.64.0.10:11434"
        );
        assert_eq!(
            validar_url_ollama("https://ollama.tailscale.net:11434///").unwrap(),
            "https://ollama.tailscale.net:11434"
        );
        assert_eq!(
            validar_url_ollama("http://localhost:11434/api").unwrap(),
            "http://localhost:11434/api"
        );
        assert_eq!(
            validar_url_ollama("http://[::1]:11434").unwrap(),
            "http://[::1]:11434"
        );
    }

    #[test]
    fn test_validar_url_ollama_rechaza_credenciales() {
        let err1 = validar_url_ollama("http://user:pass@100.64.0.10:11434").unwrap_err();
        assert!(err1.contains("credenciales"));

        let err2 = validar_url_ollama("http://admin@100.64.0.10:11434").unwrap_err();
        assert!(err2.contains("credenciales"));
    }

    #[test]
    fn test_validar_url_ollama_rechaza_esquemas_invalidos_y_malformadas() {
        let err1 = validar_url_ollama("ftp://100.64.0.10:11434").unwrap_err();
        assert!(err1.contains("Solo se admiten http://"));

        let err2 = validar_url_ollama("file:///etc/passwd").unwrap_err();
        assert!(err2.contains("Solo se admiten http://"));

        let err3 = validar_url_ollama("").unwrap_err();
        assert!(err3.contains("no puede estar vacía"));

        let err4 = validar_url_ollama("   ").unwrap_err();
        assert!(err4.contains("no puede estar vacía"));

        let err5 = validar_url_ollama("texto-plano-sin-esquema").unwrap_err();
        assert!(err5.contains("URL inválida"));

        let err6 = validar_url_ollama("http://").unwrap_err();
        assert!(err6.contains("URL inválida") || err6.contains("host"));
    }

    #[test]
    fn test_precedencia_entorno_sobre_archivo_y_defecto() {
        let temp = tempdir().unwrap();
        let config_file = temp.path().join("config.json");
        let config_str = config_file.to_str().unwrap().to_string();

        let mock_env_vacio = |k: &str| match k {
            "WEIR_CONFIG_PATH" => Some(config_str.clone()),
            _ => None,
        };

        // Caso 1: Sin variable de entorno y sin archivo -> por_defecto
        let (url, origen) = resolver_ollama_url_con_env(Some(temp.path()), &mock_env_vacio);
        assert_eq!(url, None);
        assert_eq!(origen, "por_defecto");

        // Caso 2: Con archivo guardado, pero sin variable de entorno -> archivo
        let cfg = WeirConfig {
            ollama_url: Some("http://100.64.0.20:11434".into()),
            ..Default::default()
        };
        guardar_configuracion_con_env(Some(temp.path()), &cfg, &mock_env_vacio).unwrap();

        let (url, origen) = resolver_ollama_url_con_env(Some(temp.path()), &mock_env_vacio);
        assert_eq!(url.as_deref(), Some("http://100.64.0.20:11434"));
        assert_eq!(origen, "archivo");

        // Caso 3: Con variable de entorno definida -> entorno (prevalece sobre archivo)
        let mock_env_con_var = |k: &str| match k {
            "OLLAMA_URL" => Some("http://100.64.0.30:11434".to_string()),
            "WEIR_CONFIG_PATH" => Some(config_str.clone()),
            _ => None,
        };

        let (url, origen) = resolver_ollama_url_con_env(Some(temp.path()), &mock_env_con_var);
        assert_eq!(url.as_deref(), Some("http://100.64.0.30:11434"));
        assert_eq!(origen, "entorno");

        // Caso 4: Variable de entorno inválida cae al archivo de configuración válido
        let mock_env_invalido = |k: &str| match k {
            "OLLAMA_URL" => Some("ftp://invalido".to_string()),
            "WEIR_CONFIG_PATH" => Some(config_str.clone()),
            _ => None,
        };
        let (url, origen) = resolver_ollama_url_con_env(Some(temp.path()), &mock_env_invalido);
        assert_eq!(url.as_deref(), Some("http://100.64.0.20:11434"));
        assert_eq!(origen, "archivo");
    }

    #[test]
    fn test_persistencia_configuracion_preserva_campos_desconocidos() {
        let temp = tempdir().unwrap();
        let config_path = temp.path().join("config.json");
        let config_str = config_path.to_str().unwrap().to_string();

        let mock_env = |k: &str| match k {
            "WEIR_CONFIG_PATH" => Some(config_str.clone()),
            _ => None,
        };

        let initial_json = r#"{
            "ollama_url": "http://100.64.0.1:11434",
            "modo_oscuro": true,
            "version_schema": 2
        }"#;
        fs::write(&config_path, initial_json).unwrap();

        let mut cfg = leer_configuracion_con_env(Some(temp.path()), &mock_env);
        assert_eq!(cfg.ollama_url.as_deref(), Some("http://100.64.0.1:11434"));
        assert_eq!(
            cfg.otros.get("modo_oscuro"),
            Some(&serde_json::Value::Bool(true))
        );

        // Actualizar solo ollama_url
        cfg.ollama_url = Some("http://100.64.0.2:11434".into());
        guardar_configuracion_con_env(Some(temp.path()), &cfg, &mock_env).unwrap();

        let leida = leer_configuracion_con_env(Some(temp.path()), &mock_env);
        assert_eq!(leida.ollama_url.as_deref(), Some("http://100.64.0.2:11434"));
        assert_eq!(
            leida.otros.get("modo_oscuro"),
            Some(&serde_json::Value::Bool(true))
        );
        assert_eq!(
            leida.otros.get("version_schema"),
            Some(&serde_json::Value::Number(2.into()))
        );
    }
}
