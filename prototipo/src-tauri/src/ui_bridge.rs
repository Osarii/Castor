use serde_json::{Value, json};
use std::{io::{Read, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, sync::{Arc, Mutex, mpsc}, time::Duration};
use subtle::ConstantTimeEq;
use tauri::{Manager, WebviewWindow};

const MAX_BODY: usize = 16 * 1024;
const MAX_TEXT: usize = 8_000;
const MAX_WAIT: u64 = 30_000;

fn valida_token(token: &str, esperado: &str) -> bool {
    token.len() == esperado.len() && token.as_bytes().ct_eq(esperado.as_bytes()).into()
}

fn accion_valida(v: &Value) -> Result<&str, &'static str> {
    let accion = v["accion"].as_str().ok_or("Acción requerida")?;
    match accion {
        "snapshot" | "texto" => Ok(accion),
        "click" if v["ref"].as_str().is_some_and(|s| s.len() <= 16) => Ok(accion),
        "escribir" if v["ref"].as_str().is_some_and(|s| s.len() <= 16)
            && v["texto"].as_str().is_some_and(|s| s.len() <= MAX_TEXT) => Ok(accion),
        "esperar" if v["texto"].as_str().is_some_and(|s| !s.is_empty() && s.len() <= 500)
            && v["timeout_ms"].as_u64().is_some_and(|n| n <= MAX_WAIT) => Ok(accion),
        "tecla" if matches!(v["tecla"].as_str(), Some("Enter" | "Tab" | "Escape" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Backspace" | "Delete")) => Ok(accion),
        _ => Err("Acción o parámetros inválidos"),
    }
}

fn js_accion(v: &Value) -> Result<String, &'static str> {
    let a = accion_valida(v)?;
    let literal = |key: &str| serde_json::to_string(&v[key]).unwrap_or_else(|_| "null".into());
    let script = match a {
        "snapshot" => r#"(()=>{const vis=e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'};const es=[...document.querySelectorAll('button,a[href],input,textarea,select,[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="tab"],h1,h2,h3,h4,h5,h6')].filter(vis).slice(0,300);window.__castorRefs=new Map(es.map((e,i)=>['e'+(i+1),e]));return {titulo:document.title,url:location.href,elementos:es.map((e,i)=>({ref:'e'+(i+1),rol:e.getAttribute('role')||({BUTTON:'button',A:'link',INPUT:'textbox',TEXTAREA:'textbox',SELECT:'combobox'}[e.tagName]||e.tagName.toLowerCase()),texto:(e.innerText||e.value||e.getAttribute('aria-label')||'').trim().slice(0,120),habilitado:!e.disabled,visible:true}))}})()"#.to_owned(),
        "click" => format!("(()=>{{const e=window.__castorRefs?.get({});if(!e)throw Error('Referencia caducada');e.click();return {{}}}})()", literal("ref")),
        "escribir" => format!("(()=>{{const e=window.__castorRefs?.get({});if(!e)throw Error('Referencia caducada');e.focus();const s={};if(e.isContentEditable)e.textContent=s;else{{const p=Object.getOwnPropertyDescriptor(Object.getPrototypeOf(e),'value')?.set;p?p.call(e,s):e.value=s}}e.dispatchEvent(new Event('input',{{bubbles:true}}));e.dispatchEvent(new Event('change',{{bubbles:true}}));{}return {{}}}})()", literal("ref"), literal("texto"), if v["enviar"]==true { "e.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));e.form?.requestSubmit();" } else { "" }),
        "tecla" => format!("(()=>{{const e=document.activeElement||document.body,k={};for(const t of ['keydown','keypress','keyup'])e.dispatchEvent(new KeyboardEvent(t,{{key:k,bubbles:true}}));return {{}}}})()", literal("tecla")),
        "texto" => "(()=>({texto:(document.body?.innerText||'').slice(0,20000)}))()".into(),
        "esperar" => format!("(()=>new Promise(resolve=>{{const t={},end=Date.now()+{};const check=()=>{{if((document.body?.innerText||'').includes(t)){{resolve({{encontrado:true}});return}}if(Date.now()>=end){{resolve({{encontrado:false}});return}}setTimeout(check,100)}};check()}}))()", literal("texto"), v["timeout_ms"].as_u64().unwrap_or(0)),
        _ => return Err("Acción inválida"),
    };
    Ok(script)
}

fn respuesta(window: &WebviewWindow, js: String) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    window.eval_with_callback(js, move |result| { let _ = tx.send(result); }).map_err(|e| e.to_string())?;
    let raw = rx.recv_timeout(Duration::from_secs(35)).map_err(|_| "Tiempo de espera del webview agotado".to_string())?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| format!("Resultado JS inválido: {e}"))?;
    Ok(value)
}

fn atender(mut stream: TcpStream, token: &str, window: &WebviewWindow, lock: &Mutex<()>) -> std::io::Result<()> {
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
        let out = respuesta(window, js_accion(&input).map_err(str::to_owned)?)?;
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

pub fn iniciar(app: tauri::AppHandle) {
    if std::env::var("CASTOR_UI_BRIDGE").ok().as_deref() != Some("1") { return; }
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST,0)) else { return; };
    if listener.set_nonblocking(true).is_err() { return; }
    let Ok(window) = app.get_webview_window("main").ok_or(()) else { return; };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let token = uuid::Uuid::new_v4().simple().to_string();
    let path = std::env::var_os("CASTOR_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| app.path().app_data_dir().unwrap_or_else(|_| std::path::PathBuf::from("/tmp/castor")));
    if std::fs::create_dir_all(&path).is_err() { return; }
    let file = path.join("ui-bridge.json");
    if std::fs::write(&file,json!({"puerto":port,"token":token}).to_string()).is_err() { return; }
    let lock = Arc::new(Mutex::new(()));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let thread_stop = stop.clone();
    let bridge_window=window.clone();
    std::thread::spawn(move || {
        while !thread_stop.load(std::sync::atomic::Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream,_)) => { let _=atender(stream,&token,&bridge_window,&lock); },
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
        let _=std::fs::remove_file(file);
    });
    let (close_tx, close_rx) = mpsc::channel::<()>();
    let close_stop=stop.clone();
    std::thread::spawn(move || { let _=close_rx.recv(); close_stop.store(true,std::sync::atomic::Ordering::Relaxed); });
    window.on_window_event(move |event| if matches!(event,tauri::WindowEvent::Destroyed) { let _=close_tx.send(()); });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn token_constante_y_valido() { assert!(valida_token("0123456789abcdef0123456789abcdef","0123456789abcdef0123456789abcdef")); assert!(!valida_token("x","0123456789abcdef0123456789abcdef")); }
    #[test] fn limita_parametros() { assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"ok"})).is_ok()); assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"x".repeat(MAX_TEXT+1)})).is_err()); }
    #[test] fn js_fijo_y_escapado() { let input=json!({"accion":"escribir","ref":"e1","texto":"'); alert(1)//"}); let js=js_accion(&input).unwrap(); assert!(js.contains("e.textContent=s") || js.contains("e.value=s")); assert!(!js.contains("eval(")); assert!(js_accion(&json!({"accion":"arbitrario","js":"alert(1)"})).is_err()); }
    #[test] fn limite_cuerpo() { assert!(MAX_BODY < 20_000); assert_eq!(MAX_WAIT,30_000); }
}
