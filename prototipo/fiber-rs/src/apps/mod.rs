//! Punto de extensión de apps; Fase 0 no implementa funciones del área.
use crate::contratos::Modulo;
use serde_json::Value;
use std::path::Path;
pub struct Apps;
/// Activar al agregar el primer enganche; evita copias Git con módulos vacíos.
pub const ACTIVO: bool = false;
impl Modulo for Apps {}

pub fn comando(_data: &Path, _accion: &str, _datos: Value) -> Result<Value, String> {
    Err("APPS_NO_IMPLEMENTADO: esta área todavía no tiene acciones".into())
}

pub mod mcp;
