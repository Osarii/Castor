//! Punto de extensión de cerebro; Fase 0 no implementa funciones del área.
use crate::contratos::Modulo;
use serde_json::Value;
use std::path::Path;
pub struct Cerebro;
/// Activar al agregar el primer enganche; evita copias Git con módulos vacíos.
pub const ACTIVO: bool = false;
impl Modulo for Cerebro {}

pub fn comando(_data: &Path, _accion: &str, _datos: Value) -> Result<Value, String> {
    Err("CEREBRO_NO_IMPLEMENTADO: esta área todavía no tiene acciones".into())
}

pub mod mcp;
