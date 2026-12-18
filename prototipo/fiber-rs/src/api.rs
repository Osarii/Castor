//! Servidor HTTP loopback para Fiber en Rust (port de `server/app.mjs`).
//! Usa únicamente `std::net::TcpListener` (cero dependencias async pesadas).

use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{mpsc, Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::{thread, time::Duration};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::live_projects::LiveProjects;
use crate::runner::{EjecutorMision, LiveRunner};
use crate::security::{ApiError, Guard, CSRF_HEADER, MAX_BODY_BYTES};

pub struct EstadoApi {
    pub guard: Guard,
    pub projects: LiveProjects,
    pub runner: LiveRunner,
    pub sessions: HashMap<String, String>, // session_id -> owner
}

impl EstadoApi {
    pub fn nuevo(guard: Guard, projects: LiveProjects, runner: LiveRunner) -> Self {
        Self {
            guard,
            projects,
            runner,
            sessions: HashMap::new(),
        }
    }
}

struct SolicitudHttp {
    metodo: String,
    ruta: String,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

fn leer_linea_acotada(reader: &mut impl Read, total: &mut usize, inicio: std::time::Instant) -> Result<String, ApiError> {
    let mut linea = Vec::new();
    loop {
        if *total >= 16 * 1024 || inicio.elapsed() >= Duration::from_secs(5) {
            return Err(ApiError::new(413, "HEADERS_TOO_LARGE", "Cabeceras fuera de límite."));
        }
        let mut byte = [0];
        reader.read_exact(&mut byte).map_err(|_| ApiError::new(400, "BAD_REQUEST", "Solicitud incompleta."))?;
        *total += 1;
        linea.push(byte[0]);
        if byte[0] == b'\n' { break; }
    }
    String::from_utf8(linea).map_err(|_| ApiError::new(400, "BAD_REQUEST", "Cabecera inválida."))
}

fn leer_solicitud(stream: &mut impl Read) -> Result<SolicitudHttp, ApiError> {
    let mut reader = BufReader::new(stream);
    let inicio = std::time::Instant::now();
    let mut bytes_cabecera = 0;
    let primera = leer_linea_acotada(&mut reader, &mut bytes_cabecera, inicio)?;
    let partes: Vec<&str> = primera.split_whitespace().collect();
    if partes.len() < 2 {
        return Err(ApiError::new(400, "BAD_REQUEST", "Línea de solicitud inválida."));
    }
    let metodo = partes[0].to_string();
    let ruta = partes[1].split('?').next().unwrap_or("/").to_string();

    let mut headers = HashMap::new();
    let mut cantidad = 0;
    loop {
        let linea = leer_linea_acotada(&mut reader, &mut bytes_cabecera, inicio)?;
        let limpia = linea.trim_end_matches(&['\r', '\n'][..]);
        if limpia.is_empty() {
            break;
        }
        cantidad += 1;
        if cantidad > 64 { return Err(ApiError::new(413, "HEADERS_TOO_LARGE", "Demasiadas cabeceras.")); }
        let (k, v) = limpia.split_once(':').ok_or_else(|| ApiError::new(400, "BAD_REQUEST", "Cabecera inválida."))?;
        if headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string()).is_some() {
            return Err(ApiError::new(400, "BAD_REQUEST", "Cabecera duplicada."));
        }
    }

    let content_len: usize = headers
        .get("content-length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if content_len > MAX_BODY_BYTES {
        return Err(ApiError::new(413, "BODY_TOO_LARGE", "Cuerpo demasiado grande."));
    }
    let mut body = vec![0u8; content_len];
    let mut leidos = 0;
    while leidos < content_len {
        if inicio.elapsed() >= Duration::from_secs(5) { return Err(ApiError::new(400, "TIMEOUT", "Plazo agotado.")); }
        let n = reader.read(&mut body[leidos..]).map_err(|_| ApiError::new(400, "BODY_ERROR", "Error al leer el cuerpo."))?;
        if n == 0 { return Err(ApiError::new(400, "BODY_ERROR", "Cuerpo incompleto.")); }
        leidos += n;
    }

    Ok(SolicitudHttp {
        metodo,
        ruta,
        headers,
        body,
    })
}

fn escribir_json(
    stream: &mut impl Write,
    status: u16,
    valor: &Value,
    set_cookie: Option<&str>,
) {
    let texto = serde_json::to_string(valor).unwrap_or_else(|_| "{}".into());
    let razon = match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        421 => "Misdirected Request",
        422 => "Unprocessable Entity",
        _ => "Error",
    };
    let mut resp = format!(
        "HTTP/1.1 {status} {razon}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n",
        texto.len()
    );
    if let Some(cookie) = set_cookie {
        resp.push_str(&format!("Set-Cookie: {cookie}\r\n"));
    }
    resp.push_str("\r\n");
    resp.push_str(&texto);
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn escribir_sse(stream: &mut impl Write, eventos: &[crate::runner::EventoCorrida]) {
    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache, no-transform\r\nConnection: close\r\n\r\n: connected\n\n");
    for ev in eventos {
        if let Ok(j) = serde_json::to_string(ev) { let _ = writeln!(stream, "data: {j}\n"); }
    }
}

/// Emite eventos SSE incrementalmente desde un canal `mpsc::Receiver` hasta su cierre
/// (apto para corridas largas asíncronas).
pub fn escribir_sse_desde_canal(
    stream: &mut TcpStream,
    rx: mpsc::Receiver<crate::runner::EventoCorrida>,
) {
    let cab = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache, no-transform\r\nConnection: close\r\n\r\n: connected\n\n";
    if stream.write_all(cab.as_bytes()).is_err() {
        return;
    }
    let _ = stream.flush();
    for ev in rx {
        if let Ok(j) = serde_json::to_string(&ev) {
            if stream.write_all(format!("data: {j}\n\n").as_bytes()).is_err() {
                break;
            }
            let _ = stream.flush();
        }
    }
}

pub fn atender_conexion(mut stream: TcpStream, estado: Arc<Mutex<EstadoApi>>) {
    if stream.set_read_timeout(Some(Duration::from_secs(5))).is_err()
        || stream.set_write_timeout(Some(Duration::from_secs(5))).is_err() { return; }
    let req = match leer_solicitud(&mut stream) {
        Ok(r) => r,
        Err(e) => {
            escribir_json(
                &mut stream,
                e.status,
                &json!({ "error": e.code, "message": e.message }),
                None,
            );
            return;
        }
    };

    let mut respuesta = None;
    preparar_respuesta(req, estado, &mut respuesta);
    match respuesta {
        Some(Respuesta::Json(status, valor, cookie)) => escribir_json(&mut stream, status, &valor, cookie.as_deref()),
        Some(Respuesta::Eventos(eventos)) => escribir_sse(&mut stream, &eventos),
        None => {},
    }
}

enum Respuesta {
    Json(u16, Value, Option<String>),
    Eventos(Vec<crate::runner::EventoCorrida>),
}

fn preparar_json(salida: &mut Option<Respuesta>, status: u16, valor: Value, cookie: Option<&str>) {
    *salida = Some(Respuesta::Json(status, valor, cookie.map(str::to_owned)));
}

fn preparar_respuesta(req: SolicitudHttp, estado: Arc<Mutex<EstadoApi>>, mut stream: &mut Option<Respuesta>) {
    let host = req.headers.get("host").map(String::as_str);
    let origin = req.headers.get("origin").map(String::as_str);
    let cookie = req.headers.get("cookie").map(String::as_str);
    let csrf = req.headers.get(CSRF_HEADER).map(String::as_str);
    let content_type = req.headers.get("content-type").map(String::as_str);

    let mut st = match estado.lock() {
        Ok(g) => g,
        Err(_) => {
            preparar_json(&mut stream, 500, json!({ "error": "LOCK_ERROR" }), None);
            return;
        }
    };

    if req.metodo == "GET" && req.ruta == "/api/health" {
        preparar_json(&mut stream, 200, json!({ "ok": true, "engine": "fiber-rs" }), None);
        return;
    }

    if let Err(e) = st.guard.check_request(host, origin) {
        preparar_json(
            &mut stream,
            e.status,
            json!({ "error": e.code, "message": e.message }),
            None,
        );
        return;
    }

    if req.metodo == "GET" && req.ruta == "/api/bootstrap" {
        let (_cid, set_cookie, csrf_tok, paired) = st.guard.bootstrap(cookie);
        let auth = st.guard.operator_auth();
        preparar_json(
            &mut stream,
            200,
            json!({
                "csrf": csrf_tok,
                "paired": paired,
                "operator_auth": auth,
                "operator_actions": ["approve-plan", "next", "verify"],
            }),
            set_cookie.as_deref(),
        );
        return;
    }

    if req.metodo == "GET" {
        let cid = match st.guard.client_from_cookie(cookie) {
            Some(c) => c,
            None => {
                preparar_json(
                    &mut stream,
                    401,
                    json!({ "error": "CLIENT_REQUIRED", "message": "Cliente requerido." }),
                    None,
                );
                return;
            }
        };

        if req.ruta == "/api/live-projects" {
            preparar_json(&mut stream, 200, json!({ "projects": st.projects.listar() }), None);
            return;
        }

        if let Some(resto) = req.ruta.strip_prefix("/api/runs/") {
            if let Some(run_id) = resto.strip_suffix("/events") {
                match st.runner.obtener_corrida(run_id) {
                    Some(run) if run.owner == cid => {
                        let evs = run.events;
                        drop(st);
                        *stream = Some(Respuesta::Eventos(evs));
                        return;
                    }
                    _ => {
                        preparar_json(
                            &mut stream,
                            404,
                            json!({ "error": "RUN_NOT_FOUND", "message": "La ejecución no existe." }),
                            None,
                        );
                        return;
                    }
                }
            }
        }

        preparar_json(&mut stream, 404, json!({ "error": "NOT_FOUND" }), None);
        return;
    }

    if req.metodo != "POST" {
        preparar_json(&mut stream, 405, json!({ "error": "METHOD_NOT_ALLOWED" }), None);
        return;
    }

    let cid = match st.guard.require_mutation(origin, cookie, csrf, content_type) {
        Ok(c) => c,
        Err(e) => {
            preparar_json(
                &mut stream,
                e.status,
                json!({ "error": e.code, "message": e.message }),
                None,
            );
            return;
        }
    };

    let body: Value = if req.body.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice(&req.body) {
            Ok(v) => v,
            Err(_) => {
                preparar_json(&mut stream, 400, json!({ "error": "JSON_INVALID" }), None);
                return;
            }
        }
    };

    if req.ruta == "/api/pair" {
        let code = body.get("code").and_then(Value::as_str).unwrap_or("");
        match st.guard.pair(&cid, code) {
            Ok(()) => preparar_json(&mut stream, 200, json!({ "paired": true }), None),
            Err(e) => preparar_json(
                &mut stream,
                e.status,
                json!({ "error": e.code, "message": e.message }),
                None,
            ),
        }
        return;
    }

    if req.ruta == "/api/sessions/open" {
        let sid = Uuid::new_v4().to_string();
        st.sessions.insert(sid.clone(), cid);
        preparar_json(
            &mut stream,
            201,
            json!({ "outcome": "CREATED", "session": { "id": sid }, "grants": [], "provider_invocations": 0 }),
            None,
        );
        return;
    }

    if req.ruta == "/api/live-projects" {
        if let Err(e) = st.guard.require_operator(&cid) {
            preparar_json(&mut stream, e.status, json!({ "error": e.code }), None);
            return;
        }
        let nombre = body.get("name").and_then(Value::as_str).unwrap_or("");
        let mut proyectos = st.projects.para_creacion();
        drop(st);
        let resultado = proyectos.crear(nombre);
        if let Ok(p) = &resultado {
            let Ok(mut st) = estado.lock() else { preparar_json(&mut stream, 500, json!({"error":"LOCK_ERROR"}), None); return; };
            st.projects.registrar(p.clone());
        }
        match resultado {
            Ok(p) => preparar_json(&mut stream, 201, json!({ "project": p }), None),
            Err(e) => preparar_json(&mut stream, 422, json!({ "error": e }), None),
        }
        return;
    }

    if let Some(resto) = req.ruta.strip_prefix("/api/sessions/") {
        if let Some(session_id) = resto.strip_suffix("/runs") {
            if st.sessions.get(session_id).map(String::as_str) != Some(cid.as_str()) {
                preparar_json(&mut stream, 404, json!({ "error": "SESSION_NOT_FOUND" }), None);
                return;
            }
            if let Err(e) = st.guard.require_operator(&cid) {
                preparar_json(&mut stream, e.status, json!({ "error": e.code, "message": e.message }), None);
                return;
            }
            let project_id = match body.get("project_id").and_then(Value::as_str) {
                Some(id) => id,
                None => {
                    preparar_json(&mut stream, 400, json!({ "error": "PROJECT_REQUIRED" }), None);
                    return;
                }
            };
            let texto = body.get("text").and_then(Value::as_str).unwrap_or("").trim();
            if texto.is_empty() || texto.chars().count() > 2000 {
                preparar_json(&mut stream, 400, json!({ "error": "TEXT_INVALID" }), None);
                return;
            }

            match st.runner.iniciar_mision(&cid, project_id, texto) {
                Ok(run) => {
                    let inv = st.runner.total_invocaciones();
                    preparar_json(
                        &mut stream,
                        202,
                        json!({
                            "run_id": run.id,
                            "status": run.status,
                            "project_id": run.project_id,
                            "provider_invocations": inv,
                        }),
                        None,
                    );
                }
                Err(e) => preparar_json(&mut stream, 422, json!({ "error": e }), None),
            }
            return;
        }
    }

    if let Some(resto) = req.ruta.strip_prefix("/api/runs/") {
        if let Some(run_id) = resto.strip_suffix("/cancel") {
            if let Err(e) = st.guard.require_operator(&cid) {
                preparar_json(
                    &mut stream,
                    e.status,
                    json!({ "error": e.code, "message": e.message }),
                    None,
                );
                return;
            }
            if st.runner.cancelar_mision(run_id, &cid) {
                preparar_json(
                    &mut stream,
                    200,
                    json!({ "run_id": run_id, "status": "CANCELLED", "provider_invocations": st.runner.total_invocaciones() }),
                    None,
                );
            } else {
                preparar_json(&mut stream, 409, json!({ "error": "RUN_NOT_ACTIVE" }), None);
            }
            return;
        }
    }

    preparar_json(&mut stream, 404, json!({ "error": "NOT_FOUND" }), None);
}

static CONEXIONES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn lanzar_conexion(stream: TcpStream, estado: Arc<Mutex<EstadoApi>>) {
    if CONEXIONES.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| (n < 32).then_some(n + 1)).is_err() { return; }
    struct Conexion;
    impl Drop for Conexion { fn drop(&mut self) { CONEXIONES.fetch_sub(1, Ordering::Relaxed); } }
    let conexion = Conexion;
    let _ = thread::Builder::new().spawn(move || {
        let _conexion = conexion;
        atender_conexion(stream, estado);
    });
}

/// Inicia el servidor HTTP loopback y devuelve `(dirección_real, listener)`.
pub fn enlazar_loopback(puerto: u16) -> Result<(SocketAddr, TcpListener), String> {
    let listener = TcpListener::bind(("127.0.0.1", puerto))
        .map_err(|e| format!("API_BIND_FAILED: no se pudo enlazar 127.0.0.1:{puerto}: {e}"))?;
    let addr = listener
        .local_addr()
        .map_err(|e| format!("API_LOCAL_ADDR: {e}"))?;
    Ok((addr, listener))
}

pub struct ServidorFiber {
    addr: SocketAddr,
    parar: Arc<AtomicBool>,
    hilo: Option<thread::JoinHandle<()>>,
}

impl Drop for ServidorFiber {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(200));
        if let Some(hilo) = self.hilo.take() {
            let _ = hilo.join();
        }
    }
}

pub fn servir_hasta_parar(
    listener: TcpListener,
    estado: Arc<Mutex<EstadoApi>>,
) -> Result<ServidorFiber, String> {
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    listener.set_nonblocking(false).map_err(|e| e.to_string())?;
    let parar = Arc::new(AtomicBool::new(false));
    let senal = parar.clone();
    let hilo = thread::spawn(move || {
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    if senal.load(Ordering::SeqCst) {
                        break;
                    }
                    let estado = estado.clone();
                    lanzar_conexion(stream, estado);
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });
    Ok(ServidorFiber { addr, parar, hilo: Some(hilo) })
}

/// Helper para crear un `EstadoApi` listo para pruebas o servidor.
pub fn crear_estado_api(
    puerto: u16,
    data_dir: std::path::PathBuf,
    pairing_code: String,
    operator_bypass: bool,
    ejecutor: Arc<dyn EjecutorMision>,
) -> Result<Arc<Mutex<EstadoApi>>, String> {
    let origin = format!("http://127.0.0.1:{puerto}");
    let guard = Guard::nuevo(vec![origin], pairing_code, operator_bypass)?;
    let projects = LiveProjects::nuevo(data_dir.clone());
    let runner = LiveRunner::nuevo(data_dir, ejecutor);
    Ok(Arc::new(Mutex::new(EstadoApi::nuevo(guard, projects, runner))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::{EvidenciaCorrida, ReciboInvocacion};
    use std::sync::atomic::AtomicBool;
    use std::thread;
    use std::time::{Duration, Instant};

    struct EjecutorFalso;
    impl EjecutorMision for EjecutorFalso {
        fn ejecutar(
            &self,
            run_id: &str,
            project_id: &str,
            objetivo: &str,
            _cancelado: &Arc<AtomicBool>,
        ) -> Result<EvidenciaCorrida, String> {
            Ok(EvidenciaCorrida {
                file_diffs: vec![],
                before_capture_id: None,
                after_capture_id: None,
                run_id: run_id.to_string(),
                project_id: project_id.to_string(),
                mode: "mission".into(),
                status: "VERIFIED".into(),
                objective: objetivo.to_string(),
                changed_files: vec!["src/demo.js".into()],
                provider_invocations: 4,
                receipts: vec![ReciboInvocacion {
                    agent: "codex".into(),
                    role: "implementer".into(),
                    executable: "fake-codex".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: None,
                    end_ms: None,
                    uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None,
                }],
                audit_verdict: Some("PASS".into()),
                reason: None,
                error: None,
                extra: json!({}),
            })
        }
    }

    fn http_raw(addr: SocketAddr, req: &str) -> String {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn cabeceras_acotadas_sin_socket() {
        let inicio = std::time::Instant::now();
        assert!(leer_linea_acotada(&mut std::io::Cursor::new(vec![b'a'; 17000]), &mut 0, inicio).is_err());
        assert_eq!(leer_linea_acotada(&mut std::io::Cursor::new(b"Host: local\r\n"), &mut 0, inicio).unwrap(), "Host: local\r\n");
        let cabeceras = (0..64).map(|i| format!("x-{i}: valor\r\n")).collect::<String>();
        assert!(leer_solicitud(&mut std::io::Cursor::new(format!("GET / HTTP/1.1\r\n{cabeceras}\r\n"))).is_ok());
        for request in [
            format!("GET / HTTP/1.1\r\n{cabeceras}extra: valor\r\n\r\n"),
            "GET / HTTP/1.1\r\nHost: local\r\nhOsT: otro\r\n\r\n".into(),
            "POST / HTTP/1.1\r\nContent-Length: 16385\r\n\r\n".into(),
            "GET / HTTP/1.1\r\nHost: local\r\n".into(),
        ] {
            assert!(leer_solicitud(&mut std::io::Cursor::new(request)).is_err());
        }
    }

    #[test]
    fn crear_proyectos_y_cualquier_modo_exigen_operador() {
        let dir = std::env::temp_dir().join(format!("api-auth-{}", Uuid::new_v4()));
        let estado = crear_estado_api(4327, dir.clone(), "ABCD-EFGH".into(), false, Arc::new(EjecutorFalso)).unwrap();
        let (cid, _, csrf, _) = estado.lock().unwrap().guard.bootstrap(None);
        estado.lock().unwrap().sessions.insert("sesion".into(), cid.clone());
        for (ruta, body) in [
            ("/api/live-projects", json!({"name":"denegado"})),
            ("/api/sessions/sesion/runs", json!({"project_id":"p", "text":"objetivo"})),
            ("/api/sessions/sesion/runs", json!({"project_id":"p", "text":"objetivo", "mode":"single"})),
            ("/api/sessions/sesion/runs", json!({"project_id":"p", "text":"objetivo", "mode":"mission"})),
        ] {
            let req = SolicitudHttp {
                metodo: "POST".into(), ruta: ruta.into(), body: serde_json::to_vec(&body).unwrap(),
                headers: HashMap::from([
                    ("host".into(), "127.0.0.1:4327".into()),
                    ("origin".into(), "http://127.0.0.1:4327".into()),
                    ("cookie".into(), format!("orch_cid={cid}")),
                    (CSRF_HEADER.into(), csrf.clone()),
                    ("content-type".into(), "application/json".into()),
                ]),
            };
            let mut respuesta = None;
            preparar_respuesta(req, estado.clone(), &mut respuesta);
            let Some(Respuesta::Json(status, body, _)) = respuesta else { panic!("Respuesta JSON requerida"); };
            assert_eq!(status, 403);
            assert_eq!(body["error"], "PAIRING_REQUIRED");
        }
        assert!(!dir.exists());
    }

    #[test]
    fn flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse() {
        let (addr, listener) = enlazar_loopback(0).unwrap();
        let dir = std::env::temp_dir().join(format!("fiber-rs-api-{}", Uuid::new_v4()));
        let estado = crear_estado_api(
            addr.port(),
            dir.clone(),
            "ABCD-EFGH".into(),
            true,
            Arc::new(EjecutorFalso),
        )
        .unwrap();

        let st_hilo = estado.clone();
        thread::spawn(move || {
            for stream in listener.incoming().take(5).flatten() {
                atender_conexion(stream, st_hilo.clone());
            }
        });

        let host = format!("127.0.0.1:{}", addr.port());
        let origin = format!("http://{host}");

        // 1. Bootstrap
        let r_boot = http_raw(
            addr,
            &format!("GET /api/bootstrap HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        );
        assert!(r_boot.starts_with("HTTP/1.1 200 OK"));
        let cookie_line = r_boot
            .lines()
            .find(|l| l.to_ascii_lowercase().starts_with("set-cookie:"))
            .unwrap();
        let cookie = cookie_line
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .split(';')
            .next()
            .unwrap()
            .to_string();
        let body_boot: Value = serde_json::from_str(r_boot.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let csrf = body_boot["csrf"].as_str().unwrap().to_string();
        assert_eq!(body_boot["paired"], Value::Bool(true));

        // 2. Abrir sesión
        let r_ses = http_raw(
            addr,
            &format!(
                "POST /api/sessions/open HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nCookie: {cookie}\r\n{CSRF_HEADER}: {csrf}\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{{}}"
            ),
        );
        assert!(r_ses.starts_with("HTTP/1.1 201 Created"));
        let body_ses: Value = serde_json::from_str(r_ses.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let sid = body_ses["session"]["id"].as_str().unwrap().to_string();

        // 3. Crear proyecto desechable
        let payload_proj = r#"{"name":"quimera-test"}"#;
        let r_proj = http_raw(
            addr,
            &format!(
                "POST /api/live-projects HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nCookie: {cookie}\r\n{CSRF_HEADER}: {csrf}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{payload_proj}",
                payload_proj.len()
            ),
        );
        assert!(r_proj.starts_with("HTTP/1.1 201 Created"));
        let body_proj: Value = serde_json::from_str(r_proj.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let pid = body_proj["project"]["id"].as_str().unwrap().to_string();

        // 4. Iniciar misión (con ejecutor falso)
        let payload_run = format!(r#"{{"text":"Probar flujo","project_id":"{pid}","mode":"mission"}}"#);
        let r_run = http_raw(
            addr,
            &format!(
                "POST /api/sessions/{sid}/runs HTTP/1.1\r\nHost: {host}\r\nOrigin: {origin}\r\nCookie: {cookie}\r\n{CSRF_HEADER}: {csrf}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{payload_run}",
                payload_run.len()
            ),
        );
        assert!(r_run.starts_with("HTTP/1.1 202 Accepted"));
        let body_run: Value = serde_json::from_str(r_run.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let run_id = body_run["run_id"].as_str().unwrap().to_string();
        assert_eq!(body_run["status"], "RUNNING");

        // El SSE devuelve una instantánea: esperar la finalización, no un plazo fijo.
        let limite = Instant::now() + Duration::from_secs(5);
        loop {
            let corrida = estado.lock().unwrap().runner.obtener_corrida(&run_id).unwrap();
            if corrida.status != "RUNNING" {
                assert_eq!(corrida.status, "VERIFIED");
                break;
            }
            assert!(Instant::now() < limite, "La corrida {run_id} no terminó: {corrida:?}");
            thread::sleep(Duration::from_millis(5));
        }

        // 5. Leer SSE de eventos
        let r_sse = http_raw(
            addr,
            &format!("GET /api/runs/{run_id}/events HTTP/1.1\r\nHost: {host}\r\nCookie: {cookie}\r\n\r\n"),
        );
        assert!(r_sse.contains("text/event-stream"));
        assert!(r_sse.contains("VERIFIED"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
