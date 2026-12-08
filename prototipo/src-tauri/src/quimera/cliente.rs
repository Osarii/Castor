use serde::Serialize;
use serde_json::Value;
use tauri::AppHandle;

use super::{config, token};

#[derive(Debug, Serialize)]
pub struct ErrorServicio {
    pub tipo: &'static str,
    pub mensaje: String,
}

fn error(tipo: &'static str, mensaje: impl Into<String>) -> ErrorServicio {
    ErrorServicio { tipo, mensaje: mensaje.into() }
}

fn estado(codigo: reqwest::StatusCode, mensaje: String) -> ErrorServicio {
    error(if codigo == reqwest::StatusCode::UNAUTHORIZED { "no_autorizado" } else { "servidor" }, mensaje)
}

pub async fn pedir(app: &AppHandle, metodo: reqwest::Method, ruta: &str, cuerpo: Option<Value>, autenticado: bool) -> Result<Value, ErrorServicio> {
    let credencial = if autenticado {
        Some(token::leer_async(app).await.map_err(|e| error("servidor", e))?
            .ok_or_else(|| error("sin_token", "Guarda el token de Quimera"))?)
    } else { None };
    pedir_con_token(app, metodo, ruta, cuerpo, credencial.as_deref()).await
}

pub(super) async fn pedir_con_token(app: &AppHandle, metodo: reqwest::Method, ruta: &str, cuerpo: Option<Value>, credencial: Option<&str>) -> Result<Value, ErrorServicio> {
    let destino = config::destino(app).map_err(|e| error("servidor", e))?;
    let cliente = destino.cliente()
        .map_err(|e| error("servidor", e.to_string()))?;
    let mut solicitud = cliente.request(metodo, destino.endpoint(ruta));
    if let Some(token) = credencial {
        solicitud = solicitud.bearer_auth(token);
    }
    if let Some(cuerpo) = cuerpo { solicitud = solicitud.json(&cuerpo); }
    let respuesta = solicitud.send().await.map_err(|e| error(if e.is_connect() || e.is_timeout() { "sin_conexion" } else { "servidor" }, e.to_string()))?;
    let codigo = respuesta.status();
    let texto = respuesta.text().await.map_err(|e| error("servidor", e.to_string()))?;
    if !codigo.is_success() {
        if codigo == reqwest::StatusCode::UNAUTHORIZED {
            if let Some(credencial) = credencial {
                token::invalidar_cache(credencial);
            }
        }
        let mensaje = serde_json::from_str::<Value>(&texto).ok()
            .and_then(|v| v.get("error")?.as_str().map(str::to_owned))
            .unwrap_or_else(|| format!("El servidor respondió {codigo}"));
        return Err(estado(codigo, mensaje));
    }
    serde_json::from_str(&texto).map_err(|e| error("servidor", e.to_string()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn traduce_estados() {
        assert_eq!(estado(reqwest::StatusCode::UNAUTHORIZED, "Token inválido".into()).tipo, "no_autorizado");
        assert_eq!(estado(reqwest::StatusCode::CONFLICT, "Conflicto".into()).tipo, "servidor");
    }
}
