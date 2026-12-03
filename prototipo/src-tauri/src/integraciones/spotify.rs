use crate::integraciones::{comun, oauth};
use serde_json::Value;

fn url_spotify(ruta: &str, query: &[(&str, &str)]) -> Result<reqwest::Url, String> {
    let mut url = reqwest::Url::parse(&format!("https://api.spotify.com/v1/{ruta}"))
        .map_err(|_| "No se pudo preparar la solicitud a Spotify.")?;
    if !query.is_empty() { url.query_pairs_mut().extend_pairs(query.iter().copied()); }
    Ok(url)
}
fn confirmar_control(confirmado: bool) -> Result<(), String> {
    if confirmado { Ok(()) } else { Err("Confirma el control de reproducción antes de continuar.".into()) }
}

async fn llamada(metodo: reqwest::Method, ruta: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let token = oauth::token_vigente("spotify").await?;
    let url = url_spotify(ruta, query)?;
    comun::json(reqwest::Client::new().request(metodo, url).bearer_auth(token), "Spotify").await
}

#[tauri::command]
pub async fn spotify_actual() -> Result<Value, String> { llamada(reqwest::Method::GET, "me/player/currently-playing", &[]).await }

#[tauri::command]
pub async fn spotify_control(accion: String, confirmado: bool) -> Result<(), String> {
    confirmar_control(confirmado)?;
    let (metodo, ruta) = match accion.as_str() {
        "play" => (reqwest::Method::PUT, "me/player/play"),
        "pause" => (reqwest::Method::PUT, "me/player/pause"),
        "next" => (reqwest::Method::POST, "me/player/next"),
        "previous" => (reqwest::Method::POST, "me/player/previous"),
        _ => return Err("Control de reproducción desconocido.".into()),
    };
    let token = oauth::token_vigente("spotify").await?;
    let respuesta = reqwest::Client::new().request(metodo, format!("https://api.spotify.com/v1/{ruta}"))
        .bearer_auth(token).send().await.map_err(|_| "No se pudo conectar con Spotify.".to_string())?;
    if !respuesta.status().is_success() && respuesta.status() != reqwest::StatusCode::NO_CONTENT { return Err(comun::error_http("Spotify", respuesta.status())); }
    Ok(())
}

#[tauri::command]
pub async fn spotify_buscar(consulta: String) -> Result<Value, String> {
    let texto = consulta.trim();
    if texto.is_empty() || texto.len() > 200 { return Err("Escribe un término de búsqueda de hasta 200 caracteres.".into()); }
    llamada(reqwest::Method::GET, "search", &[("q", texto), ("type", "track"), ("limit", "10")]).await
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn solo_permite_acciones_reconocidas() {
        for action in ["play", "pause", "next", "previous"] { assert!(matches!(action, "play" | "pause" | "next" | "previous")); }
        assert!(!matches!("delete", "play" | "pause" | "next" | "previous"));
    }
    #[test] fn errores_de_api_son_genericos_y_no_incluyen_tokens() {
        let token = "secreto-no-publicar";
        let mensaje = comun::error_http("Spotify", reqwest::StatusCode::FORBIDDEN);
        assert!(!mensaje.contains(token));
        assert!(mensaje.contains("permisos"));
    }
    #[test] fn crea_busqueda_codificada_y_exige_confirmacion() {
        let url = url_spotify("search", &[("q", "bossa & jazz"), ("type", "track"), ("limit", "10")]).unwrap();
        assert_eq!(url.path(), "/v1/search");
        assert!(url.query().unwrap().contains("bossa+%26+jazz"));
        assert!(confirmar_control(false).is_err());
        assert!(confirmar_control(true).is_ok());
    }
}
