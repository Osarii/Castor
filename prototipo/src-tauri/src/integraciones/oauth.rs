use crate::integraciones::comun::{self, Credencial};
use std::{net::Ipv4Addr, time::Duration};
use tokio::{net::{TcpListener, TcpStream}, time::timeout};

const SCOPE_GOOGLE: &str = "https://www.googleapis.com/auth/gmail.readonly https://www.googleapis.com/auth/gmail.send";
const SCOPE_SPOTIFY: &str = "user-read-playback-state user-read-currently-playing user-modify-playback-state";

fn verifier() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

fn id_cliente(proveedor: &str) -> Result<String, String> {
    if let Some(credencial) = comun::leer(&format!("oauth-client-id-{proveedor}"))? {
        let id = credencial.access_token.trim();
        if !id.is_empty() { return Ok(id.to_owned()); }
    }
    let variable = if proveedor == "gmail" { "QUIMERA_GOOGLE_CLIENT_ID" } else { "QUIMERA_SPOTIFY_CLIENT_ID" };
    std::env::var(variable).ok().filter(|v| !v.trim().is_empty())
        .or_else(|| if proveedor == "gmail" { option_env!("QUIMERA_GOOGLE_CLIENT_ID").map(str::to_owned) } else { option_env!("QUIMERA_SPOTIFY_CLIENT_ID").map(str::to_owned) })
        .ok_or_else(|| format!("Configura {variable} para conectar {proveedor}."))
}

#[tauri::command]
pub fn integraciones_oauth_configurar_client_id(proveedor: String, client_id: String) -> Result<(), String> {
    if proveedor != "spotify" { return Err("La configuración manual de OAuth aún no está disponible para ese servicio.".into()); }
    let id = client_id.trim();
    if id.is_empty() || id.len() > 256 || !id.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return Err("Copia el Client ID completo de la app de Spotify, sin espacios.".into());
    }
    comun::guardar(&format!("oauth-client-id-{proveedor}"), &Credencial { access_token: id.to_owned(), ..Credencial::default() })
}

fn url_autorizacion(proveedor: &str, client_id: &str, redirect: &str, state: &str, challenge: &str) -> Result<String, String> {
    let (base, scopes) = if proveedor == "gmail" { ("https://accounts.google.com/o/oauth2/v2/auth", SCOPE_GOOGLE) }
        else { ("https://accounts.spotify.com/authorize", SCOPE_SPOTIFY) };
    let mut url = reqwest::Url::parse(base).map_err(|_| "No se pudo iniciar OAuth.")?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("client_id", client_id).append_pair("redirect_uri", redirect)
            .append_pair("response_type", "code").append_pair("scope", scopes)
            .append_pair("state", state).append_pair("code_challenge", challenge)
            .append_pair("code_challenge_method", "S256");
        if proveedor == "gmail" { q.append_pair("access_type", "offline").append_pair("prompt", "consent"); }
    }
    Ok(url.to_string())
}

async fn recibir(stream: &mut TcpStream) -> Option<String> {
    let limite = tokio::time::Instant::now() + Duration::from_secs(5);
    let mut bytes = Vec::new(); let mut bloque = [0u8; 1024];
    while bytes.len() < 8192 {
        let restante = limite.checked_duration_since(tokio::time::Instant::now())?;
        timeout(restante, stream.readable()).await.ok()?.ok()?;
        match stream.try_read(&mut bloque) {
            Ok(0) => return None,
            Ok(n) => { bytes.extend_from_slice(&bloque[..n]); if bytes.ends_with(b"\r\n\r\n") { return String::from_utf8(bytes).ok(); } }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
            Err(_) => return None,
        }
    }
    None
}

async fn responder(stream: &mut TcpStream) {
    let cuerpo = "<html><body><p>Autorización recibida. Puedes volver a Quimera.</p></body></html>";
    let respuesta = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", cuerpo.len(), cuerpo);
    let mut bytes = respuesta.as_bytes(); let plazo = tokio::time::Instant::now() + Duration::from_secs(1);
    while !bytes.is_empty() {
        let Some(restante) = plazo.checked_duration_since(tokio::time::Instant::now()) else { break };
        if timeout(restante, stream.writable()).await.ok().and_then(Result::ok).is_none() { break; }
        match stream.try_write(bytes) { Ok(0) => break, Ok(n) => bytes = &bytes[n..], Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue, Err(_) => break }
    }
}

async fn codigo_oauth(proveedor: &str, listener: TcpListener, state: &str) -> Result<String, String> {
    let (mut stream, _) = timeout(Duration::from_secs(180), listener.accept()).await
        .map_err(|_| "Se agotó el tiempo para autorizar la integración.".to_string())?
        .map_err(|_| "No se pudo recibir el retorno de autorización.".to_string())?;
    let peticion = recibir(&mut stream).await.ok_or("No se pudo leer el retorno de autorización.")?;
    let mut lineas = peticion.split("\r\n");
    let primera = lineas.next().unwrap_or_default();
    let destino = primera.split_whitespace().nth(1).unwrap_or_default();
    let host = lineas.find_map(|l| l.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("host")).map(|(_, v)| v.trim().to_owned())).unwrap_or_default();
    let url = reqwest::Url::parse(&format!("http://{host}{destino}")).map_err(|_| "Retorno OAuth inválido.")?;
    if url.path() != format!("/{proveedor}/callback") || !host.starts_with("127.0.0.1:") {
        return Err("Retorno OAuth inválido.".into());
    }
    let params: Vec<_> = url.query_pairs().collect();
    let un_valor = |key: &str| params.iter().filter(|(k, _)| k == key).map(|(_, v)| v.as_ref()).collect::<Vec<_>>();
    let estados = un_valor("state");
    if estados.len() != 1 || estados[0] != state { return Err("No se pudo validar la respuesta de autorización. Vuelve a conectar.".into()); }
    let errores = un_valor("error");
    if !errores.is_empty() { return Err(if errores[0] == "access_denied" { "Se canceló el acceso." } else { "El proveedor no pudo autorizar la integración." }.into()); }
    let codigos = un_valor("code");
    if codigos.len() != 1 || codigos[0].is_empty() || codigos[0].len() > 4096 { return Err("La respuesta de autorización no incluyó un código válido.".into()); }
    responder(&mut stream).await;
    Ok(codigos[0].to_owned())
}

async fn intercambio(proveedor: &str, cliente: &str, redirect: &str, code: &str, verifier: &str) -> Result<Credencial, String> {
    let endpoint = if proveedor == "gmail" { "https://oauth2.googleapis.com/token" } else { "https://accounts.spotify.com/api/token" };
    let client = reqwest::Client::new();
    let respuesta = client.post(endpoint).form(&[
        ("grant_type", "authorization_code"), ("client_id", cliente), ("redirect_uri", redirect),
        ("code", code), ("code_verifier", verifier),
    ]).send().await.map_err(|_| "No se pudo intercambiar el código OAuth.".to_string())?;
    let status = respuesta.status();
    if !status.is_success() { return Err(comun::error_http(proveedor, status)); }
    let json: serde_json::Value = respuesta.json().await.map_err(|_| "El proveedor devolvió una respuesta OAuth inválida.".to_string())?;
    comun::token_para_usuario(proveedor, &json)
}

#[tauri::command]
pub async fn integraciones_oauth_conectar(proveedor: String) -> Result<(), String> {
    if proveedor != "gmail" && proveedor != "spotify" { return Err("OAuth no está disponible para esa integración.".into()); }
    let cliente = id_cliente(&proveedor)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.map_err(|_| "No se pudo abrir el retorno local seguro.")?;
    let puerto = listener.local_addr().map_err(|_| "No se pudo preparar el retorno local.")?.port();
    let redirect = format!("http://127.0.0.1:{puerto}/{proveedor}/callback");
    let secreto = verifier();
    let challenge = comun::pkce(&secreto);
    let state = uuid::Uuid::new_v4().to_string();
    let url = url_autorizacion(&proveedor, &cliente, &redirect, &state, &challenge)?;
    crate::auth_github::abrir_navegador(url).await?;
    let code = codigo_oauth(&proveedor, listener, &state).await?;
    let credencial = intercambio(&proveedor, &cliente, &redirect, &code, &secreto).await?;
    comun::guardar(&proveedor, &credencial)
}

pub async fn token_vigente(proveedor: &str) -> Result<String, String> {
    let mut cred = comun::leer(proveedor)?.ok_or_else(|| format!("Conecta {proveedor} primero."))?;
    if cred.expires_at > comun::ahora().saturating_add(60) { return Ok(cred.access_token); }
    let refresh = cred.refresh_token.clone().ok_or_else(|| format!("La sesión de {proveedor} expiró. Vuelve a conectar."))?;
    let cliente = id_cliente(proveedor)?;
    let endpoint = if proveedor == "gmail" { "https://oauth2.googleapis.com/token" } else { "https://accounts.spotify.com/api/token" };
    let respuesta = reqwest::Client::new().post(endpoint).form(&[
        ("grant_type", "refresh_token"), ("client_id", cliente.as_str()), ("refresh_token", refresh.as_str()),
    ]).send().await.map_err(|_| format!("No se pudo renovar la sesión de {proveedor}."))?;
    let status = respuesta.status();
    if !status.is_success() { return Err(comun::error_http(proveedor, status)); }
    let json: serde_json::Value = respuesta.json().await.map_err(|_| format!("{proveedor} devolvió una renovación inválida."))?;
    cred.access_token = json.get("access_token").and_then(|v| v.as_str()).ok_or("La renovación no incluyó acceso.")?.into();
    cred.expires_at = comun::ahora().saturating_add(json.get("expires_in").and_then(|v| v.as_u64()).unwrap_or(3600));
    comun::guardar(proveedor, &cred)?;
    Ok(cred.access_token)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oauth_incluye_state_y_challenge_s256_y_usa_loopback_ipv4() {
        let url = url_autorizacion("spotify", "id", "http://127.0.0.1:1234/spotify/callback", "estado-seguro", "desafio").unwrap();
        let parsed = reqwest::Url::parse(&url).unwrap();
        let p: std::collections::HashMap<_, _> = parsed.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
        assert_eq!(p["state"], "estado-seguro");
        assert_eq!(p["code_challenge"], "desafio");
        assert_eq!(p["code_challenge_method"], "S256");
        assert_eq!(parsed.query_pairs().find(|(k, _)| k == "redirect_uri").unwrap().1, "http://127.0.0.1:1234/spotify/callback");
    }
}
