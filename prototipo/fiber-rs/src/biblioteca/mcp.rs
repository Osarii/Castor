//! Agregar aquí las herramientas biblioteca_* y su despacho.
use serde_json::Value;
use std::path::Path;
pub fn herramientas() -> Vec<Value> { vec![] }
pub fn llamar(data: &Path, nombre: &str, datos: Value) -> Result<Value, String> {
    super::comando(data, nombre, datos)
}
