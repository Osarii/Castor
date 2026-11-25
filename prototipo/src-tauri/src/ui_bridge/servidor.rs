use super::js::{accion_valida, js_accion, valida_token};
use serde_json::{json, Value};
use std::{io::{Read, Write}, net::TcpStream, sync::{mpsc, Mutex}, time::Duration};
use tauri::WebviewWindow;

const MAX_BODY: usize = 16 * 1024;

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
    let mut request = Vec::new(); let mut buf = [0; 2048];
    while !request.windows(4).any(|w| w == b"\r\n\r\n") && request.len() <= 4096 {
        let n = stream.read(&mut buf)?; if n == 0 { return Ok(()) } request.extend_from_slice(&buf[..n]);
    }
    let head_end = request.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4);
    let Some(head_end) = head_end else { return escribir(&mut stream, 413, json!({"ok":false,"error":"Petición demasiado grande"})) };
    if head_end > 4096 { return escribir(&mut stream,413,json!({"ok":false,"error":"Cabeceras demasiado grandes"})); }
    let headers = String::from_utf8_lossy(&request[..head_end]);
    let autorizado = headers.lines().any(|l| l.trim().strip_prefix("Authorization: Bearer ").or_else(|| l.trim().strip_prefix("authorization: Bearer ")).is_some_and(|t| valida_token(t, token)));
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

