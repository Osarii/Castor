//! Motor puro de la biblioteca de skills, agentes y plugins (sin acceso a red).
use crate::contratos::{ArchivoAportado, BloqueContexto, Hallazgo, Modulo, Tarea};
use serde_json::{json, Value};
use std::path::Path;

pub mod aportes;
pub mod cache;
pub mod consulta;
mod indice;
mod resumenes;
pub mod seguridad;
mod seguridad_copias;
pub mod empresas;
pub mod esquema;
mod esquema_rankings;
pub mod instalacion;
mod instalacion_disco;
mod instalacion_tipos;
pub mod mcp;
pub mod prueba_mcp_real;
pub mod prueba_real;
pub mod rankings;
pub mod reforzado;
pub mod reforzado_analisis;
mod reforzado_entrega;
mod reforzado_mcp;
mod reforzado_politica;
mod reforzado_propuesta;
pub mod reforzado_tipos;
pub mod skill_generada;
mod skills_locales;
mod skills_locales_disco;
pub(crate) mod skills_marcadas;

pub(crate) use skills_locales_disco::{CONSIGNA as CONSIGNA_SKILLS_LOCALES, ORIGEN_INDICE as ORIGEN_SKILLS_LOCALES};

#[cfg(test)]
mod aportes_tests;
#[cfg(test)]
mod skills_locales_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod formato_tester_tests;
#[cfg(test)]
mod rankings_tests;
#[cfg(test)]
mod instalacion_tests;
#[cfg(test)]
mod reforzado_tests;
#[cfg(test)]
mod persistencia_tests;

pub use reforzado::ruta_mcp_config_activo;
pub(crate) use reforzado_entrega::{ajustar_args_mcp, config_mcp_activa};

pub struct Biblioteca;
/// Activo desde L4: aporta archivos y contexto de elementos instalados al implementador.
pub const ACTIVO: bool = true;

fn contexto_biblioteca() -> Option<(std::path::PathBuf, String)> {
    let ctx = crate::contratos::motor::contexto_actual()?;
    let proyecto_id = ctx.proyecto_id?;
    let datos_dir = ctx.datos_dir?;
    let carpeta = aportes::resolver_carpeta_biblioteca(&datos_dir)?;
    Some((carpeta, proyecto_id))
}

pub(crate) fn comprobaciones_activas() -> bool {
    let Some((carpeta, proyecto)) = contexto_biblioteca() else { return false };
    let Ok(proyecto) = instalacion_tipos::validar_proyecto_id(&proyecto) else { return true };
    // Un proyecto sin instalados no necesita otra copia aunque otros proyectos sí los usen.
    [instalacion_disco::ruta_manifiesto_proyecto(&carpeta, &proyecto),
        instalacion_disco::ruta_manifiesto_proyecto(&carpeta, instalacion_tipos::PROYECTO_EQUIPO),
        reforzado::ruta_manifiesto_reforzados(&carpeta, &proyecto),
        skills_locales_disco::ruta_seleccion(&carpeta, &proyecto),
        skills_locales_disco::ruta_seleccion(&carpeta, instalacion_tipos::PROYECTO_EQUIPO)].iter()
        .any(|p| !std::fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound))
}

fn entrega_agente(carpeta: &Path, proyecto: &str) -> aportes::EntregaBiblioteca {
    let entrega = aportes::preparar_entrega_proyecto(carpeta, proyecto)
        .and_then(|e| if e.problemas_integridad.is_empty() { Ok(e) } else { Err(e.problemas_integridad.join("; ")) });
    // El registro convierte el fallo en revisar antes de invocar al implementador.
    entrega.unwrap_or_else(|e| panic!("{}", crate::secretos::redactar(&e)))
}

impl Modulo for Biblioteca {
    fn aportes_juntos(&self, t: &Tarea) -> Option<(Vec<BloqueContexto>, Vec<ArchivoAportado>)> {
        if crate::contratos::motor::contexto_actual().is_some() {
            aportes::limpiar_aportes_previos(&t.copia);
        }
        let Some((carpeta, proyecto_id)) = contexto_biblioteca() else {
            return Some((vec![], vec![]));
        };
        let entrega = entrega_agente(&carpeta, &proyecto_id);
        Some((entrega.bloques, entrega.archivos))
    }

    fn contexto(&self, _t: &Tarea) -> Vec<BloqueContexto> {
        let Some((carpeta, proyecto_id)) = contexto_biblioteca() else {
            return vec![];
        };
        entrega_agente(&carpeta, &proyecto_id).bloques
    }

    fn archivos(&self, t: &Tarea) -> Vec<ArchivoAportado> {
        if crate::contratos::motor::contexto_actual().is_some() {
            aportes::limpiar_aportes_previos(&t.copia);
        }
        let Some((carpeta, proyecto_id)) = contexto_biblioteca() else {
            return vec![];
        };
        entrega_agente(&carpeta, &proyecto_id).archivos
    }

    fn comprobar(&self, _t: &Tarea) -> Vec<Hallazgo> {
        let Some((carpeta, proyecto_id)) = contexto_biblioteca() else {
            return vec![];
        };
        aportes::comprobar_integridad_proyecto(&carpeta, &proyecto_id)
    }
}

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
            let huella = cache::huella_catalogo(&c.catalogo)?;
            let respuesta = consulta::consultar(Some(data), &huella, &c.catalogo, &filtro, c.fuente, c.actualizado_en, true, String::new())?;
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
                datos.get("mostrarBloqueadas").and_then(Value::as_bool).unwrap_or(false),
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
                datos.get("mostrarBloqueadas").and_then(Value::as_bool).unwrap_or(false),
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
        "listar_reforzados"
        | "detalle_reforzado"
        | "aprobar_reforzado"
        | "descartar_propuesta_reforzada"
        | "activar_reforzado"
        | "desactivar_reforzado"
        | "quitar_reforzado" => reforzado::comando_reforzado(data, accion, datos),
        "detectar_skills_locales" | "seleccionar_skills_locales" => {
            skills_locales_disco::comando(data, accion, datos)
        }
        "skills_marcadas" | "marcar_skills" => skills_marcadas::comando(data, accion, datos),
        "guardar_skill_local" => skills_locales_disco::guardar_generada(data, datos),
        "desinstalar_bloqueada" => seguridad_copias::desinstalar(data, datos),
        "estado_agentes" => aportes::comando_estado_agentes(data, datos),
        _ => Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into()),
    }
}
