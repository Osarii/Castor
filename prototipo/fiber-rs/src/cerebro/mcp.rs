//! Lectura explícita de memoria; no permite inyectar notas al agente.
use serde_json::Value;
use std::path::Path;
pub fn herramientas() -> Vec<Value> {
    vec![serde_json::json!({"name":"cerebro_listar", "description":"Ver la memoria colaborativa local de un proyecto", "inputSchema":{"type":"object","properties":{"repo":{"type":"string"}},"required":["repo"],"additionalProperties":false}})]
}
pub fn llamar(data: &Path, nombre: &str, datos: Value) -> Result<Value, String> {
    match nombre {
        "cerebro_listar" => super::comando(data, "listar", datos),
        _ => Err("CEREBRO_ACCION: herramienta desconocida".into()),
    }
}
