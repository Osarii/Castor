use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Credencial {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: u64,
    pub api_key: Option<String>,
}

pub fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn entrada(proveedor: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new("quimera-integraciones", proveedor)
        .map_err(|_| "No se pudo acceder al llavero del sistema.".to_string())
}

pub trait AlmacenSeguro {
    fn obtener(&self, proveedor: &str) -> Result<Option<String>, ()>;
    fn guardar(&self, proveedor: &str, valor: &str) -> Result<(), ()>;
    fn borrar(&self, proveedor: &str) -> Result<(), ()>;
}

struct Llavero;
impl AlmacenSeguro for Llavero {
    fn obtener(&self, proveedor: &str) -> Result<Option<String>, ()> {
        match entrada(proveedor).map_err(|_| ())?.get_password() {
            Ok(valor) => Ok(Some(valor)), Err(keyring::Error::NoEntry) => Ok(None), Err(_) => Err(()),
        }
    }
    fn guardar(&self, proveedor: &str, valor: &str) -> Result<(), ()> {
        entrada(proveedor).map_err(|_| ())?.set_password(valor).map_err(|_| ())
    }
    fn borrar(&self, proveedor: &str) -> Result<(), ()> {
        match entrada(proveedor).map_err(|_| ())?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()), Err(_) => Err(()),
        }
    }
}

fn leer_con(almacen: &impl AlmacenSeguro, proveedor: &str) -> Result<Option<Credencial>, String> {
    match almacen.obtener(proveedor).map_err(|_| "No se pudo leer la credencial del llavero del sistema.")? {
        Some(texto) => serde_json::from_str(&texto).map(Some)
            .map_err(|_| "La credencial guardada no es válida. Desconecta y vuelve a conectar.".into()),
        None => Ok(None),
    }
}

fn guardar_con(almacen: &impl AlmacenSeguro, proveedor: &str, credencial: &Credencial) -> Result<(), String> {
    let texto = serde_json::to_string(credencial).map_err(|_| "No se pudo preparar la credencial.".to_string())?;
    almacen.guardar(proveedor, &texto)
        .map_err(|_| "No se pudo guardar la credencial en el llavero del sistema.".into())
}

fn borrar_con(almacen: &impl AlmacenSeguro, proveedor: &str) -> Result<(), String> {
    almacen.borrar(proveedor).map_err(|_| "No se pudo quitar la credencial del llavero del sistema.".into())
}

pub fn leer(proveedor: &str) -> Result<Option<Credencial>, String> {
    crate::llavero::con_almacen(crate::llavero::habilitado(), Ok(None), || leer_con(&Llavero, proveedor))
}
pub fn guardar(proveedor: &str, credencial: &Credencial) -> Result<(), String> {
    crate::llavero::con_almacen(
        crate::llavero::habilitado(),
        Err("El llavero está desactivado en esta copia de Quimera".into()),
        || guardar_con(&Llavero, proveedor, credencial),
    )
}
pub fn borrar(proveedor: &str) -> Result<(), String> {
    crate::llavero::con_almacen(crate::llavero::habilitado(), Ok(()), || borrar_con(&Llavero, proveedor))
}

#[cfg(test)]
fn respuesta_prueba(estado: u16, cuerpo: &'static str) -> String {
    use std::{io::{Read, Write}, net::TcpListener, thread};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let direccion = listener.local_addr().unwrap();
    thread::spawn(move || {
        if let Ok((mut socket, _)) = listener.accept() {
            let mut request = [0u8; 512]; let _ = socket.read(&mut request);
            let respuesta = format!("HTTP/1.1 {estado} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}", cuerpo.len());
            let _ = socket.write_all(respuesta.as_bytes());
        }
    });
    format!("http://{direccion}")
}

pub fn token_para_usuario(_proveedor: &str, valor: &Value) -> Result<Credencial, String> {
    let access = valor.get("access_token").and_then(Value::as_str)
        .filter(|s| !s.is_empty()).ok_or("La respuesta de autorización no incluyó acceso.")?;
    Ok(Credencial {
        access_token: access.to_owned(),
        refresh_token: valor.get("refresh_token").and_then(Value::as_str).map(str::to_owned),
        expires_at: ahora().saturating_add(valor.get("expires_in").and_then(Value::as_u64).unwrap_or(3600)),
        api_key: None,
    })
}

pub fn error_http(proveedor: &str, estado: reqwest::StatusCode) -> String {
    match estado.as_u16() {
        401 => format!("La sesión de {proveedor} expiró. Vuelve a conectar la integración."),
        403 => format!("{proveedor} no concedió los permisos necesarios. Revisa los permisos y vuelve a conectar."),
        429 => format!("{proveedor} limitó temporalmente las solicitudes. Espera un momento e inténtalo de nuevo."),
        _ => format!("{proveedor} respondió con un error. Inténtalo de nuevo."),
    }
}

pub async fn json(req: reqwest::RequestBuilder, proveedor: &str) -> Result<Value, String> {
    let respuesta = req.send().await.map_err(|_| format!("No se pudo conectar con {proveedor}. Revisa la conexión e inténtalo de nuevo."))?;
    let estado = respuesta.status();
    if !estado.is_success() { return Err(error_http(proveedor, estado)); }
    if estado == reqwest::StatusCode::NO_CONTENT { return Ok(Value::Null); }
    respuesta.json().await.map_err(|_| format!("{proveedor} devolvió una respuesta que no se pudo leer."))
}

pub fn url_trello(ruta: &str, credencial: &Credencial, extras: &[(&str, &str)]) -> Result<reqwest::Url, String> {
    let api_key = credencial.api_key.as_deref().ok_or("Falta la clave de Trello.")?;
    let mut url = reqwest::Url::parse(&format!("https://api.trello.com/1/{ruta}"))
        .map_err(|_| "No se pudo preparar la solicitud a Trello.")?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("key", api_key).append_pair("token", &credencial.access_token);
        for (key, value) in extras { query.append_pair(key, value); }
    }
    Ok(url)
}

pub fn pkce(verifier: &str) -> String {
    use sha2::{Digest, Sha256};
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Memoria(Mutex<HashMap<String, String>>);
    impl AlmacenSeguro for Memoria {
        fn obtener(&self, p: &str) -> Result<Option<String>, ()> { Ok(self.0.lock().unwrap().get(p).cloned()) }
        fn guardar(&self, p: &str, v: &str) -> Result<(), ()> { self.0.lock().unwrap().insert(p.into(), v.into()); Ok(()) }
        fn borrar(&self, p: &str) -> Result<(), ()> { self.0.lock().unwrap().remove(p); Ok(()) }
    }

    #[test]
    fn llavero_guarda_lee_y_borra_credenciales_con_almacen_aislado() {
        let memoria = Memoria::default();
        let credencial = Credencial { access_token: "secreto-privado".into(), refresh_token: Some("renovacion-privada".into()), expires_at: 55, ..Default::default() };
        guardar_con(&memoria, "gmail", &credencial).unwrap();
        assert_eq!(leer_con(&memoria, "gmail").unwrap().unwrap().access_token, "secreto-privado");
        borrar_con(&memoria, "gmail").unwrap();
        assert!(leer_con(&memoria, "gmail").unwrap().is_none());
        assert!(!error_http("Gmail", reqwest::StatusCode::UNAUTHORIZED).contains("secreto-privado"));
    }

    #[test]
    fn respuestas_http_simuladas_mapean_401_403_429_sin_devolver_el_cuerpo() {
        for (status, mensaje) in [(401, "expiró"), (403, "permisos"), (429, "limitó") ] {
            let url = respuesta_prueba(status, r#"{"token":"secreto-de-prueba"}"#);
            let resultado = tauri::async_runtime::block_on(json(reqwest::Client::new().get(url), "Gmail"));
            let error = resultado.unwrap_err();
            assert!(error.contains(mensaje));
            assert!(!error.contains("secreto-de-prueba"));
        }
    }

    #[test]
    fn errores_de_red_se_traducen_sin_incluir_urls_o_tokens() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let direccion = listener.local_addr().unwrap(); drop(listener);
        let resultado = tauri::async_runtime::block_on(json(reqwest::Client::new().get(format!("http://{direccion}/?token=secreto")), "Trello"));
        let error = resultado.unwrap_err();
        assert!(error.contains("No se pudo conectar"));
        assert!(!error.contains("secreto"));
    }

    #[test]
    fn token_y_url_de_trello_se_construyen_sin_exponer_credenciales_en_errores() {
        let c = Credencial { access_token: "token-privado".into(), api_key: Some("clave-privada".into()), ..Default::default() };
        let url = url_trello("members/me", &c, &[]).unwrap();
        assert!(url.query().unwrap().contains("token=token-privado"));
        let mensaje = error_http("Trello", reqwest::StatusCode::UNAUTHORIZED);
        assert!(!mensaje.contains("token-privado"));
        assert!(!mensaje.contains("clave-privada"));
    }

    #[test]
    fn convierte_401_403_429_en_avisos_claros() {
        assert!(error_http("Trello", reqwest::StatusCode::UNAUTHORIZED).contains("Vuelve a conectar"));
        assert!(error_http("Gmail", reqwest::StatusCode::FORBIDDEN).contains("permisos"));
        assert!(error_http("Spotify", reqwest::StatusCode::TOO_MANY_REQUESTS).contains("Espera"));
    }

    #[test]
    fn pkce_sha256_usa_base64_url_sin_relleno() {
        assert_eq!(pkce("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
