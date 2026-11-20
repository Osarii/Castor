pub mod store;
use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    body::{to_bytes, Body},
    extract::{ConnectInfo, Request, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::any,
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::Utc;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use store::{Store, User};
use uuid::Uuid;

struct Session {
    user: String,
    until: Instant,
}
pub struct App {
    store: Store,
    sessions: HashMap<String, Session>,
    limits: HashMap<String, (Instant, u32)>,
}
#[derive(Clone)]
pub struct Config {
    pub origin: String,
    pub ui: std::path::PathBuf,
}
#[derive(Clone)]
pub struct AppState {
    inner: Arc<Mutex<App>>,
    pub config: Config,
}
type Error = (StatusCode, String);
type Result<T> = std::result::Result<T, Error>;
fn err(code: u16, message: &str) -> Error {
    (StatusCode::from_u16(code).unwrap(), message.into())
}
fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}
fn token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}
fn field(v: &Value, key: &str, max: usize, required: bool) -> Result<String> {
    let s = match v.get(key) {
        None if !required => "",
        Some(Value::String(s)) => s.trim(),
        _ => return Err(err(400, &format!("Campo inválido: {key}"))),
    };
    if (required && s.is_empty())
        || s.chars().count() > max
        || s.chars()
            .any(|c| c.is_control() && !['\n', '\r', '\t'].contains(&c))
    {
        return Err(err(400, &format!("Revise {key}")));
    }
    Ok(s.into())
}
fn choice(v: &Value, key: &str, options: &[&str]) -> Result<String> {
    let s = field(v, key, 80, true)?;
    if !options.contains(&s.as_str()) {
        return Err(err(400, "Selección inválida"));
    }
    Ok(s)
}
fn public_report(r: &Value) -> Value {
    json!({"id":r["id"],"title":r["title"],"kind":r["kind"],"status":r["status"],"created_at":r["created_at"],"updated_at":r["updated_at"],"history":r.get("history").cloned().unwrap_or(json!([]))})
}
fn staff_report(r: &Value) -> Value {
    let mut r = r.clone();
    r.as_object_mut().unwrap().remove("tracking_hash");
    if let Some(files) = r["attachments"].as_array_mut() {
        for f in files {
            f.as_object_mut().unwrap().remove("data");
        }
    }
    r
}
pub fn router(store: Store, config: Config) -> Router {
    let state = AppState {
        inner: Arc::new(Mutex::new(App {
            store,
            sessions: HashMap::new(),
            limits: HashMap::new(),
        })),
        config,
    };
    Router::new().fallback(any(handle)).with_state(state)
}
async fn handle(State(state): State<AppState>, req: Request) -> Response {
    let method = req.method().to_string();
    let uri = req.uri().clone();
    let headers = req.headers().clone();
    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or("local".into());
    let mut response =
        if method == "GET" && !uri.path().starts_with("/api/") && uri.path() != "/health" {
            asset(&state.config, uri.path())
        } else {
            let body = to_bytes(req.into_body(), 5 * 1024 * 1024).await;
            match body {
                Err(_) => failure(err(413, "Solicitud demasiado grande")),
                Ok(bytes) => {
                    let input = if bytes.is_empty() {
                        Ok(json!({}))
                    } else if !headers
                        .get(header::CONTENT_TYPE)
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("")
                        .starts_with("application/json")
                    {
                        Err(err(415, "Se requiere JSON"))
                    } else {
                        serde_json::from_slice::<Value>(&bytes)
                            .map_err(|_| err(400, "JSON inválido"))
                    };
                    match input {
                        Err(e) => failure(e),
                        Ok(input) => {
                            let st = state.clone();
                            match tokio::task::spawn_blocking(move || {
                                dispatch(
                                    &st,
                                    &method,
                                    uri.path(),
                                    uri.query().unwrap_or(""),
                                    &headers,
                                    &ip,
                                    input,
                                )
                            })
                            .await
                            {
                                Ok(Ok((value, cookie))) => {
                                    let mut res = Json(value).into_response();
                                    if let Some(c) = cookie {
                                        res.headers_mut()
                                            .insert(header::SET_COOKIE, c.parse().unwrap());
                                    }
                                    res
                                }
                                Ok(Err(e)) => failure(e),
                                Err(_) => failure(err(500, "Operación fallida")),
                            }
                        }
                    }
                }
            }
        };
    for (name,value) in [("cache-control","no-store"),("x-content-type-options","nosniff"),("referrer-policy","no-referrer"),("content-security-policy","default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'")] { response.headers_mut().insert(header::HeaderName::from_static(name), value.parse().unwrap()); }
    response
}
fn failure(e: Error) -> Response {
    (e.0, Json(json!({"error":e.1}))).into_response()
}
fn asset(c: &Config, path: &str) -> Response {
    let relative = if ["/", "/admin", "/seguimiento"].contains(&path) {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };
    if relative.split('/').any(|p| p == ".." || p.starts_with('.'))
        || relative.contains(['\\', '%'])
    {
        return failure(err(404, "No encontrado"));
    }
    match std::fs::read(c.ui.join(relative)) {
        Ok(bytes) => {
            let mime = match relative.rsplit('.').next().unwrap_or("") {
                "html" => "text/html; charset=utf-8",
                "js" => "text/javascript",
                "css" => "text/css",
                "woff2" => "font/woff2",
                _ => "application/octet-stream",
            };
            ([(header::CONTENT_TYPE, mime)], Body::from(bytes)).into_response()
        }
        Err(_) => failure(err(404, "No encontrado. Compile la interfaz Svelte.")),
    }
}
impl App {
    fn limit(&mut self, key: String, max: u32) -> Result<()> {
        self.limits
            .retain(|_, (t, _)| t.elapsed() < Duration::from_secs(600));
        if self.limits.len() >= 10000 && !self.limits.contains_key(&key) {
            return Err(err(429, "Espere diez minutos"));
        }
        let e = self.limits.entry(key).or_insert((Instant::now(), 0));
        e.1 += 1;
        if e.1 > max {
            Err(err(429, "Demasiados intentos. Espere diez minutos"))
        } else {
            Ok(())
        }
    }
    fn user(&self, h: &HeaderMap) -> Result<User> {
        let cookie = h
            .get(header::COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let raw = cookie
            .split(';')
            .find_map(|p| p.trim().strip_prefix("crm_session="))
            .unwrap_or("");
        let s = self
            .sessions
            .get(&digest(raw))
            .filter(|s| s.until > Instant::now())
            .ok_or(err(401, "Inicie sesión"))?;
        self.store
            .data
            .users
            .iter()
            .find(|u| u.id == s.user && u.active)
            .cloned()
            .ok_or(err(401, "Cuenta inactiva"))
    }
}
fn dispatch(
    st: &AppState,
    m: &str,
    path: &str,
    query: &str,
    h: &HeaderMap,
    ip: &str,
    v: Value,
) -> Result<(Value, Option<String>)> {
    let origin = h.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if origin.is_some_and(|o| o != st.config.origin)
        || (m != "GET" && origin != Some(st.config.origin.as_str()))
    {
        return Err(err(403, "Origen no permitido"));
    }
    let mut a = st
        .inner
        .lock()
        .map_err(|_| err(500, "Almacenamiento no disponible"))?;
    // Roll back in-memory edits whenever validation or durable persistence fails.
    let before = a.store.data.clone();
    let result = operate(&mut a, st, (m, path, query), h, ip, v);
    if result.is_err() {
        a.store.data = before;
    }
    result
}
fn operate(
    a: &mut App,
    st: &AppState,
    route: (&str, &str, &str),
    h: &HeaderMap,
    ip: &str,
    v: Value,
) -> Result<(Value, Option<String>)> {
    let (m, path, query) = route;
    let ok = |v| Ok((v, None));
    if m == "GET" && path == "/health" {
        return ok(json!({"status":"ok","version":"2.0.0"}));
    }
    if m == "POST" && path == "/api/login" {
        a.limit(format!("login:{ip}"), 20)?;
        let name = field(&v, "name", 80, true)?;
        let password = field(&v, "password", 128, true)?;
        let u = a
            .store
            .data
            .users
            .iter()
            .find(|u| u.name == name && u.active)
            .cloned();
        // Always perform Argon2, including unknown accounts.
        let hash = u
            .as_ref()
            .map(|u| u.hash.clone())
            .unwrap_or_else(|| a.store.data.users[0].hash.clone());
        let valid = PasswordHash::new(&hash).ok().is_some_and(|p| {
            Argon2::default()
                .verify_password(password.as_bytes(), &p)
                .is_ok()
        });
        let u = u
            .filter(|_| valid)
            .ok_or(err(401, "Usuario o contraseña incorrectos"))?;
        a.sessions.retain(|_, s| s.until > Instant::now());
        if a.sessions.len() >= 1000 {
            return Err(err(429, "Demasiadas sesiones"));
        }
        let t = token();
        a.sessions.insert(
            digest(&t),
            Session {
                user: u.id.clone(),
                until: Instant::now() + Duration::from_secs(28800),
            },
        );
        a.store.audit(&u.id, "login", &u.id);
        a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
        let secure = if st.config.origin.starts_with("https://") {
            "; Secure"
        } else {
            ""
        };
        return Ok((
            json!({"user":{"id":u.id,"name":u.name,"role":u.role}}),
            Some(format!(
                "crm_session={t}; HttpOnly; SameSite=Strict; Path=/; Max-Age=28800{secure}"
            )),
        ));
    }
    if m == "POST" && path == "/api/logout" {
        if let Some(c) = h.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
            if let Some(t) = c
                .split(';')
                .find_map(|p| p.trim().strip_prefix("crm_session="))
            {
                a.sessions.remove(&digest(t));
            }
        }
        return Ok((
            json!({"ok":true}),
            Some("crm_session=; HttpOnly; SameSite=Strict; Path=/; Max-Age=0".into()),
        ));
    }
    if m == "POST" && path == "/api/reports" {
        a.limit(format!("report:{ip}"), 10)?;
        let mut r = json!({});
        for (key, max, required) in [
            ("title", 160, true),
            ("description", 5000, true),
            ("steps", 3000, false),
            ("expected", 2000, false),
            ("version", 80, false),
            ("platform", 120, false),
            ("name", 120, false),
            ("email", 254, false),
        ] {
            r[key] = json!(field(&v, key, max, required)?);
        }
        r["kind"] = json!(choice(
            &v,
            "kind",
            &["bug", "recomendacion", "experiencia"]
        )?);
        let email = r["email"].as_str().unwrap();
        if !email.is_empty()
            && (!email.contains('@')
                || email.chars().any(char::is_whitespace)
                || v["consent"] != true)
        {
            return Err(err(400, "Revise el correo y autorice su uso"));
        }
        let attachments = v.get("attachments").cloned().unwrap_or(json!([]));
        validate_attachments(&attachments)?;
        if attachments.as_array().is_some_and(|f| !f.is_empty()) && v["reviewed"] != true {
            return Err(err(400, "Revise los adjuntos antes de enviarlos"));
        }
        let t = token();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        r["id"] = json!(id);
        r["status"] = json!("nuevo");
        r["priority"] = json!("media");
        r["notes"] = json!("");
        r["created_at"] = json!(now);
        r["updated_at"] = json!(now);
        r["tracking_hash"] = json!(digest(&t));
        r["attachments"] = attachments;
        r["history"] = json!([{"status":"nuevo","at":now}]);
        a.store.data.reports.push(r);
        a.store.audit("public", "create_report", &id);
        a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
        return ok(json!({"id":id,"status":"nuevo","tracking_token":t}));
    }
    if m == "POST" && path == "/api/track" {
        a.limit(format!("track:{ip}"), 120)?;
        let id = field(&v, "id", 36, true)?;
        let t = field(&v, "token", 64, true)?;
        let r = a
            .store
            .data
            .reports
            .iter()
            .find(|r| r["id"] == id && r["tracking_hash"] == digest(&t))
            .ok_or(err(404, "Referencia o clave privada incorrecta"))?;
        return ok(public_report(r));
    }
    let user = a.user(h)?;
    if m == "GET" && path == "/api/me" {
        return ok(json!({"id":user.id,"name":user.name,"role":user.role}));
    }
    if !path.starts_with("/api/admin/") {
        return Err(err(404, "No encontrado"));
    }
    if path == "/api/admin/users" {
        if user.role != "admin" {
            return Err(err(403, "Se requiere administrador"));
        }
        if m == "GET" {
            return ok(
                json!({"items":a.store.data.users.iter().map(|u|json!({"id":u.id,"name":u.name,"role":u.role,"active":u.active})).collect::<Vec<_>>() }),
            );
        }
        if m == "POST" {
            let name = field(&v, "name", 80, true)?;
            let role = choice(&v, "role", &["admin", "agent", "viewer"])?;
            let pass = field(&v, "password", 128, true)?;
            if a.store.data.users.iter().any(|u| u.name == name) {
                return Err(err(409, "El usuario ya existe"));
            }
            let id = Uuid::new_v4().to_string();
            let hash = store::password_hash(&pass).map_err(|e| err(400, &e))?;
            a.store.data.users.push(User {
                id: id.clone(),
                name,
                role,
                hash,
                active: true,
            });
            a.store.audit(&user.id, "create_user", &id);
            a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
            return ok(json!({"id":id}));
        }
    }
    if let Some(id) = path.strip_prefix("/api/admin/users/") {
        if user.role != "admin" {
            return Err(err(403, "Se requiere administrador"));
        }
        if m == "PATCH" {
            if id == user.id {
                return Err(err(400, "Cambie su cuenta desde otro administrador"));
            }
            let u = a
                .store
                .data
                .users
                .iter_mut()
                .find(|u| u.id == id)
                .ok_or(err(404, "Usuario inexistente"))?;
            if let Some(active) = v["active"].as_bool() {
                u.active = active;
            }
            if v.get("role").is_some() {
                u.role = choice(&v, "role", &["admin", "agent", "viewer"])?;
            }
            if v.get("password").is_some() {
                u.hash = store::password_hash(&field(&v, "password", 128, true)?)
                    .map_err(|e| err(400, &e))?;
            }
            a.sessions.retain(|_, s| s.user != id);
            a.store.audit(&user.id, "update_user", id);
            a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
            return ok(json!({"ok":true}));
        }
    }
    if path == "/api/admin/audit" && m == "GET" {
        if user.role != "admin" {
            return Err(err(403, "Se requiere administrador"));
        }
        return ok(json!({"items":a.store.data.audit.iter().rev().take(200).collect::<Vec<_>>() }));
    }
    if path == "/api/admin/reports" && m == "GET" {
        let params: HashMap<_, _> = query
            .split('&')
            .filter_map(|s| s.split_once('='))
            .map(|(k, v)| (k, decode_query(v)))
            .collect();
        let page = params
            .get("page")
            .map(|s| s.parse::<usize>().map_err(|_| err(400, "Página inválida")))
            .transpose()?
            .unwrap_or(1);
        if !(1..=1_000_000).contains(&page) {
            return Err(err(400, "Página inválida"));
        }
        let q = params.get("q").cloned().unwrap_or_default().to_lowercase();
        if q.chars().count() > 200 {
            return Err(err(400, "Búsqueda demasiado larga"));
        }
        let mut rows: Vec<_> = a
            .store
            .data
            .reports
            .iter()
            .filter(|r| {
                ["status", "kind", "priority"]
                    .iter()
                    .all(|k| params.get(k).is_none_or(|s| s.is_empty() || r[*k] == *s))
                    && (q.is_empty()
                        || ["id", "title", "description", "steps", "expected"]
                            .iter()
                            .any(|k| r[*k].as_str().unwrap_or("").to_lowercase().contains(&q)))
            })
            .collect();
        rows.sort_by(|a, b| {
            b["created_at"]
                .as_str()
                .cmp(&a["created_at"].as_str())
                .then_with(|| b["id"].as_str().cmp(&a["id"].as_str()))
        });
        return ok(
            json!({"items":rows.iter().skip((page-1)*50).take(50).map(|r|staff_report(r)).collect::<Vec<_>>(),"page":page,"total":rows.len()}),
        );
    }
    if let Some(suffix) = path.strip_prefix("/api/admin/reports/") {
        let mut parts = suffix.split('/');
        let id = parts.next().unwrap();
        let action = parts.next().unwrap_or("");
        let i = a
            .store
            .data
            .reports
            .iter()
            .position(|r| r["id"] == id)
            .ok_or(err(404, "Reporte inexistente"))?;
        if m == "GET" && action == "attachments" {
            let file_id = parts.next().unwrap_or("");
            let f = a.store.data.reports[i]["attachments"]
                .as_array()
                .and_then(|f| f.iter().find(|f| f["id"] == file_id))
                .ok_or(err(404, "Adjunto inexistente"))?;
            return ok(f.clone());
        }
        if user.role == "viewer" {
            return Err(err(403, "Su cuenta solo permite consultar"));
        }
        if m == "PATCH" && action.is_empty() {
            let status = choice(
                &v,
                "status",
                &["nuevo", "en_revision", "planificado", "resuelto", "cerrado"],
            )?;
            let priority = choice(&v, "priority", &["baja", "media", "alta"])?;
            let notes = field(&v, "notes", 5000, false)?;
            let r = &mut a.store.data.reports[i];
            let now = Utc::now().to_rfc3339();
            if r["status"] != status {
                if !r["history"].is_array() {
                    r["history"] = json!([]);
                }
                r["history"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"status":status,"at":now}));
            }
            r["status"] = json!(status);
            r["priority"] = json!(priority);
            r["notes"] = json!(notes);
            r["updated_at"] = json!(now);
            a.store.audit(&user.id, "triage_report", id);
            a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
            return ok(json!({"item":staff_report(&a.store.data.reports[i])}));
        }
        if m == "POST" && action == "tracking" {
            let t = token();
            a.store.data.reports[i]["tracking_hash"] = json!(digest(&t));
            a.store.audit(&user.id, "rotate_tracking", id);
            a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
            return ok(json!({"id":id,"tracking_token":t}));
        }
        if m == "POST" && action == "mission" {
            let objective = field(&v, "objective", 5000, true)?;
            let criteria = field(&v, "criteria", 3000, true)?;
            let draft = json!({"schema":"castor.crm.mission.v1","report_id":id,"title":a.store.data.reports[i]["title"],"objective":objective,"criteria":criteria,"requires_review":true});
            a.store.data.reports[i]["mission"] = draft.clone();
            a.store.audit(&user.id, "prepare_mission", id);
            a.store.save().map_err(|_| err(500, "No se pudo guardar"))?;
            return ok(draft);
        }
    }
    Err(err(404, "No encontrado"))
}
fn decode_query(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(n) = std::str::from_utf8(&bytes[i + 1..i + 3])
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                .ok_or(())
            {
                out.push(n);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into()
}
fn validate_attachments(v: &Value) -> Result<()> {
    let files = v.as_array().ok_or(err(400, "Adjuntos inválidos"))?;
    if files.len() > 3 {
        return Err(err(400, "Máximo tres adjuntos"));
    }
    let mut total = 0;
    let mut ids = std::collections::HashSet::new();
    for f in files {
        let id = field(f, "id", 36, true)?;
        if Uuid::parse_str(&id).is_err() || !ids.insert(id) {
            return Err(err(400, "Identificador de adjunto inválido"));
        }
        let name = field(f, "name", 160, true)?;
        if name.contains(['/', '\\']) {
            return Err(err(400, "Nombre de archivo inválido"));
        }
        let mime = choice(
            f,
            "mime",
            &["image/png", "image/jpeg", "image/webp", "text/plain"],
        )?;
        let raw = f["data"].as_str().ok_or(err(400, "Adjunto inválido"))?;
        let b = STANDARD
            .decode(raw)
            .map_err(|_| err(400, "Adjunto inválido"))?;
        total += b.len();
        if b.is_empty() || total > 3 * 1024 * 1024 {
            return Err(err(413, "Adjuntos: máximo 3 MiB en total"));
        }
        let valid = match mime.as_str() {
            "image/png" => b.starts_with(b"\x89PNG\r\n\x1a\n"),
            "image/jpeg" => b.starts_with(&[0xff, 0xd8, 0xff]) && b.ends_with(&[0xff, 0xd9]),
            "image/webp" => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
            _ => std::str::from_utf8(&b).is_ok_and(|s| !s.contains('\0')),
        };
        if !valid {
            return Err(err(415, "Contenido del adjunto no admitido"));
        }
        if mime.starts_with("image/") {
            let mut reader = image::ImageReader::new(std::io::Cursor::new(&b))
                .with_guessed_format()
                .map_err(|_| err(415, "Imagen inválida"))?;
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(4096);
            limits.max_image_height = Some(4096);
            limits.max_alloc = Some(64 * 1024 * 1024);
            reader.limits(limits);
            reader
                .decode()
                .map_err(|_| err(415, "Imagen inválida o mayor de 4096 × 4096"))?;
        }
    }
    Ok(())
}
