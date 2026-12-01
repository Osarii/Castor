//! Memoria optativa, local y acotada por proyecto.
use crate::contratos::{BloqueContexto, Modulo, ResultadoTarea, Tarea};
use serde_json::Value;
use std::{cell::RefCell, path::{Path, PathBuf}};
mod almacen;
mod notas;
mod directorio;
pub(crate) mod lecciones;
pub(crate) mod preguntas;
pub struct Cerebro;
// No hay comprobaciones del candidato: activar esto crearía worktrees innecesarios.
pub const ACTIVO: bool = false;
thread_local! { static DATOS: RefCell<Option<PathBuf>> = const { RefCell::new(None) }; }
pub struct Ambito(Option<PathBuf>);
impl Drop for Ambito { fn drop(&mut self) { DATOS.with(|d| *d.borrow_mut() = self.0.take()); } }
/// Sigue el hilo de la misión, sin estado global entre proyectos o instancias.
pub fn ambito(data: Option<&Path>) -> Ambito {
    Ambito(DATOS.with(|d| d.replace(data.map(|p| p.join("cerebro")))))
}
fn datos() -> Option<PathBuf> { DATOS.with(|d| d.borrow().clone()) }
impl Modulo for Cerebro {
    fn contexto(&self, t: &Tarea) -> Vec<BloqueContexto> {
        let Some(data) = datos() else { return vec![] };
        let contexto = || {
            let mut bloques = notas::contexto(&data, t)?;
            bloques.extend(directorio::contexto(&data, t)?);
            Ok::<_, String>(bloques)
        };
        contexto().unwrap_or_else(|e| panic!("{}", crate::secretos::redactar(&e)))
    }
    fn al_terminar(&self, t: &Tarea, _: &ResultadoTarea) {
        if let Some(data) = datos() { notas::recoger(&data, t).unwrap_or_else(|e| panic!("{}", crate::secretos::redactar(&e))); }
    }
}
pub fn comando(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let r = if matches!(accion, "preguntas" | "responder" | "cancelar_pregunta") {
        preguntas::comando(data, accion, datos)
    } else if accion.starts_with("directorio_") {
        directorio::comando(data, accion, datos)
    } else { almacen::comando(data, accion, datos) };
    r.map_err(|e| crate::secretos::redactar(&format!("CEREBRO_ERROR: {e}")))
}

pub mod mcp;
#[cfg(test)] mod tests;
