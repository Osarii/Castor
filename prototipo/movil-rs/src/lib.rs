//! Puerta privada para la app de iPhone.
//!
//! Escucha únicamente en la dirección de Tailscale, que cifra el trayecto de extremo a extremo, y solo
//! mientras exista un teléfono vinculado o un código vigente. Ofrece lectura y una lista cerrada de acciones.

pub mod dispositivos;
pub mod red;

use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Path as Ruta, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use dispositivos::{Acceso, Dispositivos, SolicitudVisible, TelefonoVisible};

pub const PUERTO: u16 = 8790;
const MAX_CUERPO: usize = 4 * 1024;
/// Solo para las rutas que reciben un texto escrito por la persona.
const MAX_CUERPO_TEXTO: usize = 8 * 1024;
pub const MAX_RESPUESTA: usize = 900;
pub const MAX_PREGUNTA: usize = 1000;

pub type Futuro<T> = Pin<Box<dyn Future<Output = T> + Send>>;

/// Lo que la app de escritorio ofrece al teléfono.
pub trait Motor: Send + Sync + 'static {
    fn listar(&self) -> Futuro<Result<Value, String>>;
    fn detalle(&self, id: String) -> Futuro<Result<Option<Value>, String>>;
    fn fase(&self, proyecto: String, fase: String) -> Futuro<Result<Option<Value>, String>>;
    /// Imagen PNG de la fase. `cual` es «antes», «despues» o «movil».
    fn captura(&self, proyecto: String, fase: String, cual: String) -> Futuro<Result<Option<Vec<u8>>, String>>;
    fn actuar(&self, pedido: Pedido) -> Futuro<Result<(), Rechazo>>;
    fn cuotas(&self) -> Futuro<Result<Value, String>>;
    /// Consulta de solo lectura a la IA sobre una fase. Gasta cuota.
    fn preguntar(&self, consulta: Consulta) -> Futuro<Result<String, Rechazo>>;
    fn responder(&self, respuesta: Respuesta) -> Futuro<Result<(), Rechazo>>;
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Pedido {
    #[serde(skip)]
    pub proyecto: String,
    pub accion: String,
    #[serde(default)]
    pub fase: Option<String>,
    /// El teléfono lo envía después del gesto de confirmación.
    pub confirmado: bool,
}

/// Respuesta a la pregunta de un agente. `mision` impide contestar una pregunta que ya cambió.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Respuesta {
    #[serde(skip)]
    pub proyecto: String,
    pub fase: String,
    pub mision: String,
    pub respuesta: String,
    pub confirmado: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Consulta {
    #[serde(skip)]
    pub proyecto: String,
    pub fase: String,
    pub pregunta: String,
    pub confirmado: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rechazo { NoDisponible(String), Fallo(String) }

/// Estado que muestra la pantalla «Vincular teléfono» de la Mac.
#[derive(Clone, Debug, Serialize)]
pub struct EstadoPuerta {
    /// Falta cuando Tailscale está apagado.
    pub direccion: Option<String>,
    pub abierta: bool,
    pub error: Option<String>,
    pub segundos_codigo: Option<u64>,
    pub solicitud: Option<SolicitudVisible>,
    pub telefonos: Vec<TelefonoVisible>,
    pub acceso_github: bool,
    pub equipo: String,
}

/// Datos de la sesión actual de Supabase en la Mac para aceptar teléfonos de la misma cuenta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SesionCuenta {
    pub usuario_id: String,
    pub supabase_url: String,
    pub supabase_anon_key: String,
}

fn ruta_acceso_github(registro: &Path) -> std::path::PathBuf {
    registro.with_file_name("acceso_github.json")
}

/// Si el archivo no existe, el acceso queda encendido. Si está dañado o no se puede leer, queda apagado.
fn leer_acceso_github(ruta: &Path) -> bool {
    match std::fs::read(ruta) {
        Ok(b) => serde_json::from_slice::<Value>(&b)
            .ok()
            .and_then(|v| v.get("activo").and_then(Value::as_bool))
            .unwrap_or(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(_) => false,
    }
}

fn guardar_acceso_github(ruta: &Path, activo: bool) -> Result<(), String> {
    let fallo = |e: std::io::Error| format!("No se pudo guardar la configuración de GitHub: {e}");
    if let Some(d) = ruta.parent() { std::fs::create_dir_all(d).map_err(fallo)?; }
    let temporal = ruta.with_extension("tmp");
    let mut opciones = std::fs::OpenOptions::new();
    opciones.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    let mut archivo = opciones.open(&temporal).map_err(fallo)?;
    let cuerpo = serde_json::to_vec(&json!({ "activo": activo })).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut archivo, &cuerpo).map_err(fallo)?;
    archivo.sync_all().map_err(fallo)?;
    std::fs::rename(temporal, ruta).map_err(fallo)
}

struct ConfigCuenta {
    acceso_github: bool,
    ruta_acceso: std::path::PathBuf,
    sesion: Option<SesionCuenta>,
    intentos: Vec<std::time::Instant>,
    al_vincular: Option<Arc<dyn Fn(String) + Send + Sync>>,
}

impl ConfigCuenta {
    fn abrir(ruta_acceso: std::path::PathBuf) -> Self {
        let acceso_github = leer_acceso_github(&ruta_acceso);
        Self { acceso_github, ruta_acceso, sesion: None, intentos: vec![], al_vincular: None }
    }

    fn permite_vincular(&self) -> bool { self.acceso_github && self.sesion.is_some() }

    fn registrar_intento(&mut self) -> bool {
        let ahora = std::time::Instant::now();
        self.intentos.retain(|t| ahora.duration_since(*t) < Duration::from_secs(60));
        if self.intentos.len() >= 5 { return false; }
        self.intentos.push(ahora);
        true
    }
}

#[derive(Default)]
struct Escucha { direccion: Option<Ipv4Addr>, abierta: bool, error: Option<String> }

#[derive(Clone)]
pub struct Puerta {
    equipo: Arc<str>,
    dispositivos: Arc<Mutex<Dispositivos>>,
    escucha: Arc<Mutex<Escucha>>,
    cuenta: Arc<Mutex<ConfigCuenta>>,
    turno_cuenta: Arc<tokio::sync::Semaphore>,
    motor: Arc<dyn Motor>,
    aviso: Arc<tokio::sync::Notify>,
}

fn tomar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

impl Puerta {
    pub fn nueva(registro: &Path, equipo: &str, motor: Arc<dyn Motor>) -> Result<Self, String> {
        Ok(Self {
            equipo: equipo.into(),
            dispositivos: Arc::new(Mutex::new(Dispositivos::abrir(registro)?)),
            escucha: Arc::default(),
            cuenta: Arc::new(Mutex::new(ConfigCuenta::abrir(ruta_acceso_github(registro)))),
            turno_cuenta: Arc::new(tokio::sync::Semaphore::new(1)),
            motor,
            aviso: Arc::default(),
        })
    }

    pub fn configurar_cuenta(&self, sesion: Option<SesionCuenta>) {
        tomar(&self.cuenta).sesion = sesion;
        self.aviso.notify_one();
    }

    pub fn configurar_acceso_github(&self, activo: bool) -> Result<(), String> {
        let mut cfg = tomar(&self.cuenta);
        let guardado = guardar_acceso_github(&cfg.ruta_acceso, activo);
        if !activo || guardado.is_ok() {
            cfg.acceso_github = activo;
        }
        drop(cfg);
        self.aviso.notify_one();
        guardado
    }

    pub fn al_vincular_github(&self, f: Arc<dyn Fn(String) + Send + Sync>) {
        tomar(&self.cuenta).al_vincular = Some(f);
    }

    pub fn necesita_puerta(&self) -> bool {
        tomar(&self.dispositivos).necesita_puerta() || tomar(&self.cuenta).permite_vincular()
    }

    /// Contenido del QR: `quimera:<ip>:<puerto>#<código>`. Ocupa como máximo los 53 bytes del generador local.
    pub fn crear_codigo(&self) -> Result<String, String> {
        let ip = red::direccion_tailscale().ok_or("Abrí Tailscale en esta Mac y volvé a intentarlo.")?;
        Ok(self.crear_codigo_para(ip))
    }

    pub fn crear_codigo_para(&self, ip: Ipv4Addr) -> String {
        let codigo = tomar(&self.dispositivos).crear_codigo();
        self.aviso.notify_one();
        format!("quimera:{ip}:{PUERTO}#{codigo}")
    }

    pub fn olvidar_codigo(&self) { tomar(&self.dispositivos).olvidar_codigo(); }
    pub fn aprobar(&self, id: &str) -> Result<(), String> { tomar(&self.dispositivos).aprobar(id) }
    pub fn rechazar(&self, id: &str) { tomar(&self.dispositivos).rechazar(id); }
    pub fn quitar(&self, id: &str) -> Result<(), String> { tomar(&self.dispositivos).quitar(id) }

    pub fn estado(&self) -> EstadoPuerta {
        let direccion = red::direccion_tailscale().map(|ip| ip.to_string());
        let (abierta, error) = { let e = tomar(&self.escucha); (e.abierta, e.error.clone()) };
        let acceso_github = tomar(&self.cuenta).acceso_github;
        let mut d = tomar(&self.dispositivos);
        EstadoPuerta { direccion, abierta, error, segundos_codigo: d.codigo_vigente(), solicitud: d.solicitud(), telefonos: d.telefonos(), acceso_github, equipo: self.equipo.to_string() }
    }

    pub fn router(&self) -> Router {
        Router::new()
            .route("/v1/estado", get(estado))
            .route("/v1/cuotas", get(cuotas))
            .route("/v1/proyectos", get(proyectos))
            .route("/v1/proyectos/{id}", get(proyecto))
            .route("/v1/proyectos/{id}/fases/{fase}", get(fase))
            .route("/v1/proyectos/{id}/fases/{fase}/capturas/{cual}", get(captura))
            .route("/v1/proyectos/{id}/acciones", post(actuar))
            .route("/v1/proyectos/{id}/respuestas", post(responder).layer(DefaultBodyLimit::max(MAX_CUERPO_TEXTO)))
            .route("/v1/proyectos/{id}/preguntas", post(preguntar).layer(DefaultBodyLimit::max(MAX_CUERPO_TEXTO)))
            .route("/v1/vinculo", delete(desvincular))
            .route_layer(middleware::from_fn_with_state(self.clone(), autorizar))
            .route("/v1/vincular", post(vincular))
            .route("/v1/vincular-cuenta", post(vincular_cuenta))
            .fallback(|| async { fallo(StatusCode::NOT_FOUND, "no_existe", "No existe.") })
            .layer(DefaultBodyLimit::max(MAX_CUERPO))
            .layer(middleware::from_fn(cabeceras))
            .with_state(self.clone())
    }

    /// Abre y cierra la puerta según haga falta. No termina.
    /// Puerta de la Quimera de prueba: solo en debug, solo en esta Mac y con su propio puerto.
    /// Escribe el código en `archivo` y aprueba al que lo use, porque ahí todos los datos son una copia.
    #[cfg(debug_assertions)]
    pub async fn atender_prueba(self, puerto: u16, archivo: std::path::PathBuf) -> std::io::Result<()> {
        let oyente = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, puerto)).await?;
        let puerto = oyente.local_addr()?.port();
        let codigo = self.crear_codigo_para(Ipv4Addr::LOCALHOST).replace(&format!(":{PUERTO}#"), &format!(":{puerto}#"));
        std::fs::write(archivo, codigo)?;
        let puerta = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                if let Some(s) = puerta.estado().solicitud { let _ = puerta.aprobar(&s.id); }
            }
        });
        axum::serve(oyente, self.router()).await
    }

    pub async fn mantener(self) {
        loop {
            let destino = if self.necesita_puerta() { red::direccion_tailscale() } else { None };
            if let Some(ip) = destino { self.atender(ip).await; }
            tokio::select! {
                () = self.aviso.notified() => {}
                () = tokio::time::sleep(Duration::from_secs(5)) => {}
            }
        }
    }

    async fn atender(&self, ip: Ipv4Addr) {
        let oyente = match tokio::net::TcpListener::bind(SocketAddr::from((ip, PUERTO))).await {
            Ok(o) => o,
            Err(e) => {
                *tomar(&self.escucha) = Escucha { direccion: Some(ip), abierta: false, error: Some(format!("No se pudo abrir la conexión del teléfono: {e}")) };
                return;
            }
        };
        *tomar(&self.escucha) = Escucha { direccion: Some(ip), abierta: true, error: None };
        let puerta = self.clone();
        let sobra = async move {
            loop {
                tokio::time::sleep(Duration::from_secs(5)).await;
                if !puerta.necesita_puerta() || red::direccion_tailscale() != tomar(&puerta.escucha).direccion { return; }
            }
        };
        // Al cerrarse se abandonan las conexiones abiertas: así revocar el último teléfono es inmediato.
        tokio::select! {
            r = async { axum::serve(oyente, self.router()).await } => if let Err(e) = r { tomar(&self.escucha).error = Some(e.to_string()); },
            () = sobra => {}
        }
        tomar(&self.escucha).abierta = false;
    }
}

fn fallo(estado: StatusCode, codigo: &str, mensaje: &str) -> Response {
    (estado, Json(json!({ "error": codigo, "mensaje": mensaje }))).into_response()
}

async fn cabeceras(pedido: Request, siguiente: Next) -> Response {
    // La app nativa no envía Origin: así ninguna página web puede hablar con la puerta.
    let mut r = if pedido.headers().contains_key(header::ORIGIN) { fallo(StatusCode::FORBIDDEN, "origen", "No permitido.") }
        else { siguiente.run(pedido).await };
    r.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    r
}

fn token(h: &HeaderMap) -> Option<&str> { h.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ").filter(|t| t.len() == 64) }

async fn autorizar(State(p): State<Puerta>, pedido: Request, siguiente: Next) -> Response {
    let acceso = token(pedido.headers()).map_or(Acceso::Denegado, |t| tomar(&p.dispositivos).acceso(t));
    match acceso {
        Acceso::Permitido => siguiente.run(pedido).await,
        Acceso::Pendiente => fallo(StatusCode::FORBIDDEN, "pendiente", "Aprobá este teléfono en la Mac."),
        Acceso::Denegado => fallo(StatusCode::UNAUTHORIZED, "sin_vincular", "Este teléfono ya no está vinculado."),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Canje { codigo: String, nombre: String }

async fn vincular(State(p): State<Puerta>, Json(c): Json<Canje>) -> Response {
    match tomar(&p.dispositivos).canjear(&c.codigo, &c.nombre) {
        Some(v) => Json(json!({ "token": v.token, "comprobacion": v.comprobacion, "equipo": &*p.equipo })).into_response(),
        None => fallo(StatusCode::UNAUTHORIZED, "codigo", "El código venció o ya se usó. Generá otro en la Mac."),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VinculoCuenta { token: String, nombre: String }

fn tiene_identidad_github(usuario: &Value) -> bool {
    usuario.get("identities").and_then(Value::as_array).is_some_and(|lista| {
        lista.iter().any(|i| i.get("provider").and_then(Value::as_str) == Some("github"))
    })
}

async fn verificar_token_supabase(sesion: &SesionCuenta, token: &str) -> Result<String, (StatusCode, &'static str, &'static str)> {
    let url = format!("{}/auth/v1/user", sesion.supabase_url.trim_end_matches('/'));
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .no_proxy()
        .build()
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "no_disponible", "No se pudo comprobar tu cuenta. Intentá de nuevo."))?;
    let resp = cliente
        .get(url)
        .header("apikey", &sesion.supabase_anon_key)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "no_disponible", "No se pudo comprobar tu cuenta. Intentá de nuevo."))?;
    let status = resp.status();
    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "no_disponible", "No se pudo comprobar tu cuenta. Intentá de nuevo."));
    }
    if !status.is_success() {
        return Err((StatusCode::UNAUTHORIZED, "token_invalido", "La sesión de GitHub venció o no es válida. Intentá de nuevo."));
    }
    let cuerpo: Value = resp.json().await
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "no_disponible", "No se pudo comprobar tu cuenta. Intentá de nuevo."))?;
    let id = cuerpo.get("id").and_then(Value::as_str).unwrap_or_default();
    if id.is_empty() || id != sesion.usuario_id {
        return Err((StatusCode::FORBIDDEN, "otro_usuario", "Esta cuenta no coincide con la sesión de la Mac."));
    }
    if !tiene_identidad_github(&cuerpo) {
        return Err((StatusCode::FORBIDDEN, "sin_github", "Esta cuenta no tiene acceso con GitHub."));
    }
    Ok(id.to_owned())
}

async fn vincular_cuenta(State(p): State<Puerta>, Json(c): Json<VinculoCuenta>) -> Response {
    let _permiso = match p.turno_cuenta.try_acquire() {
        Ok(g) => g,
        Err(_) => return fallo(StatusCode::TOO_MANY_REQUESTS, "ocupado", "Esperá un momento e intentá de nuevo."),
    };
    let (sesion, al_vincular) = {
        let mut cfg = tomar(&p.cuenta);
        if !cfg.acceso_github {
            return fallo(StatusCode::SERVICE_UNAVAILABLE, "desactivado", "El acceso con GitHub está apagado en la Mac.");
        }
        let Some(s) = cfg.sesion.clone() else {
            return fallo(StatusCode::SERVICE_UNAVAILABLE, "sin_sesion", "La Mac no tiene sesión de GitHub abierta.");
        };
        if !cfg.registrar_intento() {
            return fallo(StatusCode::TOO_MANY_REQUESTS, "limite", "Demasiados intentos. Esperá un minuto.");
        }
        (s, cfg.al_vincular.clone())
    };
    if c.token.trim().is_empty() {
        return fallo(StatusCode::UNAUTHORIZED, "token_invalido", "La sesión de GitHub venció o no es válida. Intentá de nuevo.");
    }
    if let Err((codigo, clave, mensaje)) = verificar_token_supabase(&sesion, c.token.trim()).await {
        return fallo(codigo, clave, mensaje);
    }
    // Volver a comprobar que el acceso siga encendido y que la sesión no haya cambiado durante la consulta.
    {
        let cfg = tomar(&p.cuenta);
        if !cfg.acceso_github {
            return fallo(StatusCode::SERVICE_UNAVAILABLE, "desactivado", "El acceso con GitHub está apagado en la Mac.");
        }
        if cfg.sesion.as_ref() != Some(&sesion) {
            return fallo(StatusCode::SERVICE_UNAVAILABLE, "sin_sesion", "La sesión de GitHub cambió en la Mac. Intentá de nuevo.");
        }
    }
    let (token, nombre) = match tomar(&p.dispositivos).vincular_directo(&c.nombre, "github") {
        Ok(v) => v,
        Err(m) => return fallo(StatusCode::CONFLICT, "limite_telefonos", &m),
    };
    if let Some(f) = al_vincular { f(nombre); }
    Json(json!({ "token": token, "equipo": &*p.equipo })).into_response()
}

async fn desvincular(State(p): State<Puerta>, h: HeaderMap) -> Response {
    match tomar(&p.dispositivos).quitar_por_token(token(&h).unwrap_or_default()) {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "La Mac no pudo quitar este teléfono."),
    }
}

async fn estado(State(p): State<Puerta>) -> Json<Value> { Json(json!({ "equipo": &*p.equipo })) }

async fn proyectos(State(p): State<Puerta>) -> Response {
    match p.motor.listar().await {
        Ok(v) => Json(json!({ "equipo": &*p.equipo, "proyectos": v })).into_response(),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo leer los proyectos."),
    }
}

async fn cuotas(State(p): State<Puerta>) -> Response {
    match p.motor.cuotas().await {
        Ok(v) => Json(json!({ "cuentas": v })).into_response(),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo leer las cuotas."),
    }
}

async fn proyecto(State(p): State<Puerta>, Ruta(id): Ruta<String>) -> Response {
    match p.motor.detalle(id).await {
        Ok(Some(v)) => Json(v).into_response(),
        Ok(None) => fallo(StatusCode::NOT_FOUND, "no_existe", "El proyecto ya no existe."),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo leer el proyecto."),
    }
}

async fn fase(State(p): State<Puerta>, Ruta((id, fase)): Ruta<(String, String)>) -> Response {
    match p.motor.fase(id, fase).await {
        Ok(Some(v)) => Json(v).into_response(),
        Ok(None) => fallo(StatusCode::NOT_FOUND, "no_existe", "Esta fase ya no existe."),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo leer la fase."),
    }
}

async fn captura(State(p): State<Puerta>, Ruta((id, fase, cual)): Ruta<(String, String, String)>) -> Response {
    match p.motor.captura(id, fase, cual).await {
        Ok(Some(png)) => ([(header::CONTENT_TYPE, "image/png")], png).into_response(),
        Ok(None) => fallo(StatusCode::NOT_FOUND, "no_existe", "Esa captura ya no está en la Mac."),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo leer la captura."),
    }
}

async fn actuar(State(p): State<Puerta>, Ruta(id): Ruta<String>, Json(mut pedido): Json<Pedido>) -> Response {
    if !pedido.confirmado { return fallo(StatusCode::BAD_REQUEST, "sin_confirmar", "Confirmá la acción."); }
    pedido.proyecto = id;
    terminar(p.motor.actuar(pedido), StatusCode::ACCEPTED, |()| json!({ "ok": true })).await
}

/// Texto de la persona sin espacios sobrantes, o el motivo por el que no se acepta.
fn texto_valido(texto: &str, maximo: usize) -> Result<String, String> {
    let limpio = texto.trim();
    if limpio.is_empty() { return Err("Escribí algo antes de enviar.".into()); }
    if limpio.chars().count() > maximo { return Err(format!("Acortá el texto a {maximo} caracteres.")); }
    if limpio.chars().any(|c| c.is_control() && c != '\n' && c != '\t') { return Err("El texto tiene caracteres no permitidos.".into()); }
    Ok(limpio.to_owned())
}

async fn responder(State(p): State<Puerta>, Ruta(id): Ruta<String>, Json(mut r): Json<Respuesta>) -> Response {
    if !r.confirmado { return fallo(StatusCode::BAD_REQUEST, "sin_confirmar", "Confirmá la respuesta."); }
    match texto_valido(&r.respuesta, MAX_RESPUESTA) {
        Ok(t) => r.respuesta = t,
        Err(m) => return fallo(StatusCode::BAD_REQUEST, "texto", &m),
    }
    r.proyecto = id;
    terminar(p.motor.responder(r), StatusCode::ACCEPTED, |()| json!({ "ok": true })).await
}

async fn preguntar(State(p): State<Puerta>, Ruta(id): Ruta<String>, Json(mut c): Json<Consulta>) -> Response {
    if !c.confirmado { return fallo(StatusCode::BAD_REQUEST, "sin_confirmar", "Confirmá la pregunta."); }
    match texto_valido(&c.pregunta, MAX_PREGUNTA) {
        Ok(t) => c.pregunta = t,
        Err(m) => return fallo(StatusCode::BAD_REQUEST, "texto", &m),
    }
    c.proyecto = id;
    terminar(p.motor.preguntar(c), StatusCode::OK, |texto| json!({ "respuesta": texto })).await
}

/// Aunque el teléfono pierda la señal, lo que ya empezó termina.
async fn terminar<T: Send + 'static>(trabajo: Futuro<Result<T, Rechazo>>, bien: StatusCode, cuerpo: impl FnOnce(T) -> Value) -> Response {
    match tokio::spawn(trabajo).await {
        Ok(Ok(v)) => (bien, Json(cuerpo(v))).into_response(),
        Ok(Err(Rechazo::NoDisponible(m))) => fallo(StatusCode::CONFLICT, "no_disponible", &m),
        Ok(Err(Rechazo::Fallo(m))) => fallo(StatusCode::UNPROCESSABLE_ENTITY, "motor", &m),
        Err(_) => fallo(StatusCode::INTERNAL_SERVER_ERROR, "motor", "Quimera no pudo completar la acción."),
    }
}
