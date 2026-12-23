use super::js::{accion_valida, js_accion, valida_token, MAX_REF, MAX_TEXT};
use serde_json::{json, Value};
use std::{io::{Read, Write}, net::TcpStream, sync::{mpsc, Mutex}, time::Duration};
use tauri::WebviewWindow;

// El JSON compacto de «escribir» más hasta 6 bytes (\u00XX) por byte de texto y ref.
const MAX_BODY: usize = r#"{"accion":"escribir","ref":"","texto":"","enviar":false}"#.len()
    + 6 * (MAX_TEXT + MAX_REF);

fn respuesta(window: &WebviewWindow, js: String) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    window.eval_with_callback(js, move |result| { let _ = tx.send(result); }).map_err(|e| e.to_string())?;
    let raw = rx.recv_timeout(Duration::from_secs(35)).map_err(|_| "Tiempo de espera del webview agotado".to_string())?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| format!("Resultado JS inválido: {e}"))?;
    if value["ok"] == false {
        return Err(value["error"].as_str().unwrap_or("Falló la acción UI; ejecute ui_snapshot de nuevo").to_owned());
    }
    Ok(value)
}

pub(super) fn atender(mut stream: TcpStream, token: &str, window: &WebviewWindow, lock: &Mutex<()>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut request = Vec::new(); let mut buf = [0; 2048];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() <= 4096 {
        let n = stream.read(&mut buf)?; if n == 0 { return Ok(()) } request.extend_from_slice(&buf[..n]);
    }
    let head_end = request.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4);
    let Some(head_end) = head_end else { return escribir(&mut stream, 413, json!({"ok":false,"error":"Petición demasiado grande"})) };
    if head_end > 4096 { return escribir(&mut stream,413,json!({"ok":false,"error":"Cabeceras demasiado grandes"})); }
    let headers = String::from_utf8_lossy(&request[..head_end]);
    let host = format!("127.0.0.1:{}", stream.local_addr()?.port());
    if !cabecera_unica(&headers, "host").is_some_and(|h| h == host) {
        return escribir(&mut stream, 421, json!({"ok":false,"error":"Host no permitido"}));
    }
    let autorizado = cabecera_unica(&headers, "authorization")
        .and_then(|v| v.split_once(' '))
        .is_some_and(|(esquema, valor)| esquema.eq_ignore_ascii_case("Bearer") && valida_token(valor, token));
    if !autorizado { return escribir(&mut stream, 401, json!({"ok":false,"error":"No autorizado"})) }
    if !headers.starts_with("POST /ui HTTP/1.") { return escribir(&mut stream, 404, json!({"ok":false,"error":"Ruta inválida"})) }
    let longitud = headers.lines().find_map(|l| { let (name,value)=l.split_once(':')?; (name.eq_ignore_ascii_case("content-length")).then(|| value.trim().parse::<usize>().ok()).flatten() }).unwrap_or(MAX_BODY + 1);
    if longitud > MAX_BODY { return escribir(&mut stream, 413, json!({"ok":false,"error":"Petición demasiado grande"})) }
    while request.len() - head_end < longitud { let n = stream.read(&mut buf)?; if n == 0 { return Ok(()) } request.extend_from_slice(&buf[..n]); }
    let result = (|| -> Result<Value,String> {
        let input: Value = serde_json::from_slice(&request[head_end..head_end+longitud]).map_err(|e| e.to_string())?;
        let action = accion_valida(&input).map_err(str::to_owned)?;
        let _guard = lock.lock().map_err(|e| e.to_string())?;
        let out = if action == "esperar" {
            // El sondeo vive en Rust: cada comprobación es un eval síncrono corto.
            let fin = std::time::Instant::now() + Duration::from_millis(input["timeout_ms"].as_u64().unwrap_or(0));
            loop {
                let r = respuesta(window, js_accion(&input).map_err(str::to_owned)?)?;
                if r["encontrado"] == true || std::time::Instant::now() >= fin { break r; }
                std::thread::sleep(Duration::from_millis(100));
            }
        } else { respuesta(window, js_accion(&input).map_err(str::to_owned)?)? };
        if action == "snapshot" { Ok(json!({"ok":true,"titulo":out["titulo"],"url":out["url"],"elementos":out["elementos"]})) }
        else if action == "texto" { Ok(json!({"ok":true,"texto":out["texto"].as_str().unwrap_or("").chars().take(20000).collect::<String>()})) }
        else { let mut value=out; if let Some(o)=value.as_object_mut(){o.insert("ok".into(),json!(true));} Ok(value) }
    })();
    match result { Ok(v) => escribir(&mut stream,200,v), Err(e) => escribir(&mut stream,400,json!({"ok":false,"error":e})) }
}

fn escribir(stream: &mut TcpStream, code: u16, value: Value) -> std::io::Result<()> {
    let body = value.to_string();
    write!(stream,"HTTP/1.1 {code} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", if code==200{"OK"}else if code==401{"Unauthorized"}else if code==404{"Not Found"}else{"Bad Request"},body.len(),body)
}


fn cabecera_unica<'a>(headers: &'a str, nombre: &str) -> Option<&'a str> {
    let mut valores = headers.lines().skip(1).filter_map(|l| l.split_once(':'))
        .filter(|(k, _)| k.eq_ignore_ascii_case(nombre)).map(|(_, v)| v.trim());
    let valor = valores.next()?;
    if valores.next().is_some() { return None; }
    Some(valor)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cuerpo_admite_texto_de_16000_bytes_con_escape_maximo() {
        let texto = "\0".repeat(16_000);
        let body = json!({
            "accion": "escribir",
            "ref": "\0".repeat(16),
            "texto": texto,
            "enviar": false
        }).to_string();

        assert_eq!(body.matches(r"\u0000").count(), 16_016);
        assert_eq!(body.len(), MAX_BODY);
        let input = serde_json::from_str(&body).unwrap();
        assert_eq!(accion_valida(&input), Ok("escribir"));
        assert_eq!(input["texto"], texto);
    }

    #[test]
    fn cabeceras_insensibles_a_mayusculas_y_sin_duplicados() {
        let h = "POST /ui HTTP/1.1\r\nhOsT: 127.0.0.1:1234\r\nAUTHORIZATION: Bearer token\r\n\r\n";
        assert_eq!(cabecera_unica(h, "host"), Some("127.0.0.1:1234"));
        assert_eq!(cabecera_unica(h, "authorization"), Some("Bearer token"));
        assert_eq!(cabecera_unica(&(h.to_owned() + "Host: ajeno\r\n"), "host"), None);
    }
}
