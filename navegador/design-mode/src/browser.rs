//! CDP adapter for dynamic projects; Lodge's static adapter remains available.
use crate::{
    inspection::{Element, Snapshot},
    policy::LocalProject,
};
use castor_browser_core::network::{PolicyDecision, RequestContext, RequestPolicy, ResourceType};
use serde_json::{Value, json};
use std::{
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};
use url::Url;

pub struct Browser {
    child: Child,
    profile: PathBuf,
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    pub generation: String,
    signature: Value,
    endpoint: String,
    target: String,
    viewport: (u32, u32),
    _network_guard: std::net::TcpListener,
}
pub fn validate_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(
            LocalProject.decide(&RequestContext {
                url: &url,
                top_level_url: &url,
                initiator: None,
                resource_type: ResourceType::Document
            }),
            PolicyDecision::Allow
        )
    {
        return Err(
            "El navegador solo permite servidores HTTP(S) locales sin credenciales en la URL"
                .into(),
        );
    }
    Ok(url)
}
fn executable() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("CASTOR_CHROMIUM_BIN") {
        let p = PathBuf::from(path);
        if p.is_file() {
            return Ok(p);
        }
        return Err("CASTOR_CHROMIUM_BIN no existe".into());
    }
    #[allow(unused_mut)]
    let mut names = vec![
        "chromium",
        "chromium-browser",
        "google-chrome",
        "chrome.exe",
    ];
    #[cfg(target_os = "macos")]
    names.push("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
    #[cfg(windows)]
    names.extend([
        "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
        "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
    ]);
    for name in names {
        for dir in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
            let p = dir.join(name);
            if p.is_file() {
                return Ok(p);
            }
        }
        let p = PathBuf::from(name);
        if p.is_absolute() && p.is_file() {
            return Ok(p);
        }
    }
    Err("Instala Chromium/Chrome/Edge o configura CASTOR_CHROMIUM_BIN".into())
}
impl Browser {
    pub fn launch(data: &Path) -> Result<Self, String> {
        Self::launch_inner(data, false)
    }
    fn launch_inner(data: &Path, _test_fixture: bool) -> Result<Self, String> {
        let profile = data.join(format!("browser-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&profile).map_err(|e| e.to_string())?;
        let log = std::fs::File::create(profile.join("browser.log")).map_err(|e| e.to_string())?;
        let network_guard =
            std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let proxy = format!(
            "--proxy-server=http://{}",
            network_guard.local_addr().map_err(|e| e.to_string())?
        );
        let mut command = Command::new(executable()?);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        command
            .arg(proxy)
            .arg("--proxy-bypass-list=localhost;127.0.0.1;[::1]")
            .arg("--force-webrtc-ip-handling-policy=disable_non_proxied_udp");
        #[cfg(test)]
        if _test_fixture {
            command.arg("--no-sandbox");
        }
        let mut child = command
            .env("XDG_CONFIG_HOME", profile.join("config"))
            .env("XDG_CACHE_HOME", profile.join("cache"))
            .args([
                "--headless=new",
                "--remote-debugging-port=0",
                "--remote-debugging-address=127.0.0.1",
                "--disable-dev-shm-usage",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-sync",
                "--disable-extensions",
                "--disable-component-update",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let active = loop {
            if let Ok(s) = std::fs::read_to_string(profile.join("DevToolsActivePort")) {
                break s;
            }
            if child.try_wait().map_err(|e| e.to_string())?.is_some() || Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "Chromium no pudo iniciar; revisa {}",
                    profile.join("browser.log").display()
                ));
            }
            std::thread::sleep(Duration::from_millis(40));
        };
        let setup = (|| {
            let port = active
                .lines()
                .next()
                .ok_or("Puerto CDP ausente")?
                .parse::<u16>()
                .map_err(|e| e.to_string())?;
            let client = reqwest::blocking::Client::builder()
                .no_proxy()
                .timeout(Duration::from_secs(5))
                .build()
                .map_err(|e| e.to_string())?;
            let targets: Value = client
                .get(format!("http://127.0.0.1:{port}/json/list"))
                .send()
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?
                .json()
                .map_err(|e| e.to_string())?;
            let target = targets
                .as_array()
                .and_then(|a| a.iter().find(|t| t["type"] == "page"))
                .ok_or("Pestaña CDP ausente")?["id"]
                .as_str()
                .ok_or("ID de pestaña ausente")?
                .to_owned();
            let ws = targets
                .as_array()
                .and_then(|a| a.iter().find(|t| t["type"] == "page"))
                .and_then(|t| t["webSocketDebuggerUrl"].as_str())
                .ok_or("Pestaña CDP ausente")?;
            let (mut socket, _) = tungstenite::connect(ws).map_err(|e| e.to_string())?;
            if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
                stream
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .map_err(|e| e.to_string())?;
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .map_err(|e| e.to_string())?;
            }
            Ok::<_, String>((socket, format!("http://127.0.0.1:{port}"), target))
        })();
        let (socket, endpoint, target) = match setup {
            Ok(s) => s,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let mut browser = Self {
            child,
            profile,
            socket,
            next_id: 0,
            generation: uuid::Uuid::new_v4().to_string(),
            signature: Value::Null,
            endpoint,
            target,
            viewport: (1000, 700),
            _network_guard: network_guard,
        };
        browser.configure()?;
        Ok(browser)
    }
    fn configure(&mut self) -> Result<(), String> {
        self.call("Page.enable", json!({}))?;
        self.call("Page.addScriptToEvaluateOnNewDocument",json!({"source":"if(!window.__castorObserver){window.__castorRevision=0;window.__castorObserver=new MutationObserver(records=>{if(records.some(r=>!(r.type==='attributes'&&r.target.matches?.('input,textarea,[contenteditable]'))))window.__castorRevision++;});window.__castorObserver.observe(document,{subtree:true,childList:true,attributes:true,characterData:true});}"}))?;
        self.call("Runtime.enable", json!({}))?;
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":self.viewport.0,"height":self.viewport.1,"deviceScaleFactor":1,"mobile":false}),
        )?;
        self.call(
            "Fetch.enable",
            json!({"patterns":[{"urlPattern":"*","requestStage":"Request"}]}),
        )?;
        Ok(())
    }
    fn targets(&self) -> Result<Value, String> {
        reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?
            .get(format!("{}/json/list", self.endpoint))
            .send()
            .map_err(|e| e.to_string())?
            .json()
            .map_err(|e| e.to_string())
    }
    pub fn tabs(&self) -> Result<Value, String> {
        Ok(Value::Array(self.targets()?.as_array().ok_or("Lista de pestañas inválida")?.iter().filter(|t|t["type"]=="page").map(|t|json!({"id":t["id"],"title":t["title"],"url":t["url"],"active":t["id"].as_str()==Some(self.target.as_str())})).collect()))
    }
    fn connect_tab(&mut self, id: &str) -> Result<(), String> {
        let targets = self.targets()?;
        let target = targets
            .as_array()
            .and_then(|a| a.iter().find(|t| t["id"] == id && t["type"] == "page"))
            .ok_or("Pestaña desconocida")?;
        let ws = target["webSocketDebuggerUrl"]
            .as_str()
            .ok_or("Conexión de pestaña ausente")?;
        let (mut socket, _) = tungstenite::connect(ws).map_err(|e| e.to_string())?;
        if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .map_err(|e| e.to_string())?;
        }
        self.socket = socket;
        self.target = id.into();
        self.configure()?;
        self.call("Page.bringToFront", json!({}))?;
        self.generation = uuid::Uuid::new_v4().to_string();
        Ok(())
    }
    pub fn switch_tab(&mut self, id: &str) -> Result<Snapshot, String> {
        self.connect_tab(id)?;
        self.capture()
    }
    pub fn new_tab(&mut self, url: &str) -> Result<Snapshot, String> {
        validate_url(url)?;
        if self.tabs()?.as_array().is_some_and(|t| t.len() >= 5) {
            return Err("Máximo cinco pestañas por proyecto".into());
        }
        let target = self.call("Target.createTarget", json!({"url":"about:blank"}))?;
        let id = target["targetId"]
            .as_str()
            .ok_or("No se pudo crear la pestaña")?;
        // Set up interception while blank before navigating to the project.
        self.connect_tab(id)?;
        self.navigate(url)
    }
    pub fn close_tab(&mut self, id: &str) -> Result<Snapshot, String> {
        let tabs = self.tabs()?;
        let tabs = tabs.as_array().ok_or("Lista inválida")?;
        if tabs.len() <= 1 {
            return Err("Conserva al menos una pestaña abierta".into());
        }
        if !tabs.iter().any(|t| t["id"] == id) {
            return Err("Pestaña desconocida".into());
        }
        let next = tabs
            .iter()
            .find(|t| t["id"] != id)
            .and_then(|t| t["id"].as_str())
            .ok_or("Pestaña alternativa ausente")?
            .to_owned();
        reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?
            .get(format!("{}/json/close/{id}", self.endpoint))
            .send()
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?;
        if self.target == id {
            self.switch_tab(&next)
        } else {
            self.capture()
        }
    }
    pub fn go(&mut self, delta: i64) -> Result<Snapshot, String> {
        let history = self.call("Page.getNavigationHistory", json!({}))?;
        let index = history["currentIndex"].as_i64().unwrap_or(0) + delta;
        let entry = history["entries"]
            .as_array()
            .and_then(|a| {
                if index >= 0 {
                    a.get(index as usize)
                } else {
                    None
                }
            })
            .ok_or("No hay más historial")?;
        validate_url(entry["url"].as_str().ok_or("URL de historial ausente")?)?;
        self.call(
            "Page.navigateToHistoryEntry",
            json!({"entryId":entry["id"]}),
        )?;
        self.generation = uuid::Uuid::new_v4().to_string();
        self.capture()
    }
    fn send(&mut self, method: &str, params: Value) -> Result<u64, String> {
        self.next_id += 1;
        self.socket
            .send(Message::Text(
                json!({"id":self.next_id,"method":method,"params":params})
                    .to_string()
                    .into(),
            ))
            .map_err(|e| e.to_string())?;
        Ok(self.next_id)
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params)?;
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if Instant::now() > deadline {
                return Err(format!("Tiempo agotado en {method}"));
            }
            let message = self.socket.read().map_err(|e| e.to_string())?;
            let Message::Text(text) = message else {
                continue;
            };
            if text.len() > 24 * 1024 * 1024 {
                return Err("Respuesta del navegador demasiado grande".into());
            }
            let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if value["method"] == "Fetch.requestPaused" {
                let p = &value["params"];
                let raw = p["request"]["url"].as_str().unwrap_or("");
                let allowed = raw.starts_with("data:")
                    || raw.starts_with("blob:")
                    || validate_url(raw).is_ok();
                let params = if allowed {
                    json!({"requestId":p["requestId"]})
                } else {
                    json!({"requestId":p["requestId"],"errorReason":"BlockedByClient"})
                };
                self.send(
                    if allowed {
                        "Fetch.continueRequest"
                    } else {
                        "Fetch.failRequest"
                    },
                    params,
                )?;
            }
            if value["id"].as_u64() == Some(id) {
                if !value["error"].is_null() {
                    return Err(value["error"].to_string());
                }
                return Ok(value["result"].clone());
            }
        }
    }
    fn evaluate(&mut self, expression: String) -> Result<Value, String> {
        let r=self.call("Runtime.evaluate",json!({"expression":expression,"returnByValue":true,"awaitPromise":true,"timeout":5000}))?;
        if !r["exceptionDetails"].is_null() {
            return Err("La inspección no pudo completarse en la página actual".into());
        }
        Ok(r["result"]["value"].clone())
    }
    pub fn navigate(&mut self, url: &str) -> Result<Snapshot, String> {
        validate_url(url)?;
        self.generation = uuid::Uuid::new_v4().to_string();
        let result = self.call("Page.navigate", json!({"url":url}))?;
        if let Some(e) = result["errorText"].as_str() {
            return Err(e.into());
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = self.evaluate("document.readyState".into())?;
            if state == "complete" || Instant::now() > deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        self.capture()
    }
    pub fn inspect(&mut self, point: Value) -> Result<Value, String> {
        if point.to_string().len() > 4000 {
            return Err("Selector demasiado largo".into());
        }
        let script = include_str!("scripts/inspect.js")
            .trim()
            .trim_end_matches(';');
        let expression = format!("({script})({point})");
        let result = self.evaluate(expression)?;
        if result.is_null() {
            return Err("No se puede inspeccionar este elemento o contiene campos privados".into());
        }
        Ok(result)
    }
    pub fn capture(&mut self) -> Result<Snapshot, String> {
        let meta = self.evaluate(
            "({url:location.href,title:document.title,width:innerWidth,height:innerHeight,scroll_x:scrollX,scroll_y:scrollY,revision:window.__castorRevision||0})".into(),
        )?;
        self.signature = meta.clone();
        validate_url(meta["url"].as_str().ok_or("Página todavía no disponible")?)?;
        // Mask private controls for the capture and restore exactly their previous inline styles.
        self.evaluate("(()=>{window.__castorMasks=[...document.querySelectorAll('input,textarea,[contenteditable]')].map(e=>[e,e.getAttribute('style')]);for(const [e] of window.__castorMasks)e.style.setProperty('visibility','hidden','important');return true;})()".into())?;
        let capture = self.call(
            "Page.captureScreenshot",
            json!({"format":"png","captureBeyondViewport":false}),
        );
        let restore=self.evaluate("(()=>{for(const [e,s] of window.__castorMasks||[])s===null?e.removeAttribute('style'):e.setAttribute('style',s);delete window.__castorMasks;return true;})()".into());
        let image = capture?;
        restore?;
        let screenshot = image["data"].as_str().ok_or("Captura vacía")?.to_owned();
        Ok(Snapshot {
            session_id: self.generation.clone(),
            url: meta["url"].as_str().unwrap_or("").into(),
            title: meta["title"]
                .as_str()
                .unwrap_or("")
                .chars()
                .take(300)
                .collect(),
            width: meta["width"].as_f64().unwrap_or(1000.) as f32,
            height: meta["height"].as_f64().unwrap_or(700.) as f32,
            elements: vec![],
            paint: vec![],
            capabilities: vec![
                "cdp".into(),
                "javascript".into(),
                "computed-css".into(),
                "png-capture".into(),
            ],
            screenshot: Some(screenshot),
            scroll_x: meta["scroll_x"].as_f64().unwrap_or(0.) as f32,
            scroll_y: meta["scroll_y"].as_f64().unwrap_or(0.) as f32,
            region: None,
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<Snapshot, String> {
        if !(320..=2560).contains(&width) || !(240..=1440).contains(&height) {
            return Err("Viewport fuera de límites".into());
        }
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":1,"mobile":false}),
        )?;
        self.viewport = (width, height);
        self.capture()
    }
    pub fn capture_element(&mut self, selector: &str) -> Result<Snapshot, String> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let element = self.select(json!({"selector":selector}))?;
        let mut snap = self.capture()?;
        let bytes = STANDARD
            .decode(snap.screenshot.as_ref().ok_or("Captura ausente")?)
            .map_err(|e| e.to_string())?;
        let image = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
        let x = element.rect.x.max(0.).floor() as u32;
        let y = element.rect.y.max(0.).floor() as u32;
        let right = (element.rect.x + element.rect.width)
            .max(0.)
            .ceil()
            .min(image.width() as f32) as u32;
        let bottom = (element.rect.y + element.rect.height)
            .max(0.)
            .ceil()
            .min(image.height() as f32) as u32;
        if x >= right || y >= bottom {
            return Err("El elemento está fuera del viewport".into());
        }
        let crop = image.crop_imm(x, y, right - x, bottom - y);
        let mut output = std::io::Cursor::new(Vec::new());
        crop.write_to(&mut output, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        snap.screenshot = Some(STANDARD.encode(output.into_inner()));
        snap.width = (right - x) as f32;
        snap.height = (bottom - y) as f32;
        snap.region = Some(crate::inspection::Rect {
            x: x as f32,
            y: y as f32,
            width: snap.width,
            height: snap.height,
        });
        Ok(snap)
    }
    pub fn poll(&mut self) -> Result<Option<Snapshot>, String> {
        let meta=self.evaluate("({url:location.href,title:document.title,width:innerWidth,height:innerHeight,scroll_x:scrollX,scroll_y:scrollY,revision:window.__castorRevision||0})".into())?;
        if meta == self.signature {
            return Ok(None);
        }
        self.capture().map(Some)
    }
    pub fn input(&mut self, kind: &str, data: Value) -> Result<Snapshot, String> {
        match kind {
            "click" => {
                let x = data["x"].as_f64().ok_or("Coordenada inválida")?;
                let y = data["y"].as_f64().ok_or("Coordenada inválida")?;
                for t in ["mousePressed", "mouseReleased"] {
                    self.call(
                        "Input.dispatchMouseEvent",
                        json!({"type":t,"x":x,"y":y,"button":"left","clickCount":1}),
                    )?;
                }
            }
            "key" => {
                let key = data["key"].as_str().ok_or("Tecla requerida")?;
                let code = match key {
                    "Backspace" => 8,
                    "Tab" => 9,
                    "Enter" => 13,
                    "Escape" => 27,
                    "ArrowLeft" => 37,
                    "ArrowUp" => 38,
                    "ArrowRight" => 39,
                    "ArrowDown" => 40,
                    "Delete" => 46,
                    _ => return Err("Tecla no admitida".into()),
                };
                for kind in ["keyDown", "keyUp"] {
                    self.call(
                        "Input.dispatchKeyEvent",
                        json!({"type":kind,"key":key,"windowsVirtualKeyCode":code}),
                    )?;
                }
            }
            "text" => {
                let text = data["text"].as_str().ok_or("Texto requerido")?;
                if text.len() > 4000 {
                    return Err("Texto demasiado largo".into());
                }
                self.call("Input.insertText", json!({"text":text}))?;
            }
            "scroll" => {
                let dy = data["delta"].as_f64().unwrap_or(400.).clamp(-2000., 2000.);
                self.call(
                    "Input.dispatchMouseEvent",
                    json!({"type":"mouseWheel","x":data["x"].as_f64().unwrap_or(self.viewport.0 as f64/2.).clamp(0.,self.viewport.0 as f64-1.),"y":data["y"].as_f64().unwrap_or(self.viewport.1 as f64/2.).clamp(0.,self.viewport.1 as f64-1.),"deltaX":0,"deltaY":dy}),
                )?;
            }
            _ => return Err("Interacción no admitida".into()),
        }
        self.capture()
    }
    pub fn select(&mut self, point: Value) -> Result<Element, String> {
        let value = self.inspect(point)?;
        serde_json::from_value(value["element"].clone()).map_err(|e| e.to_string())
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.send("Browser.close", json!({}));
        let deadline = Instant::now() + Duration::from_millis(500);
        while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        if self.child.try_wait().ok().flatten().is_none() {
            #[cfg(unix)]
            {
                let _ = Command::new("kill")
                    .args(["-KILL", "--", &format!("-{}", self.child.id())])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            #[cfg(windows)]
            {
                let _ = Command::new("taskkill")
                    .args(["/PID", &self.child.id().to_string(), "/T", "/F"])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires local Chromium. Uses a controlled fixture inside an isolated test container."]
    fn real_dynamic_dom_css_screenshot_and_input() {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", server.local_addr().unwrap());
        server.set_nonblocking(true).unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread_stop = stop.clone();
        let worker = std::thread::spawn(move || {
            while !thread_stop.load(std::sync::atomic::Ordering::SeqCst) {
                let Ok((mut stream, _)) = server.accept() else {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                };
                stream
                    .set_read_timeout(Some(Duration::from_millis(500)))
                    .unwrap();
                let mut buf = [0; 4096];
                let _ = stream.read(&mut buf);
                let html = "<html><style>button{padding:20px;color:rgb(255,0,0)}</style><body><button id='save' onclick=\"this.textContent='Saved'\">Save</button><input value='PRIVATE'><div style='display:none'><span>HIDDEN_PRIVATE</span></div><script>document.querySelector('button').dataset.testid='dynamic-button'</script></body></html>";
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    html.len(),
                    html
                );
            }
        });
        let dir = tempfile::tempdir().unwrap();
        // The production launcher always retains Chromium's sandbox. This fixture-only
        // switch is compiled exclusively into unit tests for containerized CI.
        let mut b = Browser::launch_inner(dir.path(), true).unwrap();
        let page = b.navigate(&url).unwrap();
        assert!(page.screenshot.as_ref().unwrap().len() > 100);
        let data = b.inspect(json!({"selector":"#save"})).unwrap();
        assert_eq!(data["element"]["computed"]["padding"], "20px");
        assert_eq!(
            data["element"]["attributes"]["data-testid"],
            "dynamic-button"
        );
        assert!(!data.to_string().contains("PRIVATE"));
        let body = b.inspect(json!({"selector":"body"})).unwrap().to_string();
        assert!(!body.contains("PRIVATE"));
        let e: Element = serde_json::from_value(data["element"].clone()).unwrap();
        b.input("click", json!({"x":e.rect.x+5.,"y":e.rect.y+5.}))
            .unwrap();
        assert_eq!(
            b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
            "Saved"
        );
        assert!(b.poll().unwrap().is_none());
        let cropped = b.capture_element("#save").unwrap();
        assert!(cropped.region.is_some());
        assert!(cropped.width < page.width);
        assert!(cropped.height < page.height);
        let mobile = b.resize(390, 844).unwrap();
        assert_eq!(mobile.width, 390.);
        assert_eq!(mobile.height, 844.);
        let original = b.target.clone();
        let next_tab = b.new_tab(&format!("{url}second")).unwrap();
        assert_eq!(next_tab.width, 390.);
        assert_eq!(next_tab.height, 844.);
        assert_eq!(b.tabs().unwrap().as_array().unwrap().len(), 2);
        assert_eq!(
            b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
            "Save"
        );
        let restored = b.switch_tab(&original).unwrap();
        assert_eq!(restored.width, 390.);
        assert_eq!(
            b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
            "Saved"
        );
        b.navigate(&url).unwrap();
        let revision = b
            .evaluate("window.__castorRevision".into())
            .unwrap()
            .as_u64()
            .unwrap();
        b.evaluate("document.querySelector('#save').textContent='Updated';true".into())
            .unwrap();
        assert!(b.poll().unwrap().is_some());
        assert_eq!(
            b.evaluate("window.__castorRevision".into())
                .unwrap()
                .as_u64()
                .unwrap(),
            revision + 1
        );
        let other = b
            .tabs()
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] != original)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        b.close_tab(&other).unwrap();
        assert_eq!(b.tabs().unwrap().as_array().unwrap().len(), 1);
        assert!(b.navigate("https://example.org/").is_err());
        drop(b);
        stop.store(true, std::sync::atomic::Ordering::SeqCst);
        worker.join().unwrap();
    }
    #[cfg(unix)]
    #[test]
    #[ignore = "Requires Bun, installed frontend dependencies and local Chromium"]
    fn real_svelte_source_edit_updates_dom_css_and_pixels_via_hmr() {
        use crate::development::DevServer;
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        std::fs::create_dir(root.join("src")).unwrap();
        let dependencies = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../prototipo/node_modules")
            .canonicalize()
            .unwrap();
        std::os::unix::fs::symlink(dependencies, root.join("node_modules")).unwrap();
        let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        std::fs::write(root.join("package.json"),json!({"type":"module","scripts":{"dev":format!("bun --bun vite --host 127.0.0.1 --port {port} --strictPort")}}).to_string()).unwrap();
        std::fs::write(root.join("vite.config.ts"),"import {defineConfig} from 'vite';import {svelte} from '@sveltejs/vite-plugin-svelte';export default defineConfig({plugins:[svelte()]});").unwrap();
        std::fs::write(root.join("index.html"),"<html><body><div id='app'></div><script type='module' src='/src/main.ts'></script></body></html>").unwrap();
        std::fs::write(root.join("src/main.ts"),"import {mount} from 'svelte';import App from './App.svelte';mount(App,{target:document.querySelector('#app')!});").unwrap();
        let source = root.join("src/App.svelte");
        std::fs::write(
            &source,
            "<button id='target' style='padding:12px'>Before</button>",
        )
        .unwrap();
        let mut server = DevServer::start(root, &root.join("vite.log")).unwrap();
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(Duration::from_millis(500))
            .build()
            .unwrap();
        let url = format!("http://127.0.0.1:{port}/");
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if client.get(&url).send().is_ok() {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Vite failed: {}",
                std::fs::read_to_string(root.join("vite.log")).unwrap_or_default()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        let mut browser = Browser::launch_inner(root, true).unwrap();
        let before = browser.navigate(&url).unwrap();
        assert_eq!(
            browser.inspect(json!({"selector":"#target"})).unwrap()["element"]["text"],
            "Before"
        );
        std::fs::write(
            &source,
            "<button id='target' style='padding:24px'>After real source edit</button>",
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let element = browser.inspect(json!({"selector":"#target"})).unwrap();
            if element["element"]["text"] == "After real source edit" {
                assert_eq!(element["element"]["computed"]["padding"], "24px");
                break;
            }
            assert!(
                Instant::now() < deadline,
                "Svelte HMR did not update the document"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        let after = browser
            .poll()
            .unwrap()
            .expect("Source edit should invalidate preview");
        assert_ne!(before.screenshot, after.screenshot);
        assert_eq!(
            std::fs::read_to_string(source).unwrap(),
            "<button id='target' style='padding:24px'>After real source edit</button>"
        );
        drop(browser);
        server.stop().unwrap();
    }
}
