//! Servidor HTTP loopback para Fiber en Rust (port de `server/app.mjs`).
//! Usa únicamente `std::net::TcpListener` (cero dependencias async pesadas).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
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

fn leer_solicitud(stream: &mut TcpStream) -> Result<SolicitudHttp, ApiError> {
    let mut reader = BufReader::new(stream.try_clone().map_err(|_| {
        ApiError::new(500, "IO_ERROR", "No se pudo clonar el socket.")
    })?);
    let mut primera = String::new();
    reader
        .read_line(&mut primera)
        .map_err(|_| ApiError::new(400, "BAD_REQUEST", "Solicitud inválida."))?;
    let partes: Vec<&str> = primera.split_whitespace().collect();
    if partes.len() < 2 {
        return Err(ApiError::new(400, "BAD_REQUEST", "Línea de solicitud inválida."));
    }
    let metodo = partes[0].to_string();
    let ruta = partes[1].split('?').next().unwrap_or("/").to_string();

    let mut headers = HashMap::new();
    loop {
        let mut linea = String::new();
        reader
            .read_line(&mut linea)
            .map_err(|_| ApiError::new(400, "BAD_REQUEST", "Error leyendo cabeceras."))?;
        let limpia = linea.trim_end_matches(&['\r', '\n'][..]);
        if limpia.is_empty() {
            break;
        }
        if let Some((k, v)) = limpia.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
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
    if content_len > 0 {
        reader
            .read_exact(&mut body)
            .map_err(|_| ApiError::new(400, "BODY_ERROR", "Error al leer el cuerpo."))?;
    }

    Ok(SolicitudHttp {
        metodo,
        ruta,
        headers,
        body,
    })
}

fn escribir_json(
    stream: &mut TcpStream,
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

fn escribir_sse(stream: &mut TcpStream, eventos: &[crate::runner::EventoCorrida]) {
    let (tx, rx) = mpsc::channel();
    for ev in eventos {
        let _ = tx.send(ev.clone());
    }
    drop(tx);
    escribir_sse_desde_canal(stream, rx);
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

    let host = req.headers.get("host").map(String::as_str);
    let origin = req.headers.get("origin").map(String::as_str);
    let cookie = req.headers.get("cookie").map(String::as_str);
    let csrf = req.headers.get(CSRF_HEADER).map(String::as_str);
    let content_type = req.headers.get("content-type").map(String::as_str);

    let mut st = match estado.lock() {
        Ok(g) => g,
        Err(_) => {
            escribir_json(&mut stream, 500, &json!({ "error": "LOCK_ERROR" }), None);
            return;
        }
    };

    if req.metodo == "GET" && req.ruta == "/api/health" {
        escribir_json(&mut stream, 200, &json!({ "ok": true, "engine": "fiber-rs" }), None);
        return;
    }

    if let Err(e) = st.guard.check_request(host, origin) {
        escribir_json(
            &mut stream,
            e.status,
            &json!({ "error": e.code, "message": e.message }),
            None,
        );
        return;
    }

    if req.metodo == "GET" && req.ruta == "/api/bootstrap" {
        let (_cid, set_cookie, csrf_tok, paired) = st.guard.bootstrap(cookie);
        let auth = st.guard.operator_auth();
        escribir_json(
            &mut stream,
            200,
            &json!({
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
                escribir_json(
                    &mut stream,
                    401,
                    &json!({ "error": "CLIENT_REQUIRED", "message": "Cliente requerido." }),
                    None,
                );
                return;
            }
        };

        if req.ruta == "/api/live-projects" {
            escribir_json(&mut stream, 200, &json!({ "projects": st.projects.listar() }), None);
            return;
        }

        if let Some(resto) = req.ruta.strip_prefix("/api/runs/") {
            if let Some(run_id) = resto.strip_suffix("/events") {
                match st.runner.obtener_corrida(run_id) {
                    Some(run) if run.owner == cid => {
                        let evs = run.events.clone();
                        drop(st);
                        escribir_sse(&mut stream, &evs);
                        return;
                    }
                    _ => {
                        escribir_json(
                            &mut stream,
                            404,
                            &json!({ "error": "RUN_NOT_FOUND", "message": "La ejecución no existe." }),
                            None,
                        );
                        return;
                    }
                }
            }
        }

        escribir_json(&mut stream, 404, &json!({ "error": "NOT_FOUND" }), None);
        return;
    }

    if req.metodo != "POST" {
        escribir_json(&mut stream, 405, &json!({ "error": "METHOD_NOT_ALLOWED" }), None);
        return;
    }

    let cid = match st.guard.require_mutation(origin, cookie, csrf, content_type) {
        Ok(c) => c,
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

    let body: Value = if req.body.is_empty() {
        json!({})
    } else {
        match serde_json::from_slice(&req.body) {
            Ok(v) => v,
            Err(_) => {
                escribir_json(&mut stream, 400, &json!({ "error": "JSON_INVALID" }), None);
                return;
            }
        }
    };

    if req.ruta == "/api/pair" {
        let code = body.get("code").and_then(Value::as_str).unwrap_or("");
        match st.guard.pair(&cid, code) {
            Ok(()) => escribir_json(&mut stream, 200, &json!({ "paired": true }), None),
            Err(e) => escribir_json(
                &mut stream,
                e.status,
                &json!({ "error": e.code, "message": e.message }),
                None,
            ),
        }
        return;
    }

    if req.ruta == "/api/sessions/open" {
        let sid = Uuid::new_v4().to_string();
        st.sessions.insert(sid.clone(), cid);
        escribir_json(
            &mut stream,
            201,
            &json!({ "outcome": "CREATED", "session": { "id": sid }, "grants": [], "provider_invocations": 0 }),
            None,
        );
        return;
    }

    if req.ruta == "/api/live-projects" {
        let nombre = body.get("name").and_then(Value::as_str).unwrap_or("");
        match st.projects.crear(nombre) {
            Ok(p) => escribir_json(&mut stream, 201, &json!({ "project": p }), None),
            Err(e) => escribir_json(&mut stream, 422, &json!({ "error": e }), None),
        }
        return;
    }

    if let Some(resto) = req.ruta.strip_prefix("/api/sessions/") {
        if let Some(session_id) = resto.strip_suffix("/runs") {
            if st.sessions.get(session_id).map(String::as_str) != Some(cid.as_str()) {
                escribir_json(&mut stream, 404, &json!({ "error": "SESSION_NOT_FOUND" }), None);
                return;
            }
            let mode = body.get("mode").and_then(Value::as_str).unwrap_or("single");
            if mode != "single" {
                if let Err(e) = st.guard.require_operator(&cid) {
                    escribir_json(
                        &mut stream,
                        e.status,
                        &json!({ "error": e.code, "message": e.message }),
                        None,
                    );
                    return;
                }
            }
            let project_id = match body.get("project_id").and_then(Value::as_str) {
                Some(id) => id,
                None => {
                    escribir_json(&mut stream, 400, &json!({ "error": "PROJECT_REQUIRED" }), None);
                    return;
                }
            };
            let texto = body.get("text").and_then(Value::as_str).unwrap_or("").trim();
            if texto.is_empty() || texto.chars().count() > 2000 {
                escribir_json(&mut stream, 400, &json!({ "error": "TEXT_INVALID" }), None);
                return;
            }

            match st.runner.iniciar_mision(&cid, project_id, texto) {
                Ok(run) => {
                    let inv = st.runner.total_invocaciones();
                    escribir_json(
                        &mut stream,
                        202,
                        &json!({
                            "run_id": run.id,
                            "status": run.status,
                            "project_id": run.project_id,
                            "provider_invocations": inv,
                        }),
                        None,
                    );
                }
                Err(e) => escribir_json(&mut stream, 422, &json!({ "error": e }), None),
            }
            return;
        }
    }

    if let Some(resto) = req.ruta.strip_prefix("/api/runs/") {
        if let Some(run_id) = resto.strip_suffix("/cancel") {
            if let Err(e) = st.guard.require_operator(&cid) {
                escribir_json(
                    &mut stream,
                    e.status,
                    &json!({ "error": e.code, "message": e.message }),
                    None,
                );
                return;
            }
            if st.runner.cancelar_mision(run_id, &cid) {
                escribir_json(
                    &mut stream,
                    200,
                    &json!({ "run_id": run_id, "status": "CANCELLED", "provider_invocations": st.runner.total_invocaciones() }),
                    None,
                );
            } else {
                escribir_json(&mut stream, 409, &json!({ "error": "RUN_NOT_ACTIVE" }), None);
            }
            return;
        }
    }

    escribir_json(&mut stream, 404, &json!({ "error": "NOT_FOUND" }), None);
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
    parar: Arc<AtomicBool>,
    hilo: Option<thread::JoinHandle<()>>,
}

impl Drop for ServidorFiber {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(hilo) = self.hilo.take() {
            let _ = hilo.join();
        }
    }
}

pub fn servir_hasta_parar(
    listener: TcpListener,
    estado: Arc<Mutex<EstadoApi>>,
) -> Result<ServidorFiber, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let parar = Arc::new(AtomicBool::new(false));
    let senal = parar.clone();
    let hilo = thread::spawn(move || {
        while !senal.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let estado = estado.clone();
                    thread::spawn(move || atender_conexion(stream, estado));
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50));
                }
                Err(_) => break,
            }
        }
    });
    Ok(ServidorFiber { parar, hilo: Some(hilo) })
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
                    uso: None, modelo: None, fecha_ms: None,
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
