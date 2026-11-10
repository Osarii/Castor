pub mod backend;

use backend::{
    BackendError, DetalleMision, EstadoServicios, FiberBackend, MockFiberBackend,
    ResultadoValidacionManifiesto, ResumenMision, ResumenProyecto,
};
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub backend: Arc<dyn FiberBackend>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            backend: Arc::new(MockFiberBackend::new()),
        }
    }
}

impl AppState {
    pub fn with_backend(backend: Arc<dyn FiberBackend>) -> Self {
        Self { backend }
    }
}

#[tauri::command]
fn estado_servicios(state: State<'_, AppState>) -> Result<EstadoServicios, BackendError> {
    state.backend.estado_servicios()
}

#[tauri::command]
fn listar_proyectos(state: State<'_, AppState>) -> Result<Vec<ResumenProyecto>, BackendError> {
    state.backend.listar_proyectos()
}

#[tauri::command]
fn listar_misiones(
    proyecto: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<ResumenMision>, BackendError> {
    state.backend.listar_misiones(proyecto.as_deref())
}

#[tauri::command]
fn detalle_mision(id: String, state: State<'_, AppState>) -> Result<DetalleMision, BackendError> {
    state.backend.detalle_mision(&id)
}

#[tauri::command]
fn validar_manifiesto(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<ResultadoValidacionManifiesto, BackendError> {
    state.backend.validar_manifiesto(&manifiesto)
}

#[tauri::command]
fn crear_mision(
    manifiesto: String,
    state: State<'_, AppState>,
) -> Result<DetalleMision, BackendError> {
    state.backend.crear_mision(&manifiesto)
}

#[tauri::command]
fn cancelar_mision(id: String, state: State<'_, AppState>) -> Result<DetalleMision, BackendError> {
    state.backend.cancelar_mision(&id)
}

#[tauri::command]
fn configurar_puente_castor(
    activo: bool,
    state: State<'_, AppState>,
) -> Result<EstadoServicios, BackendError> {
    state.backend.configurar_puente_castor(activo)
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            estado_servicios,
            listar_proyectos,
            listar_misiones,
            detalle_mision,
            validar_manifiesto,
            crear_mision,
            cancelar_mision,
            configurar_puente_castor,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|err| {
            eprintln!("Error al iniciar Weir Mission Control: {err}");
        });
}
