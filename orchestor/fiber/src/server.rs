use crate::backend::{BackendError, EventoMision, FiberBackend, MockFiberBackend};
use crate::real_backend::RealFiberBackend;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

pub const DEFAULT_SERVER_LISTEN: &str = "127.0.0.1:3000";
pub const DEFAULT_CASTOR_URL: &str = "http://127.0.0.1:8080";

#[derive(Clone, Debug)]
pub struct ServerConfig {
    pub listen: String,
    pub ui_dir: PathBuf,
    pub auth_token: Option<String>,
    pub allowed_emails: Vec<String>,
    pub allow_anonymous: bool,
    pub castor_url: String,
    pub data_dir: PathBuf,
    pub ollama_url: Option<String>,
    pub use_mock_backend: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen: DEFAULT_SERVER_LISTEN.to_string(),
            ui_dir: default_ui_dir(),
            auth_token: None,
            allowed_emails: Vec::new(),
            allow_anonymous: false,
            castor_url: DEFAULT_CASTOR_URL.to_string(),
            data_dir: default_server_data_dir(),
            ollama_url: None,
            use_mock_backend: false,
        }
    }
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let listen = std::env::var("WEIR_LISTEN").unwrap_or_else(|_| {
            let host = std::env::var("WEIR_HOST").unwrap_or_else(|_| "127.0.0.1".into());
            let port = std::env::var("WEIR_PORT").unwrap_or_else(|_| "3000".into());
            format!("{host}:{port}")
        });

        let ui_dir = std::env::var("WEIR_UI_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| default_ui_dir());

        let allow_anonymous = std::env::var("WEIR_ALLOW_ANONYMOUS")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        let auth_token = std::env::var("WEIR_AUTH_TOKEN")
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .or_else(|| {
                if allow_anonymous {
                    None
                } else {
                    let token = generate_random_token();
                    eprintln!("============================================================");
                    eprintln!("  [WEIR AUTH] No se configuró WEIR_AUTH_TOKEN.");
                    eprintln!("  Token de acceso generado automáticamente:");
                    eprintln!("  {token}");
                    eprintln!("============================================================");
                    Some(token)
                }
            });

        let allowed_emails = std::env::var("WEIR_ALLOWED_EMAILS")
            .or_else(|_| std::env::var("WEIR_CLOUDFLARE_ACCESS_EMAIL"))
            .ok()
            .map(|s| {
                s.split(',')
                    .map(|e| e.trim().to_lowercase())
                    .filter(|e| !e.is_empty())
                    .collect()
            })
            .unwrap_or_default();

        let castor_url =
            std::env::var("CASTOR_URL").unwrap_or_else(|_| DEFAULT_CASTOR_URL.to_string());

        let data_dir = std::env::var("WEIR_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| default_server_data_dir());

        let ollama_url = std::env::var("OLLAMA_URL")
            .ok()
            .map(|u| u.trim().to_string())
            .filter(|u| !u.is_empty());

        let use_mock_backend = std::env::var("WEIR_USE_MOCK_BACKEND")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        Self {
            listen,
            ui_dir,
            auth_token,
            allowed_emails,
            allow_anonymous,
            castor_url,
            data_dir,
            ollama_url,
            use_mock_backend,
        }
    }
}

pub fn default_server_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("WEIR_DATA_DIR") {
        return PathBuf::from(dir);
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(&home).join(".data/weir");
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("/var/lib/weir")
}

pub fn default_ui_dir() -> PathBuf {
    let candidates = [
        "desktop/ui/dist",
        "orchestor/desktop/ui/dist",
        "../desktop/ui/dist",
        "../../desktop/ui/dist",
        "../../../desktop/ui/dist",
        "/opt/weir/dist",
    ];
    for c in &candidates {
        let p = PathBuf::from(c);
        if p.exists() && p.is_dir() {
            return p;
        }
    }
    PathBuf::from("desktop/ui/dist")
}

fn generate_random_token() -> String {
    let mut bytes = [0u8; 16];
    let now = Instant::now().elapsed().as_nanos();
    let pid = std::process::id();
    let seed = format!("{now}:{pid}:weir-auth");
    let mut hasher = sha2::Sha256::default();
    sha2::Digest::update(&mut hasher, seed.as_bytes());
    let hash = sha2::Digest::finalize(hasher);
    bytes.copy_from_slice(&hash[..16]);
    hex::encode(bytes)
}

pub struct WeirServer {
    config: ServerConfig,
    backend: Arc<dyn FiberBackend>,
    subscribers: Arc<Mutex<Vec<Sender<String>>>>,
    running: Arc<AtomicBool>,
}

impl WeirServer {
    pub fn new(config: ServerConfig, backend: Arc<dyn FiberBackend>) -> Self {
        let subscribers = Arc::new(Mutex::new(Vec::new()));
        let subs_clone = Arc::clone(&subscribers);

        backend.set_event_sink(Arc::new(move |evento: EventoMision| {
            if let Ok(json_str) = serde_json::to_string(&evento) {
                let mut subs = subs_clone.lock().unwrap();
                subs.retain(|tx: &Sender<String>| tx.send(json_str.clone()).is_ok());
            }
        }));

        Self {
            config,
            backend,
            subscribers,
            running: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn is_authenticated(&self, req: &Request, query_str: Option<&str>) -> bool {
        if self.config.allow_anonymous {
            return true;
        }

        // 1. Cloudflare Access header
        if !self.config.allowed_emails.is_empty() {
            for header in req.headers() {
                if header
                    .field
                    .as_str()
                    .as_str()
                    .eq_ignore_ascii_case("cf-access-authenticated-user-email")
                {
                    let email = header.value.as_str().trim().to_lowercase();
                    if self
                        .config
                        .allowed_emails
                        .iter()
                        .any(|allowed| allowed == &email)
                    {
                        return true;
                    }
                }
            }
        }

        // 2. Token de autorización
        if let Some(ref expected) = self.config.auth_token {
            // A) Header Authorization: Bearer <token>
            for header in req.headers() {
                if header
                    .field
                    .as_str()
                    .as_str()
                    .eq_ignore_ascii_case("authorization")
                {
                    let val = header.value.as_str().trim();
                    if let Some(token) = val
                        .strip_prefix("Bearer ")
                        .or_else(|| val.strip_prefix("bearer "))
                    {
                        if token.trim() == expected {
                            return true;
                        }
                    }
                }
            }

            // B) Cookie weir_auth=<token>
            for header in req.headers() {
                if header
                    .field
                    .as_str()
                    .as_str()
                    .eq_ignore_ascii_case("cookie")
                {
                    for cookie in header.value.as_str().split(';') {
                        let trimmed = cookie.trim();
                        if let Some(val) = trimmed.strip_prefix("weir_auth=") {
                            if val == expected {
                                return true;
                            }
                        }
                    }
                }
            }

            // C) Query parameter ?token=<token>
            if let Some(q) = query_str {
                for pair in q.split('&') {
                    if let Some((k, v)) = pair.split_once('=') {
                        if k == "token" && v == expected {
                            return true;
                        }
                    }
                }
            }

            return false;
        }

        true
    }

    pub fn handle_request(&self, req: Request) {
        let raw_url = req.url().to_string();
        let (path, query) = match raw_url.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (raw_url.as_str(), None),
        };

        // Endpoints sin autenticación obligatoria:
        if path == "/api/health" {
            let resp = json_response(
                200,
                &json!({
                    "status": "ok",
                    "version": env!("CARGO_PKG_VERSION"),
                    "checkpoint": crate::backend::ENGINE_CHECKPOINT,
                }),
            );
            let _ = req.respond(resp);
            return;
        }

        if path == "/api/login" && req.method() == &Method::Post {
            self.handle_login(req);
            return;
        }

        if path == "/api/logout" {
            let mut resp = json_response(200, &json!({ "ok": true }));
            resp.add_header(
                Header::from_bytes(
                    &b"Set-Cookie"[..],
                    &b"weir_auth=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0"[..],
                )
                .unwrap(),
            );
            let _ = req.respond(resp);
            return;
        }

        let authenticated = self.is_authenticated(&req, query);

        // Si es una llamada a la API y no está autenticado -> 401 Unauthorized estricto
        if path.starts_with("/api/") {
            if !authenticated {
                let resp = error_response(
                    401,
                    "no_autorizado",
                    "Se requiere autenticación para acceder a la API de Weir.",
                );
                let _ = req.respond(resp);
                return;
            }

            self.handle_api_command(req, path, query);
            return;
        }

        // Si es petición web y no está autenticado:
        if !authenticated {
            let is_html_request = req.headers().iter().any(|h| {
                h.field.as_str().as_str().eq_ignore_ascii_case("accept")
                    && h.value.as_str().contains("text/html")
            }) || path == "/"
                || path == "/index.html";

            if is_html_request {
                let html = login_page_html();
                let mut resp = Response::from_data(html.as_bytes().to_vec());
                resp.add_header(
                    Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
                        .unwrap(),
                );
                let _ = req.respond(resp);
                return;
            }
        }

        // Manejo de archivos estáticos o SPA
        self.handle_static_or_spa(req, path);
    }

    fn handle_login(&self, mut req: Request) {
        let body = match read_body_string(&mut req) {
            Ok(b) => b,
            Err(_) => {
                let resp =
                    error_response(400, "cuerpo_invalido", "No se pudo leer el cuerpo JSON.");
                let _ = req.respond(resp);
                return;
            }
        };

        let val: Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(_) => {
                let resp = error_response(400, "json_invalido", "JSON malformado.");
                let _ = req.respond(resp);
                return;
            }
        };

        let token_provisto = val.get("token").and_then(|t| t.as_str()).unwrap_or("");

        let match_ok = if self.config.allow_anonymous {
            true
        } else if let Some(ref expected) = self.config.auth_token {
            token_provisto == expected
        } else {
            false
        };

        if match_ok {
            let mut resp = json_response(
                200,
                &json!({ "ok": true, "mensaje": "Autenticado correctamente." }),
            );
            let cookie_val = format!(
                "weir_auth={}; Path=/; HttpOnly; SameSite=Strict; Max-Age=86400",
                token_provisto
            );
            resp.add_header(Header::from_bytes(&b"Set-Cookie"[..], cookie_val.as_bytes()).unwrap());
            let _ = req.respond(resp);
        } else {
            let resp = error_response(401, "credenciales_invalidas", "Token de acceso incorrecto.");
            let _ = req.respond(resp);
        }
    }

    fn handle_api_command(&self, mut req: Request, path: &str, query: Option<&str>) {
        let cmd = path.trim_start_matches("/api/");

        match cmd {
            "estado_servicios" => match self.backend.estado_servicios() {
                Ok(est) => {
                    let _ = req.respond(json_response(200, &est));
                }
                Err(e) => {
                    let _ = req.respond(backend_error_response(e));
                }
            },
            "listar_proyectos" => match self.backend.listar_proyectos() {
                Ok(projs) => {
                    let _ = req.respond(json_response(200, &projs));
                }
                Err(e) => {
                    let _ = req.respond(backend_error_response(e));
                }
            },
            "listar_misiones" => {
                let mut proyecto: Option<String> = None;
                if let Some(q) = query {
                    for pair in q.split('&') {
                        if let Some((k, v)) = pair.split_once('=') {
                            if k == "proyecto" {
                                proyecto = Some(v.to_string());
                            }
                        }
                    }
                }
                if req.method() == &Method::Post {
                    if let Ok(body) = read_body_string(&mut req) {
                        if let Ok(val) = serde_json::from_str::<Value>(&body) {
                            if let Some(p) = val.get("proyecto").and_then(|v| v.as_str()) {
                                proyecto = Some(p.to_string());
                            }
                        }
                    }
                }
                match self.backend.listar_misiones(proyecto.as_deref()) {
                    Ok(misiones) => {
                        let _ = req.respond(json_response(200, &misiones));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "detalle_mision" => {
                let mut id: Option<String> = None;
                if let Some(q) = query {
                    for pair in q.split('&') {
                        if let Some((k, v)) = pair.split_once('=') {
                            if k == "id" {
                                id = Some(v.to_string());
                            }
                        }
                    }
                }
                if req.method() == &Method::Post {
                    if let Ok(body) = read_body_string(&mut req) {
                        if let Ok(val) = serde_json::from_str::<Value>(&body) {
                            if let Some(mid) = val.get("id").and_then(|v| v.as_str()) {
                                id = Some(mid.to_string());
                            }
                        }
                    }
                }
                let Some(mision_id) = id else {
                    let _ = req.respond(error_response(
                        400,
                        "parametro_faltante",
                        "Se requiere el parámetro 'id'.",
                    ));
                    return;
                };
                match self.backend.detalle_mision(&mision_id) {
                    Ok(detalle) => {
                        let _ = req.respond(json_response(200, &detalle));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "validar_manifiesto" => {
                let Ok(body) = read_body_string(&mut req) else {
                    let _ = req.respond(error_response(
                        400,
                        "cuerpo_invalido",
                        "No se pudo leer el cuerpo.",
                    ));
                    return;
                };
                let Ok(val) = serde_json::from_str::<Value>(&body) else {
                    let _ = req.respond(error_response(400, "json_invalido", "JSON malformado."));
                    return;
                };
                let Some(manifiesto) = val.get("manifiesto").and_then(|v| v.as_str()) else {
                    let _ = req.respond(error_response(
                        400,
                        "parametro_faltante",
                        "Se requiere el campo 'manifiesto'.",
                    ));
                    return;
                };
                match self.backend.validar_manifiesto(manifiesto) {
                    Ok(res) => {
                        let _ = req.respond(json_response(200, &res));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "crear_mision" => {
                let Ok(body) = read_body_string(&mut req) else {
                    let _ = req.respond(error_response(
                        400,
                        "cuerpo_invalido",
                        "No se pudo leer el cuerpo.",
                    ));
                    return;
                };
                let Ok(val) = serde_json::from_str::<Value>(&body) else {
                    let _ = req.respond(error_response(400, "json_invalido", "JSON malformado."));
                    return;
                };
                let Some(manifiesto) = val.get("manifiesto").and_then(|v| v.as_str()) else {
                    let _ = req.respond(error_response(
                        400,
                        "parametro_faltante",
                        "Se requiere el campo 'manifiesto'.",
                    ));
                    return;
                };
                match self.backend.crear_mision(manifiesto) {
                    Ok(res) => {
                        let _ = req.respond(json_response(200, &res));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "cancelar_mision" => {
                let Ok(body) = read_body_string(&mut req) else {
                    let _ = req.respond(error_response(
                        400,
                        "cuerpo_invalido",
                        "No se pudo leer el cuerpo.",
                    ));
                    return;
                };
                let Ok(val) = serde_json::from_str::<Value>(&body) else {
                    let _ = req.respond(error_response(400, "json_invalido", "JSON malformado."));
                    return;
                };
                let Some(mision_id) = val.get("id").and_then(|v| v.as_str()) else {
                    let _ = req.respond(error_response(
                        400,
                        "parametro_faltante",
                        "Se requiere el campo 'id'.",
                    ));
                    return;
                };
                match self.backend.cancelar_mision(mision_id) {
                    Ok(res) => {
                        let _ = req.respond(json_response(200, &res));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "configurar_puente_castor" => {
                let Ok(body) = read_body_string(&mut req) else {
                    let _ = req.respond(error_response(
                        400,
                        "cuerpo_invalido",
                        "No se pudo leer el cuerpo.",
                    ));
                    return;
                };
                let Ok(val) = serde_json::from_str::<Value>(&body) else {
                    let _ = req.respond(error_response(400, "json_invalido", "JSON malformado."));
                    return;
                };
                let Some(activo) = val.get("activo").and_then(|v| v.as_bool()) else {
                    let _ = req.respond(error_response(
                        400,
                        "parametro_faltante",
                        "Se requiere el booleano 'activo'.",
                    ));
                    return;
                };
                match self.backend.configurar_puente_castor(activo) {
                    Ok(res) => {
                        let _ = req.respond(json_response(200, &res));
                    }
                    Err(e) => {
                        let _ = req.respond(backend_error_response(e));
                    }
                }
            }
            "eventos" => {
                let (tx, rx) = channel();
                {
                    let mut subs = self.subscribers.lock().unwrap();
                    subs.push(tx);
                }
                let reader = SseReader::new(rx);
                let resp = Response::new(
                    StatusCode(200),
                    vec![
                        Header::from_bytes(
                            &b"Content-Type"[..],
                            &b"text/event-stream; charset=utf-8"[..],
                        )
                        .unwrap(),
                        Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap(),
                        Header::from_bytes(&b"Connection"[..], &b"keep-alive"[..]).unwrap(),
                        Header::from_bytes(&b"X-Accel-Buffering"[..], &b"no"[..]).unwrap(),
                    ],
                    reader,
                    None,
                    None,
                );
                let _ = req.respond(resp);
            }
            _ => {
                let _ = req.respond(error_response(
                    404,
                    "comando_no_encontrado",
                    "Comando no implementado.",
                ));
            }
        }
    }

    fn handle_static_or_spa(&self, req: Request, path: &str) {
        let relative_path = path.trim_start_matches('/');
        let target_path = if relative_path.is_empty() {
            self.config.ui_dir.join("index.html")
        } else {
            self.config.ui_dir.join(relative_path)
        };

        // Prevenir path traversal fuera de ui_dir
        if let (Ok(canon_ui), Ok(canon_target)) = (
            self.config.ui_dir.canonicalize(),
            target_path.canonicalize(),
        ) {
            if canon_target.starts_with(&canon_ui) && canon_target.is_file() {
                if let Ok(bytes) = fs::read(&canon_target) {
                    let mime = mime_type_for_path(&canon_target);
                    let mut resp = Response::from_data(bytes);
                    resp.add_header(
                        Header::from_bytes(&b"Content-Type"[..], mime.as_bytes()).unwrap(),
                    );
                    if path.starts_with("/assets/") {
                        resp.add_header(
                            Header::from_bytes(
                                &b"Cache-Control"[..],
                                &b"public, max-age=31536000, immutable"[..],
                            )
                            .unwrap(),
                        );
                    } else {
                        resp.add_header(
                            Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap(),
                        );
                    }
                    resp.add_header(
                        Header::from_bytes(&b"X-Content-Type-Options"[..], &b"nosniff"[..])
                            .unwrap(),
                    );
                    resp.add_header(
                        Header::from_bytes(&b"X-Frame-Options"[..], &b"DENY"[..]).unwrap(),
                    );
                    let _ = req.respond(resp);
                    return;
                }
            }
        }

        // Si no se encuentra el archivo exacto, fallback al index.html de la SPA
        let index_path = self.config.ui_dir.join("index.html");
        if index_path.is_file() {
            if let Ok(bytes) = fs::read(&index_path) {
                let mut resp = Response::from_data(bytes);
                resp.add_header(
                    Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..])
                        .unwrap(),
                );
                resp.add_header(
                    Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).unwrap(),
                );
                resp.add_header(
                    Header::from_bytes(&b"X-Content-Type-Options"[..], &b"nosniff"[..]).unwrap(),
                );
                resp.add_header(Header::from_bytes(&b"X-Frame-Options"[..], &b"DENY"[..]).unwrap());
                let _ = req.respond(resp);
                return;
            }
        }

        // Si no hay dist/index.html compilado, muestra página de bienvenida de la API
        let fallback_html = r#"<!DOCTYPE html>
<html lang="es">
<head><meta charset="utf-8"><title>Weir Servidor Web</title>
<style>body { background: #08090a; color: #f1f3f9; font-family: -apple-system, BlinkMacSystemFont, sans-serif; display: grid; place-items: center; min-height: 100vh; margin: 0; }
.card { background: #121316; border: 1px solid #23252b; border-radius: 12px; padding: 32px; max-width: 500px; text-align: center; }
h1 { margin-top: 0; font-size: 24px; color: #fff; }
p { color: #a1a4b5; line-height: 1.6; }
code { background: #1c1d22; padding: 3px 8px; border-radius: 6px; font-size: 13px; color: #60a5fa; }</style>
</head>
<body>
<div class="card">
  <h1>Weir · Servidor Web Activo</h1>
  <p>El motor Fiber y la API HTTP están corriendo correctamente.</p>
  <p>Para cargar la interfaz completa, compile el paquete web con <code>bun run build</code> en <code>desktop/ui</code>.</p>
  <p><small>Estado de la API: <code>/api/health</code> y <code>/api/estado_servicios</code></small></p>
</div>
</body></html>"#;
        let mut resp = Response::from_data(fallback_html.as_bytes().to_vec());
        resp.add_header(
            Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap(),
        );
        let _ = req.respond(resp);
    }
}

pub fn run_server(server: Arc<WeirServer>, http_server: Server) {
    let running = Arc::clone(&server.running);
    while running.load(Ordering::Relaxed) {
        match http_server.recv() {
            Ok(req) => {
                let s_clone = Arc::clone(&server);
                thread::spawn(move || {
                    s_clone.handle_request(req);
                });
            }
            Err(e) => {
                if !running.load(Ordering::Relaxed) {
                    break;
                }
                eprintln!("[WEIR-SERVER ERROR] Error en recv: {e}");
            }
        }
    }
}

pub fn run_server_from_env(
    config: ServerConfig,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let backend: Arc<dyn FiberBackend> = if config.use_mock_backend {
        Arc::new(MockFiberBackend::new())
    } else {
        let evidence_dirs = crate::real_backend::find_evidence_dirs(&config.data_dir);
        Arc::new(RealFiberBackend::with_config(
            config.data_dir.clone(),
            evidence_dirs,
            config.castor_url.clone(),
            Duration::from_millis(750),
        ))
    };

    println!("[WEIR-SERVER] Escuchando en http://{}", config.listen);
    println!("[WEIR-SERVER] Directorio UI: {}", config.ui_dir.display());
    println!(
        "[WEIR-SERVER] Directorio Datos: {}",
        config.data_dir.display()
    );
    println!("[WEIR-SERVER] Castor URL: {}", config.castor_url);
    if let Some(ref o) = config.ollama_url {
        println!("[WEIR-SERVER] Ollama Remoto: {o}");
    } else {
        println!("[WEIR-SERVER] Ollama Remoto: No configurado (OLLAMA_URL vacía)");
    }

    let http_server = Server::http(&config.listen)
        .map_err(|e| format!("Fallo al enlazar puerto {}: {e}", config.listen))?;
    let weir_server = Arc::new(WeirServer::new(config, backend));
    run_server(weir_server, http_server);
    Ok(())
}

fn read_body_string(req: &mut Request) -> Result<String, std::io::Error> {
    let mut buf = String::new();
    req.as_reader().read_to_string(&mut buf)?;
    Ok(buf)
}

fn json_response<T: Serialize>(status: u16, data: &T) -> Response<Cursor<Vec<u8>>> {
    let bytes = serde_json::to_vec(data).unwrap_or_else(|_| b"{}".to_vec());
    let mut resp = Response::from_data(bytes);
    resp = resp.with_status_code(StatusCode(status));
    resp.add_header(
        Header::from_bytes(
            &b"Content-Type"[..],
            &b"application/json; charset=utf-8"[..],
        )
        .unwrap(),
    );
    resp.add_header(Header::from_bytes(&b"X-Content-Type-Options"[..], &b"nosniff"[..]).unwrap());
    resp
}

fn error_response(status: u16, code: &str, message: &str) -> Response<Cursor<Vec<u8>>> {
    let err_obj = json!({
        "ok": false,
        "codigo": code,
        "error": message,
        "mensaje": message,
    });
    json_response(status, &err_obj)
}

fn backend_error_response(err: BackendError) -> Response<Cursor<Vec<u8>>> {
    let status = match &err {
        BackendError::MisionNoEncontrada(_) => 404,
        BackendError::ProyectoNoEncontrado(_) => 404,
        BackendError::ManifiestoInvalido(_) => 400,
        BackendError::MisionNoActiva(_) => 409,
        BackendError::EstadoInterno(_) => 500,
    };
    json_response(status, &err)
}

fn mime_type_for_path(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}

pub fn login_page_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Weir · Iniciar Sesión</title>
  <style>
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: #08090a;
      color: #f1f3f9;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
      min-height: 100vh;
      display: grid;
      place-items: center;
      padding: 16px;
    }
    .login-card {
      background: #121316;
      border: 1px solid #23252b;
      border-radius: 14px;
      padding: 36px 32px;
      width: 100%;
      max-width: 400px;
      box-shadow: 0 10px 30px rgba(0,0,0,0.5);
    }
    .header {
      text-align: center;
      margin-bottom: 28px;
    }
    .header h1 {
      font-size: 22px;
      font-weight: 600;
      letter-spacing: -0.02em;
      margin-bottom: 8px;
      color: #ffffff;
    }
    .header p {
      font-size: 13px;
      color: #8c8f9f;
    }
    .field {
      margin-bottom: 20px;
    }
    .field label {
      display: block;
      font-size: 12px;
      font-weight: 500;
      color: #bdc0cc;
      margin-bottom: 8px;
      text-transform: uppercase;
      letter-spacing: 0.05em;
    }
    .field input {
      width: 100%;
      background: #0d0e11;
      border: 1px solid #2d3039;
      border-radius: 8px;
      padding: 12px 14px;
      font-size: 14px;
      color: #ffffff;
      outline: none;
      transition: border-color 0.15s ease;
    }
    .field input:focus {
      border-color: #3b82f6;
    }
    .error-msg {
      color: #f87171;
      font-size: 13px;
      margin-bottom: 16px;
      min-height: 18px;
      text-align: center;
    }
    .btn-submit {
      width: 100%;
      background: #2563eb;
      color: #ffffff;
      border: none;
      border-radius: 8px;
      padding: 12px;
      font-size: 14px;
      font-weight: 500;
      cursor: pointer;
      transition: background 0.15s ease;
    }
    .btn-submit:hover {
      background: #1d4ed8;
    }
    .footer {
      margin-top: 24px;
      text-align: center;
      font-size: 12px;
      color: #555866;
    }
  </style>
</head>
<body>
  <div class="login-card">
    <div class="header">
      <h1>Weir · Mission Control</h1>
      <p>Servicio web seguro en la nube</p>
    </div>
    <form id="loginForm" onsubmit="handleLogin(event)">
      <div class="field">
        <label for="token">Token de acceso</label>
        <input type="password" id="token" name="token" placeholder="Pegue su token seguro" required autofocus autocomplete="current-password">
      </div>
      <div id="error" class="error-msg" role="alert"></div>
      <button type="submit" id="btnSubmit" class="btn-submit">Ingresar a Weir</button>
    </form>
    <div class="footer">
      Fiber · Motor de Orquestación
    </div>
  </div>
  <script>
    async function handleLogin(e) {
      e.preventDefault();
      const tokenInput = document.getElementById('token');
      const errEl = document.getElementById('error');
      const btn = document.getElementById('btnSubmit');
      errEl.textContent = '';
      btn.disabled = true;
      btn.textContent = 'Verificando…';

      try {
        const resp = await fetch('/api/login', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ token: tokenInput.value.trim() })
        });
        const data = await resp.json();
        if (resp.ok && data.ok) {
          window.location.reload();
        } else {
          errEl.textContent = data.error || 'Token inválido.';
          btn.disabled = false;
          btn.textContent = 'Ingresar a Weir';
        }
      } catch (err) {
        errEl.textContent = 'Error de conexión con el servidor.';
        btn.disabled = false;
        btn.textContent = 'Ingresar a Weir';
      }
    }
  </script>
</body>
</html>"#
}

struct SseReader {
    rx: Receiver<String>,
    buffer: Vec<u8>,
    cursor: usize,
}

impl SseReader {
    fn new(rx: Receiver<String>) -> Self {
        Self {
            rx,
            buffer: b": conectado a weir eventos\n\n".to_vec(),
            cursor: 0,
        }
    }
}

impl Read for SseReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.cursor < self.buffer.len() {
            let available = self.buffer.len() - self.cursor;
            let to_copy = std::cmp::min(buf.len(), available);
            buf[..to_copy].copy_from_slice(&self.buffer[self.cursor..self.cursor + to_copy]);
            self.cursor += to_copy;
            return Ok(to_copy);
        }

        self.buffer.clear();
        self.cursor = 0;

        match self.rx.recv_timeout(Duration::from_secs(10)) {
            Ok(msg) => {
                let formatted = format!("data: {msg}\n\n");
                self.buffer.extend_from_slice(formatted.as_bytes());
            }
            Err(RecvTimeoutError::Timeout) => {
                self.buffer.extend_from_slice(b": keepalive\n\n");
            }
            Err(RecvTimeoutError::Disconnected) => {
                return Ok(0);
            }
        }

        let to_copy = std::cmp::min(buf.len(), self.buffer.len());
        buf[..to_copy].copy_from_slice(&self.buffer[..to_copy]);
        self.cursor = to_copy;
        Ok(to_copy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestFixture {
        server_url: String,
        token: String,
        running: Arc<AtomicBool>,
    }

    fn setup_test_server(token: Option<&str>, allow_anon: bool) -> TestFixture {
        let http_server = Server::http("127.0.0.1:0").unwrap();
        let port = http_server.server_addr().to_ip().unwrap().port();
        let server_url = format!("http://127.0.0.1:{port}");

        let tok = token.unwrap_or("test-secret-token-1234567890").to_string();
        let config = ServerConfig {
            listen: format!("127.0.0.1:{port}"),
            ui_dir: PathBuf::from("/nonexistent-ui-dir"),
            auth_token: if allow_anon { None } else { Some(tok.clone()) },
            allowed_emails: vec!["usuario@empresa.com".into()],
            allow_anonymous: allow_anon,
            castor_url: "http://127.0.0.1:1".into(),
            data_dir: PathBuf::from(".test-data"),
            ollama_url: None,
            use_mock_backend: true,
        };

        let backend = Arc::new(MockFiberBackend::new());
        let weir_server = Arc::new(WeirServer::new(config, backend));
        let running = Arc::clone(&weir_server.running);

        let ws = Arc::clone(&weir_server);
        thread::spawn(move || {
            run_server(ws, http_server);
        });

        TestFixture {
            server_url,
            token: tok,
            running,
        }
    }

    #[test]
    fn test_sin_credenciales_devuelve_401_y_no_ejecuta_nada() {
        let fixture = setup_test_server(Some("super-token-999"), false);
        let client = reqwest::blocking::Client::new();

        // 1. GET /api/estado_servicios sin token -> 401
        let resp = client
            .get(format!("{}/api/estado_servicios", fixture.server_url))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 401);
        let body: Value = resp.json().unwrap();
        assert_eq!(body["codigo"], "no_autorizado");

        // 2. POST /api/crear_mision sin token -> 401
        let resp = client
            .post(format!("{}/api/crear_mision", fixture.server_url))
            .json(&json!({ "manifiesto": "{}" }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 401);
        let body: Value = resp.json().unwrap();
        assert_eq!(body["codigo"], "no_autorizado");

        // 3. Con Bearer token inválido -> 401
        let resp = client
            .get(format!("{}/api/estado_servicios", fixture.server_url))
            .header("Authorization", "Bearer token-falso")
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 401);

        fixture.running.store(false, Ordering::Relaxed);
    }

    #[test]
    fn test_autenticacion_con_bearer_token_y_cookie_y_query_param() {
        let fixture = setup_test_server(Some("mi-token-secreto-xyz"), false);
        let client = reqwest::blocking::Client::new();

        // 1. Con Header Authorization: Bearer <token> -> 200
        let resp = client
            .get(format!("{}/api/estado_servicios", fixture.server_url))
            .header("Authorization", format!("Bearer {}", fixture.token))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let body: Value = resp.json().unwrap();
        assert_eq!(body["motor"]["estado"], "ok");

        // 2. Con Cookie weir_auth=<token> -> 200
        let resp = client
            .get(format!("{}/api/estado_servicios", fixture.server_url))
            .header("Cookie", format!("weir_auth={}", fixture.token))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);

        // 3. Con Query parameter ?token=<token> -> 200
        let resp = client
            .get(format!(
                "{}/api/estado_servicios?token={}",
                fixture.server_url, fixture.token
            ))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);

        // 4. Con Header Cloudflare Access -> 200
        let resp = client
            .get(format!("{}/api/estado_servicios", fixture.server_url))
            .header("Cf-Access-Authenticated-User-Email", "usuario@empresa.com")
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);

        fixture.running.store(false, Ordering::Relaxed);
    }

    #[test]
    fn test_login_y_logout_endpoints() {
        let fixture = setup_test_server(Some("token-para-login"), false);
        let client = reqwest::blocking::Client::new();

        // Login incorrecto
        let resp = client
            .post(format!("{}/api/login", fixture.server_url))
            .json(&json!({ "token": "erroneo" }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 401);

        // Login correcto
        let resp = client
            .post(format!("{}/api/login", fixture.server_url))
            .json(&json!({ "token": "token-para-login" }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        assert!(resp.headers().contains_key("set-cookie"));
        let cookie_val = resp.headers().get("set-cookie").unwrap().to_str().unwrap();
        assert!(cookie_val.contains("weir_auth=token-para-login"));

        // Health check público (sin token)
        let resp = client
            .get(format!("{}/api/health", fixture.server_url))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);

        fixture.running.store(false, Ordering::Relaxed);
    }

    #[test]
    fn test_ejecucion_de_comandos_api_autenticados() {
        let fixture = setup_test_server(Some("token-comandos"), false);
        let client = reqwest::blocking::Client::new();

        // 1. Listar proyectos
        let resp = client
            .get(format!("{}/api/listar_proyectos", fixture.server_url))
            .header("Authorization", "Bearer token-comandos")
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let projs: Value = resp.json().unwrap();
        assert!(projs.is_array());

        // 2. Validar manifiesto
        let m006 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_006.json");
        let resp = client
            .post(format!("{}/api/validar_manifiesto", fixture.server_url))
            .header("Authorization", "Bearer token-comandos")
            .json(&json!({ "manifiesto": m006 }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let val_res: Value = resp.json().unwrap();
        assert_eq!(val_res["valido"], true);

        // 3. Crear y cancelar misión
        let resp = client
            .post(format!("{}/api/crear_mision", fixture.server_url))
            .header("Authorization", "Bearer token-comandos")
            .json(&json!({ "manifiesto": m006 }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let mision: Value = resp.json().unwrap();
        let mid = mision["resumen"]["id"].as_str().unwrap();

        let resp = client
            .post(format!("{}/api/cancelar_mision", fixture.server_url))
            .header("Authorization", "Bearer token-comandos")
            .json(&json!({ "id": mid }))
            .send()
            .unwrap();
        assert_eq!(resp.status().as_u16(), 200);
        let cancelada: Value = resp.json().unwrap();
        assert_eq!(cancelada["resumen"]["estado"], "CANCELLED");

        fixture.running.store(false, Ordering::Relaxed);
    }
}
