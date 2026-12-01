//! Motor puro de la biblioteca de skills, agentes y plugins (sin acceso a red).
use crate::contratos::Modulo;
use serde_json::{json, Value};
use std::path::Path;

pub mod cache;
pub mod consulta;
pub mod empresas;
pub mod esquema;
mod esquema_rankings;
pub mod instalacion;
mod instalacion_disco;
mod instalacion_tipos;
pub mod mcp;
pub mod rankings;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod rankings_tests;
#[cfg(test)]
mod instalacion_tests;

pub struct Biblioteca;
/// Activar al agregar el primer enganche de tarea (L3/L4); evita copias Git innecesarias en L1.
pub const ACTIVO: bool = false;
impl Modulo for Biblioteca {}

pub fn comando(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    match accion {
        "estado_cache" => {
            let cache = cache::leer_catalogo(data);
            let tend = cache::leer_tendencias(data);
            let emp = cache::leer_empresas(data);
            let ahora = cache::ahora_unix();
            let tend_json = match tend {
                Some(t) => json!({
                    "disponible": true,
                    "vigente": cache::es_vigente(t.actualizado_en, ahora, cache::TTL_TENDENCIAS_SEGS),
                    "fuente": t.fuente,
                    "fechaDato": t.datos.last_updated,
                    "actualizadoEn": t.actualizado_en,
                }),
                None => json!({
                    "disponible": false,
                    "vigente": false,
                    "fuente": Value::Null,
                    "fechaDato": Value::Null,
                    "actualizadoEn": Value::Null,
                }),
            };
            let emp_json = match emp {
                Some(e) => json!({
                    "disponible": true,
                    "vigente": cache::es_vigente(e.actualizado_en, ahora, cache::TTL_EMPRESAS_SEGS),
                    "fuente": e.fuente,
                    "actualizadoEn": e.actualizado_en,
                    "total": e.datos.companies.len(),
                }),
                None => json!({
                    "disponible": false,
                    "vigente": false,
                    "fuente": Value::Null,
                    "actualizadoEn": Value::Null,
                    "total": 0,
                }),
            };
            Ok(match cache {
                Some(c) => json!({
                    "version": esquema::VERSION_CATALOGO,
                    "disponible": true,
                    "vigente": cache::es_vigente(c.actualizado_en, ahora, cache::TTL_CATALOGO_SEGS),
                    "fuente": c.fuente,
                    "actualizadoEn": c.actualizado_en,
                    "total": c.catalogo.elementos.len(),
                    "conteos": c.catalogo.conteos,
                    "tendencias": tend_json,
                    "empresas": emp_json,
                }),
                None => json!({
                    "version": esquema::VERSION_CATALOGO,
                    "disponible": false,
                    "vigente": false,
                    "fuente": Value::Null,
                    "actualizadoEn": Value::Null,
                    "total": 0,
                    "conteos": {},
                    "tendencias": tend_json,
                    "empresas": emp_json,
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
        "ranking_cache" => {
            let t = cache::leer_tendencias(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay rankings guardados todavía".to_string())?;
            let cat = cache::leer_catalogo(data);
            let filtro: rankings::FiltroRanking = if datos.is_null() {
                rankings::FiltroRanking::default()
            } else {
                serde_json::from_value(datos)
                    .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de ranking inválidos".to_string())?
            };
            let respuesta = rankings::consultar_ranking(
                &t.datos,
                cat.as_ref().map(|c| &c.catalogo),
                &filtro,
                t.fuente,
                t.actualizado_en,
                true,
                String::new(),
            )?;
            serde_json::to_value(respuesta).map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el ranking".into())
        }
        "rankings_resumen_cache" => {
            let t = cache::leer_tendencias(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay rankings guardados todavía".to_string())?;
            let cat = cache::leer_catalogo(data);
            let tipo = datos.get("tipo").and_then(Value::as_str);
            let limite = datos.get("limite").and_then(Value::as_u64).map(|n| n as usize);
            let respuesta = rankings::consultar_resumen_rankings(
                &t.datos,
                cat.as_ref().map(|c| &c.catalogo),
                tipo,
                limite,
                t.fuente,
                t.actualizado_en,
                true,
                String::new(),
            )?;
            serde_json::to_value(respuesta)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el resumen de rankings".into())
        }
        "empresas_cache" => {
            let e = cache::leer_empresas(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay empresas guardadas todavía".to_string())?;
            let cat = cache::leer_catalogo(data);
            let filtro: empresas::FiltroEmpresas = if datos.is_null() {
                empresas::FiltroEmpresas::default()
            } else {
                serde_json::from_value(datos)
                    .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de empresas inválidos".to_string())?
            };
            let respuesta = empresas::consultar_empresas(
                &e.datos,
                cat.as_ref().map(|c| &c.catalogo),
                &filtro,
                e.fuente,
                e.actualizado_en,
                true,
                String::new(),
            )?;
            serde_json::to_value(respuesta).map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar empresas".into())
        }
        "empresa_detalle_cache" => {
            let slug = datos
                .get("slug")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "BIBLIOTECA_DATOS: falta el identificador (slug) de la empresa".to_string())?;
            let e = cache::leer_empresas(data)
                .ok_or_else(|| "BIBLIOTECA_SIN_CACHE: no hay empresas guardadas todavía".to_string())?;
            let cat = cache::leer_catalogo(data);
            let det = empresas::detalle_empresa(
                &e.datos,
                cat.as_ref().map(|c| &c.catalogo),
                slug,
                e.fuente,
                e.actualizado_en,
                true,
                String::new(),
            )?;
            serde_json::to_value(det)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el detalle de empresa".into())
        }
        "limpiar_cache" => {
            cache::limpiar_cache(data)?;
            Ok(json!({ "version": esquema::VERSION_CATALOGO, "limpiado": true }))
        }
        "listar_instalados"
        | "detalle_instalado"
        | "aprobar_instalacion"
        | "descartar_propuesta"
        | "quitar_instalado" => instalacion::comando_instalacion(data, accion, datos),
        _ => Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into()),
    }
}
