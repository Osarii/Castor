use std::sync::{Mutex, Once};
use tauri::{AppHandle, Manager};

use crate::llavero::{con_almacen, habilitado};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(debug_assertions)]
mod memoria;
#[cfg(debug_assertions)]
pub(super) use memoria::LlaveroMemoria;

pub(crate) const LOG_TARGET: &str = "quimera::migracion_llavero";
const SERVICIO: &str = "quimera";
const ANTERIOR: &str = "castor";
const USUARIO: &str = "fde";

type Lectura = Result<Option<String>, String>;
static CACHE: Mutex<Option<Lectura>> = Mutex::new(None);
static LATIDO: Once = Once::new();

trait Almacen {
    fn leer(&self, servicio: &str) -> Lectura;
    fn guardar(&self, servicio: &str, token: &str) -> Result<(), String>;
    fn borrar(&self, servicio: &str) -> Result<(), String>;
}

#[cfg(debug_assertions)]
pub(super) fn preparar_prueba(ruta: &std::path::Path, almacen: &LlaveroMemoria) -> Result<(), String> {
    memoria::preparar_prueba(ruta, almacen)
}

struct Llavero;

fn entrada(servicio: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(servicio, USUARIO).map_err(|e| e.to_string())
}

impl Almacen for Llavero {
    fn leer(&self, servicio: &str) -> Lectura {
        match entrada(servicio)?.get_password() {
            Ok(token) => Ok(Some(token)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    fn guardar(&self, servicio: &str, token: &str) -> Result<(), String> {
        entrada(servicio)?
            .set_password(token)
            .map_err(|e| e.to_string())
    }

    #[cfg(target_os = "macos")]
    fn borrar(&self, servicio: &str) -> Result<(), String> {
        macos::borrar_sin_leer(servicio, USUARIO)
    }

    #[cfg(not(target_os = "macos"))]
    fn borrar(&self, servicio: &str) -> Result<(), String> {
        match entrada(servicio)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(err.to_string()),
        }
    }
}

fn migrar(almacen: &impl Almacen) -> Lectura {
    let Some(token) = almacen.leer(ANTERIOR)? else {
        return Ok(None);
    };
    almacen.guardar(SERVICIO, &token)?;
    if almacen.borrar(ANTERIOR).is_ok() {
        log::info!(target: LOG_TARGET, "Token migrado de castor a quimera");
    } else {
        log::warn!(target: LOG_TARGET, "Token migrado a quimera. No se pudo retirar la entrada anterior de castor");
    }
    Ok(Some(token))
}

fn leer_con(
    cache: &mut Option<Lectura>,
    almacen: &impl Almacen,
    preparar_cuenta: impl FnOnce(Option<String>) -> Lectura,
) -> Lectura {
    if let Some(lectura) = cache {
        return lectura.clone();
    }
    let token = match almacen.leer(SERVICIO)? {
        Some(token) => Some(token),
        None => match migrar(almacen) {
            Ok(token) => token,
            Err(err) => {
                // Una autorización rechazada no debe volver a abrir el aviso en esta sesión.
                log::warn!(target: LOG_TARGET, "No se completó la migración del token de castor");
                *cache = Some(Err(err.clone()));
                return Err(err);
            }
        },
    };
    let token = preparar_cuenta(token)?;
    *cache = Some(Ok(token.clone()));
    Ok(token)
}

pub(super) fn cacheado() -> Option<String> {
    CACHE.try_lock().ok()?.as_ref()?.as_ref().ok()?.clone()
}

fn preparar_cuenta(app: &AppHandle, token: Option<String>) -> Lectura {
    let Some(servidor) = app.try_state::<servidor_rs::Servidor>() else {
        return Ok(token);
    };
    if servidor.tiene_cuentas()? {
        return Ok(token);
    }
    let token = match token {
        Some(token) => token,
        None => {
            let token = format!(
                "{}{}",
                uuid::Uuid::new_v4().simple(),
                uuid::Uuid::new_v4().simple()
            );
            Llavero.guardar(SERVICIO, &token)?;
            token
        }
    };
    servidor.crear_cuenta(USUARIO, &token)?;
    Ok(Some(token))
}

pub(super) async fn leer_async(app: &AppHandle) -> Lectura {
    #[cfg(debug_assertions)]
    if crate::prueba_ui::activa() {
        return app.try_state::<LlaveroMemoria>()
            .ok_or_else(|| "La sesión de prueba todavía no está disponible".to_owned())?
            .leer(SERVICIO);
    }
    if !habilitado() {
        return Ok(None);
    }
    if let Ok(cache) = CACHE.try_lock() {
        if let Some(lectura) = cache.as_ref() {
            return lectura.clone();
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let token = {
            let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
            leer_con(&mut cache, &Llavero, |token| preparar_cuenta(&app, token))?
        };
        if token.is_some() {
            LATIDO.call_once(|| super::comandos::iniciar_latido(app));
        }
        Ok(token)
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(super) fn invalidar_cache(token: &str) {
    if let Ok(mut cache) = CACHE.lock() {
        if matches!(cache.as_ref(), Some(Ok(Some(actual))) if actual == token) {
            *cache = None;
        }
    }
}

pub(super) fn guardar(app: AppHandle, token: String) -> Result<(), String> {
    if token.trim().is_empty() {
        return Err("El token no puede estar vacío".into());
    }
    con_almacen(
        habilitado(),
        Err("El llavero está desactivado en esta copia de Quimera".into()),
        || {
            let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
            Llavero.guardar(SERVICIO, &token)?;
            *cache = None;
            *cache = Some(Ok(preparar_cuenta(&app, Some(token))?));
            drop(cache);
            LATIDO.call_once(|| super::comandos::iniciar_latido(app));
            Ok(())
        },
    )
}

pub(super) fn borrar() -> Result<(), String> {
    con_almacen(habilitado(), Ok(()), || {
        let mut cache = CACHE.lock().map_err(|e| e.to_string())?;
        // Si queda una entrada anterior, borrarla primero evita que una nueva sesión la migre.
        Llavero.borrar(ANTERIOR)?;
        Llavero.borrar(SERVICIO)?;
        *cache = Some(Ok(None));
        Ok(())
    })
}

#[cfg(test)]
mod pruebas;
