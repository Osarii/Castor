use crate::integraciones::comun::{self, Credencial};
use serde_json::Value;

fn confirmar_cambio(confirmado: bool) -> Result<(), String> {
    if confirmado { Ok(()) } else { Err("Confirma el cambio antes de continuar.".into()) }
}

async fn pedir(metodo: reqwest::Method, ruta: &str, extras: &[(&str, &str)], cuerpo: Option<Value>) -> Result<Value, String> {
    let cred = comun::leer("trello")?.ok_or("Conecta Trello primero.")?;
    let url = comun::url_trello(ruta, &cred, extras)?;
    let mut req = reqwest::Client::new().request(metodo, url);
    if let Some(body) = cuerpo { req = req.json(&body); }
    comun::json(req, "Trello").await
}

#[tauri::command]
pub async fn trello_conectar(api_key: String, token: String) -> Result<(), String> {
    let key = api_key.trim(); let token = token.trim();
    if key.is_empty() || token.is_empty() || key.len() > 256 || token.len() > 2048 { return Err("Escribe una clave API y un token de Trello válidos.".into()); }
    let cred = Credencial { access_token: token.to_owned(), api_key: Some(key.to_owned()), expires_at: 0, refresh_token: None };
    let url = comun::url_trello("members/me", &cred, &[])?;
    let respuesta = reqwest::Client::new().get(url).send().await.map_err(|_| "No se pudo validar el token de Trello.".to_string())?;
    if !respuesta.status().is_success() { return Err(comun::error_http("Trello", respuesta.status())); }
    comun::guardar("trello", &cred)
}

#[tauri::command]
pub async fn trello_tableros() -> Result<Value, String> { pedir(reqwest::Method::GET, "members/me/boards", &[("fields", "id,name,url"), ("filter", "open")], None).await }

#[tauri::command]
pub async fn trello_listas(tablero: String) -> Result<Value, String> {
    if !id_valido(&tablero) { return Err("El tablero seleccionado no es válido.".into()); }
    pedir(reqwest::Method::GET, &format!("boards/{tablero}/lists"), &[("filter", "open"), ("fields", "id,name")], None).await
}

#[tauri::command]
pub async fn trello_tarjetas(lista: String) -> Result<Value, String> {
    if !id_valido(&lista) { return Err("La lista seleccionada no es válida.".into()); }
    pedir(reqwest::Method::GET, &format!("lists/{lista}/cards"), &[("filter", "open"), ("fields", "id,name,desc,idList,url")], None).await
}

#[tauri::command]
pub async fn trello_crear_tarjeta(lista: String, nombre: String, descripcion: String, confirmado: bool) -> Result<Value, String> {
    confirmar_cambio(confirmado).map_err(|_| "Confirma la creación de la tarjeta antes de continuar.")?;
    if !id_valido(&lista) || nombre.trim().is_empty() || nombre.len() > 200 || descripcion.len() > 10_000 { return Err("Revisa el nombre y la descripción de la tarjeta.".into()); }
    pedir(reqwest::Method::POST, "cards", &[("idList", &lista), ("name", nombre.trim()), ("desc", &descripcion)], None).await
}

#[tauri::command]
pub async fn trello_mover_tarjeta(tarjeta: String, lista: String, confirmado: bool) -> Result<Value, String> {
    confirmar_cambio(confirmado).map_err(|_| "Confirma el movimiento de la tarjeta antes de continuar.")?;
    if !id_valido(&tarjeta) || !id_valido(&lista) { return Err("La tarjeta o la lista seleccionada no es válida.".into()); }
    pedir(reqwest::Method::PUT, &format!("cards/{tarjeta}"), &[("idList", &lista)], None).await
}

#[tauri::command]
pub async fn trello_editar_tarjeta(tarjeta: String, nombre: String, descripcion: String, confirmado: bool) -> Result<Value, String> {
    confirmar_cambio(confirmado).map_err(|_| "Confirma los cambios de la tarjeta antes de continuar.")?;
    if !id_valido(&tarjeta) || nombre.trim().is_empty() || nombre.len() > 200 || descripcion.len() > 10_000 { return Err("Revisa el nombre y la descripción de la tarjeta.".into()); }
    pedir(reqwest::Method::PUT, &format!("cards/{tarjeta}"), &[("name", nombre.trim()), ("desc", &descripcion)], None).await
}

fn id_valido(id: &str) -> bool { !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ids_no_pueden_inyectar_rutas() {
        assert!(id_valido("abc-123_X"));
        assert!(!id_valido("../members"));
        assert!(!id_valido("x?token=secret"));
    }
    #[test] fn rechaza_cambios_sin_confirmar() {
        assert!(confirmar_cambio(false).is_err());
        assert!(confirmar_cambio(true).is_ok());
    }
    #[test] fn error_de_trello_no_incluye_credenciales() {
        let cred = Credencial { access_token: "token-privado".into(), api_key: Some("clave-privada".into()), ..Default::default() };
        let url = comun::url_trello("members/me", &cred, &[]).unwrap();
        assert!(url.query().unwrap().contains("key=clave-privada"));
        let error = comun::error_http("Trello", reqwest::StatusCode::UNAUTHORIZED);
        assert!(!error.contains("token-privado") && !error.contains("clave-privada"));
    }
}
