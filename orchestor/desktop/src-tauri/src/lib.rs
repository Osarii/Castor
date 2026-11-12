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

#[tauri::command]
async fn estado_servicios(state: State<'_, AppState>) -> Result<EstadoServicios, BackendError> {
    state.backend.estado_servicios()
}

#[tauri::command]
async fn listar_proyectos(state: State<'_, AppState>) -> Result<Vec<ResumenProyecto>, BackendError> {
    state.backend.listar_proyectos()
}

#[tauri::command]
async fn listar_misiones(
    proyecto: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ResumenMision>, BackendError> {
    state.backend.listar_misiones(proyecto.as_deref())
}

#[tauri::command]
async fn detalle_mision(id: String, state: State<'_, AppState>) -> Result<DetalleMision, BackendError> {
    state.backend.detalle_mision(&id)
}

#[tauri::command]
async fn validar_manifiesto(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<ResultadoValidacionManifiesto, BackendError> {
    state.backend.validar_manifiesto(&manifiesto)
}

#[tauri::command]
async fn crear_mision(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<DetalleMision, BackendError> {
    state.backend.crear_mision(&manifiesto)
}

#[tauri::command]
async fn cancelar_mision(id: String, state: State<'_, AppState>) -> Result<DetalleMision, BackendError> {
    state.backend.cancelar_mision(&id)
}

#[tauri::command]
async fn configurar_puente_castor(
    activo: bool,
    state: State<'_, AppState>,
) -> Result<EstadoServicios, BackendError> {
    state.backend.configurar_puente_castor(activo)
}

#[tauri::command]
async fn obtener_configuracion(state: State<'_, AppState>) -> Result<ConfiguracionUsuario, BackendError> {
    state.backend.obtener_configuracion()
}

#[tauri::command]
async fn guardar_configuracion_ollama(
    url: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    state.backend.guardar_configuracion_ollama(&url)
}

#[tauri::command]
async fn probar_conexion_ollama(
    url: String,
    state: State<'_, AppState>,
) -> Result<ResultadoPruebaConexion, BackendError> {
    state.backend.probar_conexion_ollama(&url)
}

#[tauri::command]
async fn guardar_configuracion_castor(
    url: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    state.backend.guardar_configuracion_castor(&url)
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
    state.backend.probar_token_castor(&url, &token)
}

#[tauri::command]
async fn guardar_token_castor(
    token: String,
    state: State<'_, AppState>,
) -> Result<ConfiguracionUsuario, BackendError> {
    state.backend.guardar_token_castor(&token)
}

pub fn run() {
    let state = AppState::default();
    let backend = Arc::clone(&state.backend);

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
            estado_servicios,
            listar_proyectos,
            listar_misiones,
            detalle_mision,
            validar_manifiesto,
            crear_mision,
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
