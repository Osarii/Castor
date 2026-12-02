use std::sync::{Mutex, OnceLock};

const SERVICIO: &str = "castor";
const USUARIO: &str = "fde";

static CACHE: OnceLock<Mutex<Option<Option<String>>>> = OnceLock::new();

fn cache() -> &'static Mutex<Option<Option<String>>> {
    CACHE.get_or_init(|| Mutex::new(None))
}

fn entrada() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICIO, USUARIO).map_err(|e| e.to_string())
}

pub fn leer() -> Result<Option<String>, String> {
    if let Some(guard) = cache().lock().ok() {
        if let Some(valor) = guard.as_ref() {
            return Ok(valor.clone());
        }
    }
    let valor = match entrada()?.get_password() {
        Ok(token) => Some(token),
        Err(keyring::Error::NoEntry) => None,
        Err(e) => return Err(e.to_string()),
    };
    if let Ok(mut guard) = cache().lock() {
        *guard = Some(valor.clone());
    }
    Ok(valor)
}

pub async fn leer_async() -> Result<Option<String>, String> {
    if let Ok(guard) = cache().lock() {
        if let Some(valor) = guard.as_ref() {
            return Ok(valor.clone());
        }
    }
    tauri::async_runtime::spawn_blocking(leer)
        .await
        .map_err(|e| e.to_string())?
}

pub fn invalidar_cache() {
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
}

pub fn guardar(token: &str) -> Result<(), String> {
    if token.trim().is_empty() {
        return Err("El token no puede estar vacío".into());
    }
    entrada()?.set_password(token).map_err(|e| e.to_string())?;
    if let Ok(mut guard) = cache().lock() {
        *guard = Some(Some(token.to_string()));
    }
    Ok(())
}

pub fn borrar() -> Result<(), String> {
    match entrada()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => {
            if let Ok(mut guard) = cache().lock() {
                *guard = Some(None);
            }
            Ok(())
        }
        Err(e) => Err(e.to_string()),
    }
}
