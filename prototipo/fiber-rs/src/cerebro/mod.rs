//! Memoria optativa, local y acotada por proyecto.
use crate::contratos::{BloqueContexto, Modulo, ResultadoTarea, Tarea};
use serde_json::Value;
use std::{cell::RefCell, path::{Path, PathBuf}};
mod almacen;
pub mod cupos;
mod notas;
mod directorio;
mod impacto;
pub mod seguridad;
pub mod veredicto;
pub(crate) mod lecciones;
pub(crate) mod preguntas;
pub struct Cerebro;
pub const ACTIVO: bool = true;
/// No materializar candidatos cuando la persona no activó comprobaciones.
pub fn comprobaciones_activas(repo: &Path) -> bool {
    // Un almacén dañado debe pasar por comprobar y producir un hallazgo revisar.
    datos().is_some_and(|data| impacto::habilitado(&data, repo).unwrap_or(true)
        || seguridad::habilitado(&data, repo).unwrap_or(true))
}
thread_local! { static DATOS: RefCell<Option<PathBuf>> = const { RefCell::new(None) }; }
pub struct Ambito(Option<PathBuf>);
impl Drop for Ambito { fn drop(&mut self) { DATOS.with(|d| *d.borrow_mut() = self.0.take()); } }
/// Sigue el hilo de la misión, sin estado global entre proyectos o instancias.
pub fn ambito(data: Option<&Path>) -> Ambito {
    Ambito(DATOS.with(|d| d.replace(data.map(|p| p.join("cerebro")))))
}
pub(crate) fn datos() -> Option<PathBuf> { DATOS.with(|d| d.borrow().clone()) }
impl Modulo for Cerebro {
    fn comprobar(&self, t: &Tarea) -> Vec<crate::contratos::Hallazgo> {
        datos().map_or_else(Vec::new, |data| {
            let mut h = impacto::comprobar(&data, t);
            h.extend(seguridad::comprobar(&data, t)); h
        })
    }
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
    } else if accion.starts_with("cupos_") {
        cupos::comando(data, accion, datos)
    } else if accion.starts_with("veredicto_") {
        veredicto::comando(data, accion, datos)
    } else if accion.starts_with("seguridad_") {
        seguridad::comando(data, accion, datos)
    } else if accion.starts_with("impacto_") {
        impacto::comando(data, accion, datos)
    } else if accion.starts_with("directorio_") {
        directorio::comando(data, accion, datos)
    } else { almacen::comando(data, accion, datos) };
    r.map_err(|e| crate::secretos::redactar(&format!("CEREBRO_ERROR: {e}")))
}

pub mod mcp;
#[cfg(test)] mod tests;
