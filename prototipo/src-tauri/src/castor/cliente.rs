use serde::Serialize;
use serde_json::Value;
use std::time::Duration;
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

pub fn url(base: &str, ruta: &str) -> String {
    format!("{}{}", base.trim_end_matches('/'), ruta)
}

fn estado(codigo: reqwest::StatusCode, mensaje: String) -> ErrorServicio {
    error(if codigo == reqwest::StatusCode::UNAUTHORIZED { "no_autorizado" } else { "servidor" }, mensaje)
}

pub async fn pedir(app: &AppHandle, metodo: reqwest::Method, ruta: &str, cuerpo: Option<Value>, autenticado: bool) -> Result<Value, ErrorServicio> {
    let base = config::url(app).map_err(|e| error("servidor", e))?;
    let cliente = reqwest::Client::builder().timeout(Duration::from_secs(10)).build()
        .map_err(|e| error("servidor", e.to_string()))?;
    let mut solicitud = cliente.request(metodo, url(&base, ruta));
    if autenticado {
        let token = token::leer().map_err(|e| error("servidor", e))?
            .ok_or_else(|| error("sin_token", "Guarda el token de Castor"))?;
        solicitud = solicitud.bearer_auth(token);
    }
    if let Some(cuerpo) = cuerpo { solicitud = solicitud.json(&cuerpo); }
    let respuesta = solicitud.send().await.map_err(|e| error(if e.is_connect() || e.is_timeout() { "sin_conexion" } else { "servidor" }, e.to_string()))?;
    let codigo = respuesta.status();
    let texto = respuesta.text().await.map_err(|e| error("servidor", e.to_string()))?;
    if !codigo.is_success() {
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
    fn arma_urls() {
        assert_eq!(url("http://127.0.0.1:8080/", "/sesiones"), "http://127.0.0.1:8080/sesiones");
    }

    #[test]
    fn traduce_estados() {
        assert_eq!(estado(reqwest::StatusCode::UNAUTHORIZED, "Token inválido".into()).tipo, "no_autorizado");
        assert_eq!(estado(reqwest::StatusCode::CONFLICT, "Conflicto".into()).tipo, "servidor");
    }
}
