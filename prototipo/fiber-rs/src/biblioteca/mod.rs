//! Motor puro de la biblioteca de skills, agentes y plugins (sin acceso a red).
use crate::contratos::Modulo;
use serde_json::{json, Value};
use std::path::Path;

pub mod cache;
pub mod consulta;
pub mod esquema;
pub mod mcp;

#[cfg(test)]
mod tests;

pub struct Biblioteca;
/// Activar al agregar el primer enganche de tarea (L3/L4); evita copias Git innecesarias en L1.
pub const ACTIVO: bool = false;
impl Modulo for Biblioteca {}

pub fn comando(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    match accion {
        "estado_cache" => {
            let cache = cache::leer_catalogo(data);
            let ahora = cache::ahora_unix();
            Ok(match cache {
                Some(c) => json!({
                    "version": esquema::VERSION_CATALOGO,
                    "disponible": true,
                    "vigente": cache::es_vigente(c.actualizado_en, ahora, cache::TTL_CATALOGO_SEGS),
                    "fuente": c.fuente,
                    "actualizadoEn": c.actualizado_en,
                    "total": c.catalogo.elementos.len(),
                    "conteos": c.catalogo.conteos,
                }),
                None => json!({
                    "version": esquema::VERSION_CATALOGO,
                    "disponible": false,
                    "vigente": false,
                    "fuente": Value::Null,
                    "actualizadoEn": Value::Null,
                    "total": 0,
                    "conteos": {},
                }),
            })
        }
        "buscar_cache" => {
            let c = cache::leer_catalogo(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay catálogo guardado todavía".to_string())?;
            let filtro: consulta::FiltroCatalogo = if datos.is_null() {
                consulta::FiltroCatalogo::default()
            } else {
                serde_json::from_value(datos)
                    .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de búsqueda inválidos".to_string())?
            };
            let respuesta = consulta::consultar(&c.catalogo, &filtro, c.fuente, c.actualizado_en, true, String::new());
            serde_json::to_value(respuesta).map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar la lista".into())
        }
        "detalle_cache" => {
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "BIBLIOTECA_DATOS: falta el identificador del elemento".to_string())?;
            let c = cache::leer_catalogo(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay catálogo guardado todavía".to_string())?;
            let det = consulta::detalle(&c.catalogo, id)?;
            serde_json::to_value(det).map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el detalle".into())
        }
        "limpiar_cache" => {
            cache::limpiar_cache(data)?;
            Ok(json!({ "version": esquema::VERSION_CATALOGO, "limpiado": true }))
        }
        _ => Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into()),
    }
}
