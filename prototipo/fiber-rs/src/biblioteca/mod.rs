//! Punto de extensión de biblioteca; Fase 0 no implementa funciones del área.
use crate::contratos::Modulo;
use serde_json::Value;
use std::path::Path;
pub struct Biblioteca;
/// Activar al agregar el primer enganche; evita copias Git con módulos vacíos.
pub const ACTIVO: bool = false;
impl Modulo for Biblioteca {}

pub fn comando(_data: &Path, _accion: &str, _datos: Value) -> Result<Value, String> {
    Err("BIBLIOTECA_NO_IMPLEMENTADO: esta área todavía no tiene acciones".into())
}

pub mod mcp;
