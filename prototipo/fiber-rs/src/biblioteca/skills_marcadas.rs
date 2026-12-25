//! Skills instaladas que cada proyecto eligió usar. Instalar solo guarda la skill en este equipo;
//! las marcadas en `equipo` son las de «usar siempre» y valen para todos los proyectos.
use super::{
    instalacion::validar_proyecto_id,
    instalacion_disco::{
        bloquear_proyecto, escribir_json_atomico, leer_json, ruta_carpeta_proyecto, validar_no_enlace,
        validar_raiz_datos_quimera,
    },
    instalacion_tipos::PROYECTO_EQUIPO,
};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 256 * 1024;
const MAX_MARCADAS: usize = 256;

fn ruta(data: &Path, proyecto: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto).join("skills-marcadas.json")
}

pub(super) fn leer(data: &Path, proyecto: &str) -> Result<BTreeSet<String>, String> {
    validar_raiz_datos_quimera(data)?;
    validar_no_enlace(&data.join("proyectos"))?;
    validar_no_enlace(&ruta_carpeta_proyecto(data, proyecto))?;
    let ruta = ruta(data, proyecto);
    validar_no_enlace(&ruta)?;
    if !ruta.try_exists().map_err(|_| "No se pudo consultar las skills marcadas.")? {
        return Ok(BTreeSet::new());
    }
    Ok(leer_json(&ruta, MAX_BYTES).ok_or("La lista de skills marcadas es ilegible; se conserva sin modificar.")?)
}

/// Ids que el proyecto usa: los que marcó más los de «usar siempre».
pub(super) fn en_uso(data: &Path, proyecto: &str) -> Result<BTreeSet<String>, String> {
    let mut ids = leer(data, proyecto)?;
    ids.extend(leer(data, PROYECTO_EQUIPO)?);
    Ok(ids)
}

pub(super) fn comando(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let proyecto = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .ok_or_else(|| "Selecciona un proyecto antes de marcar skills.".to_string())
        .and_then(validar_proyecto_id)?;
    if accion == "marcar_skills" {
        let cambios = datos.get("cambios").and_then(Value::as_array).ok_or("Faltan las skills a marcar.")?;
        validar_raiz_datos_quimera(data)?;
        let _bloqueo = bloquear_proyecto(data, &proyecto)?;
        let mut ids = leer(data, &proyecto)?;
        for cambio in cambios {
            let id = cambio.get("id").and_then(Value::as_str).filter(|id| !id.is_empty() && id.len() <= 512)
                .ok_or("Skill inválida.")?;
            if cambio.get("marcada").and_then(Value::as_bool).ok_or("Skill inválida.")? {
                ids.insert(id.to_string());
            } else {
                ids.remove(id);
            }
        }
        if ids.len() > MAX_MARCADAS {
            return Err(format!("Se pueden marcar hasta {MAX_MARCADAS} skills por proyecto."));
        }
        escribir_json_atomico(&ruta(data, &proyecto), &ids)?;
    }
    Ok(json!({
        "proyectoId": proyecto,
        "marcadas": leer(data, &proyecto)?,
        "siempre": leer(data, PROYECTO_EQUIPO)?,
    }))
}

/// Solo documentos de revisión. La selección de equipo incluye todas sus instalaciones.
pub(crate) fn para_cierre(
    datos: &Path,
    proyecto: &str,
) -> Result<Vec<(String, String, String)>, String> {
    use super::{
        aportes,
        esquema::{RecomendacionSeguridad, TipoElemento},
        instalacion::{leer_instalado, validar_proyecto_id},
        instalacion_disco::leer_manifiesto,
    };
    let Some(data) = aportes::resolver_carpeta_biblioteca(datos) else {
        return Ok(vec![]);
    };
    let proyecto = validar_proyecto_id(proyecto)?;
    let marcadas = leer(&data, &proyecto)?;
    let catalogo = super::cache::leer_catalogo(&data);
    let mut salida = Vec::new();
    for dueno in [PROYECTO_EQUIPO, proyecto.as_str()] {
        let Some(m) = leer_manifiesto(&data, dueno)? else {
            continue;
        };
        for el in m.elementos {
            if el.tipo != TipoElemento::Skills
                || (dueno != PROYECTO_EQUIPO && !marcadas.contains(&el.id))
                || el
                    .skillspector
                    .as_ref()
                    .is_some_and(|r| r.recommendation == RecomendacionSeguridad::DoNotInstall)
                || catalogo
                    .as_ref()
                    .is_some_and(|c| super::seguridad_copias::instalada_bloqueada(&el, &c.catalogo))
                || el.bytes_totales > 65536
            {
                continue;
            }
            let Ok(d) = leer_instalado(&data, dueno, &el.id) else {
                continue;
            };
            if d.archivos.iter().any(|a| !a.integro) {
                continue;
            }
            if let Some(a) = d
                .archivos
                .iter()
                .find(|a| a.ruta_relativa.eq_ignore_ascii_case("SKILL.md"))
            {
                salida.push((
                    el.name,
                    el.description,
                    aportes::sanear_frontmatter_restringido(&a.contenido).archivo_completo,
                ));
            }
        }
    }
    let local = super::skills_locales_disco::entrega(&data, &proyecto)?;
    for el in local.elementos.into_iter().filter(|e| e.integro) {
        let prefijo = format!("biblioteca/skills/{}/", el.name);
        if local
            .archivos
            .iter()
            .filter(|a| a.ruta.starts_with(&prefijo))
            .map(|a| a.contenido.len())
            .sum::<usize>()
            > 65536
        {
            continue;
        }
        let ruta = format!("{prefijo}SKILL.md");
        if let Some(a) = local.archivos.iter().find(|a| a.ruta == ruta) {
            let descripcion = a
                .contenido
                .lines()
                .find_map(|l| l.strip_prefix("description: "))
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or_default();
            salida.push((el.name, descripcion, a.contenido.clone()));
        }
    }
    Ok(salida)
}
