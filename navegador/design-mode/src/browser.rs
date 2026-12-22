//! CDP adapter for dynamic projects; Lodge's static adapter remains available.
use crate::{
    inspection::{Element, Snapshot},
    policy::LocalProject,
};
use quimera_browser_core::network::{PolicyDecision, RequestContext, RequestPolicy, ResourceType};
use serde_json::{Value, json};
use std::{
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};
use url::Url;

#[derive(Default)]
pub struct NavigationControl {
    active: AtomicBool,
    cancelled: AtomicBool,
}
impl NavigationControl {
    pub fn begin(&self) {
        self.cancelled.store(false, Ordering::SeqCst);
        self.active.store(true, Ordering::SeqCst);
    }
    pub fn end(&self) {
        self.active.store(false, Ordering::SeqCst);
        self.cancelled.store(false, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
    pub fn cancel(&self) {
        if self.active.load(Ordering::SeqCst) {
            self.cancelled.store(true, Ordering::SeqCst);
        }
    }
}

pub struct Browser {
    pub navigation: Arc<NavigationControl>,
    internet: bool,
    navigation_revision: u64,
    main_frame: String,
    child: crate::process_group::ProcessGroup,
    profile: PathBuf,
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    pub generation: String,
    signature: Value,
    endpoint: String,
    target: String,
    viewport: (u32, u32),
    /// Píxeles reales por punto de la pantalla donde se ve la página. Pedir más solo la hace lenta.
    scale: u32,
    /// Imágenes en continuo mientras la persona se desplaza.
    moving: bool,
    last_frame: Option<String>,
    pub protections: crate::protections::Protections,
    source_url: String,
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
pub fn validate_internet_url(raw: &str) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Introduce una dirección HTTP(S) sin credenciales".into());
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
    names.extend([
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        "/Applications/Arc.app/Contents/MacOS/Arc",
    ]);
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
/// Scripts de la página, iguales para cualquier motor que la muestre.
pub const INSPECT: &str = include_str!("scripts/inspect.js");
pub const PREVIEW: &str = include_str!("scripts/previa.js");
/// Oculta los campos privados en toda imagen de la página; `UNMASK` los deja como estaban.
pub const MASK: &str = "(()=>{window.__quimeraMasks=[...document.querySelectorAll('input,textarea,[contenteditable]')].map(e=>[e,e.getAttribute('style')]);for(const [e] of window.__quimeraMasks)e.style.setProperty('visibility','hidden','important');return true;})()";
pub const UNMASK: &str = "(()=>{for(const [e,s] of window.__quimeraMasks||[])s===null?e.removeAttribute('style'):e.setAttribute('style',s);delete window.__quimeraMasks;return true;})()";

impl Browser {
    pub fn launch(data: &Path) -> Result<Self, String> {
        Self::launch_inner(data, false)
    }
    pub fn launch_internet(data: &Path) -> Result<Self, String> {
        Self::launch_scoped(data, false, true)
    }
    fn launch_inner(data: &Path, test_fixture: bool) -> Result<Self, String> {
        Self::launch_scoped(data, test_fixture, false)
    }
    fn validate(&self, raw: &str) -> Result<Url, String> {
        if self.internet {
            validate_internet_url(raw)
        } else {
            validate_url(raw)
        }
    }
    fn launch_scoped(data: &Path, _test_fixture: bool, internet: bool) -> Result<Self, String> {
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
        if !internet {
            command
                .arg(proxy)
                .arg("--proxy-bypass-list=localhost;127.0.0.1;[::1]")
                .arg("--force-webrtc-ip-handling-policy=disable_non_proxied_udp");
        }
        #[cfg(test)]
        if _test_fixture {
            command.arg("--no-sandbox");
        }
        command
            .env("XDG_CONFIG_HOME", profile.join("config"))
            .env("XDG_CACHE_HOME", profile.join("cache"))
            .args([
                "--headless=new",
                "--remote-debugging-port=0",
                "--remote-debugging-address=127.0.0.1",
                "--disable-dev-shm-usage",
                "--no-first-run",
                "--no-default-browser-check",
                "--use-mock-keychain",
                "--password-store=basic",
                "--disable-background-networking",
                "--disable-sync",
                "--disable-extensions",
                "--disable-component-update",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log);
        let mut child = crate::process_group::ProcessGroup::spawn(&mut command)
            .map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let active = loop {
            if let Ok(s) = std::fs::read_to_string(profile.join("DevToolsActivePort")) {
                break s;
            }
            if child.exited().map_err(|e| e.to_string())? || Instant::now() > deadline {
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
            // El puerto puede responder un instante antes de que exista la primera pestaña.
            let page = loop {
                let targets: Value = client
                    .get(format!("http://127.0.0.1:{port}/json/list"))
                    .send()
                    .map_err(|e| e.to_string())?
                    .error_for_status()
                    .map_err(|e| e.to_string())?
                    .json()
                    .map_err(|e| e.to_string())?;
                let page = targets
                    .as_array()
                    .and_then(|a| a.iter().find(|t| t["type"] == "page"))
                    .cloned();
                match page {
                    Some(page) => break page,
                    None if Instant::now() > deadline => return Err("Pestaña CDP ausente".to_owned()),
                    None => std::thread::sleep(Duration::from_millis(40)),
                }
            };
            let target = page["id"].as_str().ok_or("ID de pestaña ausente")?.to_owned();
            let ws = page["webSocketDebuggerUrl"].as_str().ok_or("Pestaña CDP ausente")?;
            let (mut socket, _) = tungstenite::connect(ws).map_err(|e| e.to_string())?;
            if let MaybeTlsStream::Plain(stream) = socket.get_mut() {
                stream
                    .set_read_timeout(Some(Duration::from_millis(40)))
                    .map_err(|e| e.to_string())?;
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .map_err(|e| e.to_string())?;
            }
            Ok::<_, String>((socket, format!("http://127.0.0.1:{port}"), target))
        })();
        let (socket, endpoint, target) = setup?;
        let mut browser = Self {
            navigation: Arc::default(),
            internet,
            navigation_revision: 0,
            main_frame: String::new(),
            child,
            profile,
            socket,
            next_id: 0,
            generation: uuid::Uuid::new_v4().to_string(),
            signature: Value::Null,
            endpoint,
            target,
            viewport: (1000, 700),
            scale: 1,
            moving: false,
            last_frame: None,
            protections: crate::protections::Protections::default(),
            source_url: "http://localhost/".into(),
            _network_guard: network_guard,
        };
        browser.configure()?;
        Ok(browser)
    }
    fn configure(&mut self) -> Result<(), String> {
        self.call("Page.enable", json!({}))?;
        self.call("Page.addScriptToEvaluateOnNewDocument",json!({"source":"if(!window.__quimeraObserver){window.__quimeraRevision=0;window.__quimeraObserver=new MutationObserver(records=>{if(records.some(r=>!(r.type==='attributes'&&r.target.matches?.('input,textarea,[contenteditable]'))))window.__quimeraRevision++;});window.__quimeraObserver.observe(document,{subtree:true,childList:true,attributes:true,characterData:true});}"}))?;
        self.call("Runtime.enable", json!({}))?;
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":self.viewport.0,"height":self.viewport.1,"deviceScaleFactor":self.scale,"mobile":false}),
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
                .set_read_timeout(Some(Duration::from_millis(40)))
                .map_err(|e| e.to_string())?;
        }
        self.socket = socket;
        self.moving = false;
        self.last_frame = None;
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
        self.validate(url)?;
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
        self.with_navigation(|browser| browser.go_inner(delta))
    }
    fn go_inner(&mut self, delta: i64) -> Result<Snapshot, String> {
        let revision = self.prepare_navigation()?;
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
        self.validate(entry["url"].as_str().ok_or("URL de historial ausente")?)?;
        self.call(
            "Page.navigateToHistoryEntry",
            json!({"entryId":entry["id"]}),
        )?;
        self.wait_for_navigation(revision)?;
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
            if self.navigation.cancelled.load(Ordering::SeqCst) {
                return Err("Navegación cancelada".into());
            }
            let message = match self.socket.read() {
                Ok(message) => message,
                Err(tungstenite::Error::Io(e))
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) =>
                {
                    continue;
                }
                Err(e) => return Err(e.to_string()),
            };
            let Message::Text(text) = message else {
                continue;
            };
            if text.len() > 24 * 1024 * 1024 {
                return Err("Respuesta del navegador demasiado grande".into());
            }
            let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            self.handle_event(&value)?;
            if value["id"].as_u64() == Some(id) {
                if !value["error"].is_null() {
                    return Err(value["error"].to_string());
                }
                return Ok(value["result"].clone());
            }
        }
    }
    /// Avisos del navegador: navegación, permisos de red e imágenes en continuo.
    fn handle_event(&mut self, value: &Value) -> Result<(), String> {
        if (value["method"] == "Page.frameNavigated"
            && value["params"]["frame"]["parentId"].is_null())
            || (value["method"] == "Page.navigatedWithinDocument"
                && value["params"]["frameId"] == self.main_frame)
        {
            self.navigation_revision += 1;
            if let Some(url) = value["params"]["frame"]["url"]
                .as_str()
                .or_else(|| value["params"]["url"].as_str())
                .filter(|url| self.validate(url).is_ok())
            {
                self.source_url = url.into();
            }
        }
        if value["method"] == "Fetch.requestPaused" {
            let p = &value["params"];
            let raw = p["request"]["url"].as_str().unwrap_or("");
            let policy_allowed = raw.starts_with("data:")
                || raw.starts_with("blob:")
                || self.validate(raw).is_ok();
            let allowed = self.protections.allows(
                raw,
                &self.source_url,
                p["resourceType"].as_str().unwrap_or("Other"),
                policy_allowed,
            );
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
        self.keep_frame(value)
    }
    fn evaluate(&mut self, expression: String) -> Result<Value, String> {
        let r=self.call("Runtime.evaluate",json!({"expression":expression,"returnByValue":true,"awaitPromise":true,"timeout":5000}))?;
        if !r["exceptionDetails"].is_null() {
            return Err("La inspección no pudo completarse en la página actual".into());
        }
        Ok(r["result"]["value"].clone())
    }
    fn with_navigation(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<Snapshot, String>,
    ) -> Result<Snapshot, String> {
        self.navigation.cancelled.store(false, Ordering::SeqCst);
        self.navigation.active.store(true, Ordering::SeqCst);
        let result = operation(self);
        self.navigation.active.store(false, Ordering::SeqCst);
        self.navigation.cancelled.store(false, Ordering::SeqCst);
        if result.is_err() {
            // CDP responses carry unique IDs, so an interrupted reply can be skipped safely.
            let _ = self.call("Page.stopLoading", json!({}));
        }
        result
    }
    fn prepare_navigation(&mut self) -> Result<u64, String> {
        let tree = self.call("Page.getFrameTree", json!({}))?;
        self.main_frame = tree["frameTree"]["frame"]["id"]
            .as_str()
            .ok_or("Marco principal ausente")?
            .to_owned();
        Ok(self.navigation_revision)
    }
    fn wait_for_navigation(&mut self, revision: u64) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let state = self.evaluate("document.readyState".into())?;
            if self.navigation_revision != revision && state == "complete" {
                return Ok(());
            }
            if Instant::now() > deadline {
                return Err("Tiempo agotado al cargar la página".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
    pub fn navigate(&mut self, url: &str) -> Result<Snapshot, String> {
        self.validate(url)?;
        self.source_url = url.into();
        self.with_navigation(|browser| {
            let revision = browser.prepare_navigation()?;
            browser.generation = uuid::Uuid::new_v4().to_string();
            let result = browser.call("Page.navigate", json!({"url":url}))?;
            if let Some(e) = result["errorText"].as_str() {
                return Err(e.into());
            }
            browser.wait_for_navigation(revision)?;
            browser.capture()
        })
    }
    pub fn inspect(&mut self, point: Value) -> Result<Value, String> {
        if point.to_string().len() > 4000 {
            return Err("Selector demasiado largo".into());
        }
        self.stop_moving()?;
        let script = INSPECT
            .trim()
            .trim_end_matches(';');
        let expression = format!("({script})({point})");
        let result = self.evaluate(expression)?;
        if result.is_null() {
            return Err("No se puede inspeccionar este elemento o contiene campos privados".into());
        }
        Ok(result)
    }
    /// Muestra un cambio en la página abierta sin tocar archivos. Sin datos, quita la muestra.
    pub fn preview_edit(&mut self, edit: Value) -> Result<(Value, Snapshot), String> {
        if edit.to_string().len() > 20_000 {
            return Err("El cambio es demasiado largo".into());
        }
        let script = PREVIEW.trim().trim_end_matches(';');
        let result = self.evaluate(format!("({script})({edit})"))?;
        if result.is_null() {
            return Err("Ese elemento ya no está en la página".into());
        }
        Ok((result, self.capture()?))
    }
    /// Guarda la última imagen en continuo y la confirma; sin confirmar, el navegador deja de mandarlas.
    fn keep_frame(&mut self, value: &Value) -> Result<(), String> {
        if value["method"] != "Page.screencastFrame" {
            return Ok(());
        }
        let params = &value["params"];
        self.send("Page.screencastFrameAck", json!({"sessionId":params["sessionId"]}))?;
        if self.moving {
            self.last_frame = params["data"].as_str().map(str::to_owned);
        }
        Ok(())
    }
    /// Mueve la página y devuelve la imagen más reciente (JPEG), o nada si la página no se movió.
    /// Una foto completa por movimiento tarda diez veces más; la nítida se toma al detenerse.
    pub fn scroll(&mut self, data: &Value) -> Result<Option<String>, String> {
        if !self.moving {
            self.evaluate(MASK.into())?;
            self.moving = true;
            self.last_frame = None;
            let (width, height) = self.viewport;
            if let Err(error) = self.call(
                "Page.startScreencast",
                json!({"format":"jpeg","quality":75,"maxWidth":width,"maxHeight":height,"everyNthFrame":1}),
            ) {
                self.stop_moving()?;
                return Err(error);
            }
        }
        self.wheel(data)?;
        let deadline = Instant::now() + Duration::from_millis(60);
        while self.last_frame.is_none() && Instant::now() < deadline {
            match self.socket.read() {
                Ok(Message::Text(text)) => {
                    let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
                    self.handle_event(&value)?;
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(e))
                    if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(self.last_frame.take())
    }
    fn stop_moving(&mut self) -> Result<(), String> {
        if !self.moving {
            return Ok(());
        }
        self.moving = false;
        self.last_frame = None;
        let stopped = self.call("Page.stopScreencast", json!({}));
        self.evaluate(UNMASK.into())?;
        stopped.map(|_| ())
    }
    fn wheel(&mut self, data: &Value) -> Result<(), String> {
        let dy = data["delta"].as_f64().unwrap_or(400.).clamp(-2000., 2000.);
        self.call(
            "Input.dispatchMouseEvent",
            json!({"type":"mouseWheel","x":data["x"].as_f64().unwrap_or(self.viewport.0 as f64/2.).clamp(0.,self.viewport.0 as f64-1.),"y":data["y"].as_f64().unwrap_or(self.viewport.1 as f64/2.).clamp(0.,self.viewport.1 as f64-1.),"deltaX":0,"deltaY":dy}),
        )?;
        Ok(())
    }
    pub fn capture(&mut self) -> Result<Snapshot, String> {
        self.stop_moving()?;
        let meta = self.evaluate(
            "({url:location.href,title:document.title,width:innerWidth,height:innerHeight,scroll_x:scrollX,scroll_y:scrollY,revision:window.__quimeraRevision||0})".into(),
        )?;
        self.signature = meta.clone();
        self.validate(meta["url"].as_str().ok_or("Página todavía no disponible")?)?;
        self.source_url = meta["url"].as_str().unwrap_or("http://localhost/").into();
        // Mask private controls for the capture and restore exactly their previous inline styles.
        self.evaluate(MASK.into())?;
        let capture = self.call(
            "Page.captureScreenshot",
            json!({"format":"png","captureBeyondViewport":false}),
        );
        let restore = self.evaluate(UNMASK.into());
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
    /// Vale para las fotos que siguen; se aplica junto con el tamaño en `resize`.
    pub fn set_scale(&mut self, ratio: f64) {
        self.scale = if ratio > 1.25 { 2 } else { 1 };
    }
    pub fn resize(&mut self, width: u32, height: u32) -> Result<Snapshot, String> {
        if !(320..=2560).contains(&width) || !(240..=1440).contains(&height) {
            return Err("Viewport fuera de límites".into());
        }
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":width,"height":height,"deviceScaleFactor":self.scale,"mobile":false}),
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
            .min(snap.width) as u32;
        let bottom = (element.rect.y + element.rect.height)
            .max(0.)
            .ceil()
            .min(snap.height) as u32;
        if x >= right || y >= bottom {
            return Err("El elemento está fuera del viewport".into());
        }
        let scale = self.scale;
        let crop = image.crop_imm(x * scale, y * scale, (right - x) * scale, (bottom - y) * scale);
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
        let meta=self.evaluate("({url:location.href,title:document.title,width:innerWidth,height:innerHeight,scroll_x:scrollX,scroll_y:scrollY,revision:window.__quimeraRevision||0})".into())?;
        if meta == self.signature {
            return Ok(None);
        }
        self.capture().map(Some)
    }
    pub fn input(&mut self, kind: &str, data: Value) -> Result<Snapshot, String> {
        self.stop_moving()?;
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
                self.wheel(&data)?;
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
        let _ = self.child.close();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

#[cfg(test)]
mod tests;
