use crate::integraciones::{comun, oauth};
use base64::{engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}, Engine};
use serde_json::{json, Value};

fn id_valido(id: &str) -> bool { !id.is_empty() && id.len() <= 256 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') }
fn url_mensaje(id: &str) -> Result<String, String> {
    if !id_valido(id) { return Err("El identificador del mensaje no es válido.".into()); }
    Ok(format!("https://gmail.googleapis.com/gmail/v1/users/me/messages/{id}?format=full"))
}
fn confirmar_envio(confirmado: bool) -> Result<(), String> {
    if confirmado { Ok(()) } else { Err("Confirma el envío antes de continuar.".into()) }
}

async fn get(path: &str) -> Result<Value, String> {
    let token = oauth::token_vigente("gmail").await?;
    comun::json(reqwest::Client::new().get(format!("https://gmail.googleapis.com/gmail/v1/users/me/{path}")).bearer_auth(token), "Gmail").await
}

#[tauri::command]
pub async fn gmail_listar() -> Result<Value, String> {
    let listado = get("messages?maxResults=12&q=in%3Ainbox").await?;
    let Some(mensajes) = listado.get("messages").and_then(Value::as_array) else { return Ok(json!([])); };
    let mut resultado = Vec::new();
    for mensaje in mensajes.iter().take(12) {
        let Some(id) = mensaje.get("id").and_then(Value::as_str).filter(|id| id_valido(id)) else { continue; };
        if let Ok(detalle) = get(&format!("messages/{id}?format=metadata&metadataHeaders=From&metadataHeaders=Subject&metadataHeaders=Date")).await {
            resultado.push(json!({"id":id,"snippet":detalle.get("snippet"),"headers":detalle.pointer("/payload/headers")}));
        }
    }
    Ok(json!(resultado))
}

fn cuerpo(payload: &Value) -> Option<String> {
    if payload.get("mimeType").and_then(Value::as_str) == Some("text/plain") {
        if let Some(data) = payload.pointer("/body/data").and_then(Value::as_str) {
            if let Ok(bytes) = URL_SAFE_NO_PAD.decode(data) { if let Ok(texto) = String::from_utf8(bytes) { return Some(texto); } }
        }
    }
    payload.get("parts").and_then(Value::as_array)?.iter().find_map(cuerpo)
}

#[tauri::command]
pub async fn gmail_leer(id: String) -> Result<Value, String> {
    let ruta = url_mensaje(&id)?;
    let token = oauth::token_vigente("gmail").await?;
    let detalle = comun::json(reqwest::Client::new().get(ruta).bearer_auth(token), "Gmail").await?;
    let headers = detalle.pointer("/payload/headers").and_then(Value::as_array).cloned().unwrap_or_default();
    let header = |nombre: &str| headers.iter().find(|h| h.get("name").and_then(Value::as_str).is_some_and(|v| v.eq_ignore_ascii_case(nombre))).and_then(|h| h.get("value")).and_then(Value::as_str).unwrap_or("");
    Ok(json!({"id":id,"de":header("From"),"asunto":header("Subject"),"fecha":header("Date"),"texto":cuerpo(&detalle["payload"]).unwrap_or_else(|| detalle.get("snippet").and_then(Value::as_str).unwrap_or("").to_owned())}))
}

#[tauri::command]
pub async fn gmail_enviar(para: String, asunto: String, texto: String, confirmado: bool) -> Result<(), String> {
    confirmar_envio(confirmado)?;
    let para = para.trim();
    if para.is_empty() || para.len() > 320 || para.contains(['\r', '\n']) || !para.contains('@') { return Err("Escribe una dirección de correo válida.".into()); }
    if asunto.len() > 998 || asunto.contains(['\r', '\n']) { return Err("El asunto no es válido.".into()); }
    if texto.len() > 200_000 { return Err("El mensaje supera el tamaño permitido.".into()); }
    let asunto = format!("=?UTF-8?B?{}?=", STANDARD.encode(asunto.as_bytes()));
    let raw = format!("To: {para}\r\nSubject: {asunto}\r\nContent-Type: text/plain; charset=UTF-8\r\nMIME-Version: 1.0\r\n\r\n{texto}");
    let raw = URL_SAFE_NO_PAD.encode(raw.as_bytes());
    let token = oauth::token_vigente("gmail").await?;
    comun::json(reqwest::Client::new().post("https://gmail.googleapis.com/gmail/v1/users/me/messages/send").bearer_auth(token).json(&json!({"raw":raw})), "Gmail").await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn impide_inyeccion_en_id_y_encabezados() {
        assert!(!id_valido("id/otro"));
        assert!(!id_valido("\r\nBcc: persona@example.com"));
        assert!(id_valido("abc_123-x"));
    }
    #[test] fn exige_confirmacion_para_enviar() {
        assert!(confirmar_envio(false).is_err());
        assert!(confirmar_envio(true).is_ok());
        assert_eq!(url_mensaje("abc_123-x").unwrap(), "https://gmail.googleapis.com/gmail/v1/users/me/messages/abc_123-x?format=full");
        assert!(url_mensaje("../secret").is_err());
    }
}
