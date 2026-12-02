//! Herramientas MCP de solo lectura para Apps. No arrancan procesos ni instalan paquetes.
use serde_json::{json, Value};
use std::path::Path;

fn herramienta(nombre: &str, descripcion: &str, entrada: Value) -> Value {
    json!({"name":nombre,"description":descripcion,"inputSchema":entrada})
}

fn objeto(propiedades: Value, requeridos: &[&str]) -> Value {
    json!({"type":"object","properties":propiedades,"required":requeridos,"additionalProperties":false})
}

pub fn herramientas() -> Vec<Value> {
    vec![
        herramienta("apps_tipos", "Lista los tipos de app que Quimera puede crear.", objeto(json!({}), &[])),
        herramienta("apps_doctor", "Comprueba las herramientas locales requeridas por un tipo de app y da pasos para instalarlas.", objeto(
            json!({"tipo":{"type":"string","enum":["web-estatica","web-servidor","consola","escritorio","android"]}}), &["tipo"])),
        herramienta("apps_manifiesto", "Lee y valida quimera-app.json desde el commit HEAD del repositorio indicado. No ejecuta sus comandos.", objeto(
            json!({"repo":{"type":"string","minLength":1,"maxLength":4096}}), &["repo"])),
        herramienta("apps_explicar", "Resume cambios de Git con estadísticas y nombres de archivo, sin leer su código.", objeto(
            json!({"repo":{"type":"string","minLength":1,"maxLength":4096}}), &["repo"])),
    ]
}

pub fn llamar(data: &Path, nombre: &str, datos: Value) -> Result<Value, String> {
    let accion = match nombre {
        "apps_tipos" => "tipos",
        "apps_doctor" => "doctor",
        "apps_manifiesto" => "manifiesto",
        "apps_explicar" => "explicar",
        _ => return Err("APPS_HERRAMIENTA: herramienta no reconocida".into()),
    };
    super::comando(data, accion, datos)
}
