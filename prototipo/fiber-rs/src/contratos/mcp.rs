//! Registro de herramientas por área, vacío hasta que cada dueño publique las suyas.
use serde_json::Value;
use std::path::Path;

pub fn herramientas() -> Vec<Value> {
    let mut herramientas = vec![];
    for (prefijo, lista) in [("cerebro_", crate::cerebro::mcp::herramientas()),
        ("apps_", crate::apps::mcp::herramientas()), ("biblioteca_", crate::biblioteca::mcp::herramientas())] {
        herramientas.extend(lista.into_iter().filter(|h| h["name"].as_str().is_some_and(|s| s.starts_with(prefijo))));
    }
    herramientas
}

pub fn llamar(data: &Path, nombre: &str, datos: Value) -> Option<Result<Value, String>> {
    let (area, f): (&str, fn(&Path, &str, Value) -> Result<Value, String>) = if nombre.starts_with("cerebro_") {
        ("cerebro", crate::cerebro::mcp::llamar)
    } else if nombre.starts_with("apps_") { ("apps", crate::apps::mcp::llamar) }
    else if nombre.starts_with("biblioteca_") { ("biblioteca", crate::biblioteca::mcp::llamar) }
    else { return None; };
    Some(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&data.join(area), nombre, datos)))
        .unwrap_or_else(|_| Err(format!("{}_FALLO: falló el módulo", area.to_ascii_uppercase()))))
}
