pub mod backend;
pub mod real_backend;

use backend::{
    BackendError, ConfiguracionUsuario, DetalleMision, EstadoServicios, FiberBackend,
    MockFiberBackend, ResultadoPruebaConexion, ResultadoValidacionManifiesto, ResumenMision,
    ResumenProyecto,
};
pub use real_backend::RealFiberBackend;
use std::sync::Arc;
use tauri::{Emitter, State};

pub struct AppState {
    pub backend: Arc<dyn FiberBackend>,
}

impl Default for AppState {
    fn default() -> Self {
        if std::env::var("WEIR_USE_MOCK_BACKEND")
            .map(|v| v == "1" || v == "true")
            .unwrap_or(false)
        {
            Self {
                backend: Arc::new(MockFiberBackend::new()),
            }
        } else {
            Self {
                backend: Arc::new(RealFiberBackend::default()),
            }
        }
    }
}

impl AppState {
    pub fn with_backend(backend: Arc<dyn FiberBackend>) -> Self {
        Self { backend }
    }
}

/// Ejecuta trabajo bloqueante (red con reqwest::blocking, disco, locks) fuera de los hilos async de tokio.
async fn bloqueante<T, F>(backend: &Arc<dyn FiberBackend>, f: F) -> Result<T, BackendError>
where
    T: Send + 'static,
    F: FnOnce(Arc<dyn FiberBackend>) -> Result<T, BackendError> + Send + 'static,
{
    let backend = Arc::clone(backend);
    tauri::async_runtime::spawn_blocking(move || f(backend))
        .await
        .map_err(|e| BackendError::EstadoInterno(format!("tarea interrumpida: {e}")))?
}

#[tauri::command]
async fn objetivos(state: State<'_, AppState>, accion: String, datos: serde_json::Value) -> Result<serde_json::Value, BackendError> {
    bloqueante(&state.backend, move |b| b.objetivos(&accion, datos)).await
}

#[tauri::command]
async fn estado_servicios(state: State<'_, AppState>) -> Result<EstadoServicios, BackendError> {
    bloqueante(&state.backend, |b| b.estado_servicios()).await
}

#[tauri::command]
async fn listar_proyectos(
    state: State<'_, AppState>,
) -> Result<Vec<ResumenProyecto>, BackendError> {
    bloqueante(&state.backend, |b| b.listar_proyectos()).await
}

#[tauri::command]
async fn listar_misiones(
    proyecto: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ResumenMision>, BackendError> {
    bloqueante(&state.backend, move |b| {
        b.listar_misiones(proyecto.as_deref())
    })
    .await
}

#[tauri::command]
async fn detalle_mision(
    id: String,
    state: State<'_, AppState>,
) -> Result<DetalleMision, BackendError> {
    bloqueante(&state.backend, move |b| b.detalle_mision(&id)).await
}

#[tauri::command]
fn uso() -> Result<Vec<fiber::uso::FilaUso>, String> {
    let backend = fiber::RealFiberBackend::default();
    let dirs: Vec<_> = backend.evidence_dirs.iter().map(|p| p.as_path()).collect();
    fiber::uso::resumir_directorios(&dirs).map_err(|e| e.to_string())
}

#[tauri::command]
async fn validar_manifiesto(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<ResultadoValidacionManifiesto, BackendError> {
    bloqueante(&state.backend, move |b| b.validar_manifiesto(&manifiesto)).await
}

#[tauri::command]
async fn crear_mision(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<DetalleMision, BackendError> {
    bloqueante(&state.backend, move |b| b.crear_mision(&manifiesto)).await
}

#[tauri::command]
async fn crear_proyecto_tickets(state: State<'_, AppState>) -> Result<String, BackendError> {
    bloqueante(&state.backend, |b| b.crear_proyecto_tickets()).await
}

#[tauri::command]
async fn cancelar_mision(
    id: String,
    state: State<'_, AppState>,
) -> Result<DetalleMision, BackendError> {
    bloqueante(&state.backend, move |b| b.cancelar_mision(&id)).await
}

#[tauri::command]
async fn configurar_puente_castor(
    activo: bool,
    state: State<'_, AppState>,
) -> Result<EstadoServicios, BackendError> {
    bloqueante(&state.backend, move |b| b.configurar_puente_castor(activo)).await
}

#[tauri::command]
async fn obtener_configuracion(
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    bloqueante(&state.backend, |b| b.obtener_configuracion()).await
}

#[tauri::command]
async fn guardar_configuracion_ollama(
    url: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    bloqueante(&state.backend, move |b| {
        b.guardar_configuracion_ollama(&url)
    })
    .await
}

#[tauri::command]
async fn probar_conexion_ollama(
    url: String,
    state: State<'_, AppState>,
) -> Result<ResultadoPruebaConexion, BackendError> {
    bloqueante(&state.backend, move |b| b.probar_conexion_ollama(&url)).await
}

#[tauri::command]
async fn guardar_configuracion_castor(
    url: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    bloqueante(&state.backend, move |b| {
        b.guardar_configuracion_castor(&url)
    })
    .await
}

#[tauri::command]
async fn probar_conexion_castor(
    url: String,
    token: Option<String>,
    state: State<'_, AppState>,
) -> Result<ResultadoPruebaConexion, BackendError> {
    let token = token
        .or_else(|| fiber::config::resolver_castor_token(None).0)
        .unwrap_or_default();
    bloqueante(&state.backend, move |b| b.probar_token_castor(&url, &token)).await
}

#[tauri::command]
async fn guardar_token_castor(
    token: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    bloqueante(&state.backend, move |b| b.guardar_token_castor(&token)).await
}

pub fn run() {
    let state = AppState::default();
    let backend = Arc::clone(&state.backend);
    let _objetivos_worker = if backend.ejecutor_objetivos_habilitado() {
        match fiber::autonomia::iniciar(fiber::config::default_data_dir(), Arc::clone(&backend)) {
            Ok(worker) => Some(worker),
            Err(e) => { eprintln!("[OBJETIVOS] {e}"); None }
        }
    } else { None };

    tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            backend.set_event_sink(Arc::new(move |evento| {
                let _ = handle.emit("mision_evento", &evento);
                let _ = handle.emit("mission_event", &evento);
            }));
            Ok(())
        })
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            objetivos,
            estado_servicios,
            listar_proyectos,
            listar_misiones,
            detalle_mision,
            uso,
            validar_manifiesto,
            crear_mision,
            crear_proyecto_tickets,
            cancelar_mision,
            configurar_puente_castor,
            obtener_configuracion,
            guardar_configuracion_ollama,
            probar_conexion_ollama,
            guardar_configuracion_castor,
            probar_conexion_castor,
            guardar_token_castor,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|err| {
            eprintln!("Error al iniciar Weir Mission Control: {err}");
        });
}
