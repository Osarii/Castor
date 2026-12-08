use super::{
    cache,
    esquema::{CatalogoValidado, ElementoCatalogo, RevisionSeguridad, TipoElemento},
    instalacion::{self, ElementoInstalado},
    instalacion_disco::{
        bloquear_proyecto, escribir_json_atomico, leer_manifiesto, ruta_contenido_elemento,
        ruta_manifiesto_proyecto, validar_no_enlace,
    },
    seguridad,
    skills_locales::{CopiaDetectada, Escaneo, detectar_texto, escanear},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RevisionCopia {
    id: String,
    catalogo_id: String,
    nombre: String,
    tipo: TipoElemento,
    origen: String,
    bloqueada: bool,
    revision: Option<RevisionSeguridad>,
    distinta: Option<bool>,
    hashes: BTreeMap<String, String>,
}

fn normalizar(ruta: &str) -> String {
    ruta.trim()
        .trim_end_matches('/')
        .to_lowercase()
        .trim_end_matches("/skill.md")
        .trim_end_matches(".md")
        .trim_end_matches(".toml")
        .to_owned()
}

fn coincidencia<'a>(
    catalogo: &'a CatalogoValidado,
    tipo: TipoElemento,
    id: &str,
    ruta: &str,
    nombre: &str,
) -> Option<&'a ElementoCatalogo> {
    let ruta = normalizar(ruta);
    let nombre = normalizar(nombre);
    let del_tipo = catalogo.elementos.iter().filter(|el| el.tipo == tipo);
    if !id.is_empty() {
        if let Some(exacto) = del_tipo.clone().find(|el| el.id == id) {
            return Some(exacto);
        }
    }
    let mismo_nombre = |el: &ElementoCatalogo| {
        normalizar(&el.name) == nombre
            || normalizar(el.path.rsplit('/').next().unwrap_or_default()) == nombre
    };
    let mut precisas = del_tipo
        .clone()
        .filter(|el| normalizar(&el.path) == ruta && mismo_nombre(el));
    if let Some(exacto) = precisas.next() {
        return precisas.next().is_none().then_some(exacto);
    }
    let mut coincidencias = del_tipo.filter(|el| mismo_nombre(el));
    let primera = coincidencias.next()?;
    coincidencias.next().is_none().then_some(primera)
}

fn huella_distinta(local: Option<&str>, catalogo: Option<&str>) -> Option<bool> {
    Some(!local?.eq_ignore_ascii_case(catalogo?))
}

fn crear_revision(
    el: &ElementoCatalogo,
    id: String,
    nombre: String,
    origen: String,
    hashes: BTreeMap<String, String>,
) -> RevisionCopia {
    // El SHA-256 explícito del catálogo corresponde al archivo principal.
    let principal = if el.tipo == TipoElemento::Skills {
        hashes.get("SKILL.md").map(String::as_str)
    } else if hashes.len() == 1 {
        hashes.values().next().map(String::as_str)
    } else {
        None
    };
    RevisionCopia {
        distinta: huella_distinta(principal, el.sha256.as_deref())
            .filter(|distinta| *distinta || (hashes.len() == 1 && el.references.is_empty())),
        bloqueada: seguridad::bloqueado(el),
        revision: seguridad::revision_con_hallazgos(el, 3),
        catalogo_id: el.id.clone(),
        tipo: el.tipo,
        nombre,
        origen,
        id,
        hashes,
    }
}

fn para_instalada(
    data: &Path,
    proyecto: &str,
    el: &ElementoInstalado,
    catalogo: &CatalogoValidado,
) -> Option<RevisionCopia> {
    let actual = coincidencia(catalogo, el.tipo, &el.id, &el.path, &el.name)?;
    let hashes = instalacion::leer_archivos_instalados(data, proyecto, el)
        .ok()
        .map(|archivos| {
            archivos
                .into_iter()
                .map(|a| (a.ruta_relativa, a.sha256))
                .collect()
        })
        .unwrap_or_default();
    Some(crear_revision(
        actual,
        el.id.clone(),
        el.name.clone(),
        String::new(),
        hashes,
    ))
}

pub(super) fn instalada_bloqueada(el: &ElementoInstalado, catalogo: &CatalogoValidado) -> bool {
    coincidencia(catalogo, el.tipo, &el.id, &el.path, &el.name).is_some_and(seguridad::bloqueado)
}

pub(super) fn revisiones_instaladas(
    data: &Path,
    proyecto: &str,
    elementos: &[ElementoInstalado],
) -> Value {
    let revisiones: Vec<_> = cache::leer_catalogo(data).map_or_else(Vec::new, |c| {
        elementos
            .iter()
            .filter_map(|el| para_instalada(data, proyecto, el, &c.catalogo))
            .collect()
    });
    json!(revisiones)
}

fn para_local(copia: &CopiaDetectada, catalogo: &CatalogoValidado) -> Option<RevisionCopia> {
    let el = coincidencia(catalogo, copia.tipo, "", &copia.relativa, &copia.nombre)?;
    Some(crear_revision(
        el,
        copia.clave(),
        copia.nombre.clone(),
        format!("{} · {}", copia.origen, copia.relativa),
        copia.hashes.clone(),
    ))
}

pub(super) fn local_bloqueada(
    skill: &super::skills_locales::SkillLocal,
    catalogo: &CatalogoValidado,
) -> bool {
    skill.copias.iter().any(|copia| {
        coincidencia(catalogo, copia.tipo, "", &copia.relativa, &copia.nombre)
            .is_some_and(seguridad::bloqueado)
    })
}

pub(super) fn inventario_local(
    data: &Path,
    home: Option<&Path>,
    repo: Option<&Path>,
    escaneo: &Escaneo,
) -> Value {
    let textos = detectar_texto(home, repo);
    let catalogo = cache::leer_catalogo(data);
    let revisiones: Vec<_> = catalogo.as_ref().map_or_else(Vec::new, |c| {
        escaneo
            .skills
            .values()
            .flat_map(|skill| &skill.copias)
            .chain(&textos)
            .filter_map(|copia| para_local(copia, &c.catalogo))
            .collect()
    });
    json!({
        "revisiones": revisiones,
        "archivosTexto": textos.iter().map(|copia| json!({
            "id": copia.clave(), "tipo": copia.tipo, "nombre": copia.nombre, "origen": format!("{} · {}", copia.origen, copia.relativa),
        })).collect::<Vec<_>>(),
    })
}

fn enviar_a_papelera(ruta: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let codigo = r#"ObjC.import('Foundation');
            function run(argv) {
                const archivo = $.NSURL.fileURLWithPath(argv[0]);
                if (!$.NSFileManager.defaultManager.trashItemAtURLResultingItemURLError(archivo, null, null)) {
                    throw new Error('No se pudo mover el archivo a la Papelera');
                }
            }"#;
        let salida = std::process::Command::new("/usr/bin/osascript")
            .args(["-l", "JavaScript", "-e", codigo, "--"])
            .arg(ruta)
            .output()
            .map_err(|_| "No se pudo abrir la Papelera de macOS.")?;
        if salida.status.success() {
            return Ok(());
        }
        Err("macOS no pudo mover los archivos a la Papelera.".into())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = ruta;
        Err("Mover a la Papelera está disponible en macOS.".into())
    }
}

fn mover(ruta: &Path, ejecutar: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(ruta)
        .map_err(|_| "Los archivos ya no están en la ruta detectada.")?;
    if !(meta.is_file() || meta.is_dir()) || ruta.canonicalize().ok().as_deref() != Some(ruta) {
        return Err(
            "La ruta cambió desde la detección. Vuelve a buscar antes de desinstalar.".into(),
        );
    }
    ejecutar(ruta)
}

fn desinstalar_instalada(
    data: &Path,
    proyecto: &str,
    id: &str,
    catalogo: &CatalogoValidado,
    ejecutar: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let proyecto = instalacion::validar_proyecto_id(proyecto)?;
    let _bloqueo = bloquear_proyecto(data, &proyecto)?;
    let original =
        leer_manifiesto(data, &proyecto)?.ok_or("No hay instalaciones en el proyecto.")?;
    let el = original
        .elementos
        .iter()
        .find(|el| el.id == id)
        .ok_or("El elemento ya no está instalado.")?;
    if !instalada_bloqueada(el, catalogo) {
        return Err("El catálogo actual no marca esta instalación como bloqueada.".into());
    }
    let ruta = ruta_contenido_elemento(data, &proyecto, id);
    let padre = ruta.parent().ok_or("Ruta de instalación inválida.")?;
    validar_no_enlace(padre)?;
    validar_no_enlace(&ruta)?;
    let datos_reales = data
        .canonicalize()
        .map_err(|_| "No se encontró la carpeta de la biblioteca.")?;
    let relativa = ruta
        .strip_prefix(data)
        .map_err(|_| "Ruta de instalación inválida.")?;
    let manifiesto = ruta_manifiesto_proyecto(data, &proyecto);
    let mut actualizado = original.clone();
    actualizado.elementos.retain(|el| el.id != id);
    actualizado.actualizado_en = cache::ahora_unix();
    escribir_json_atomico(&manifiesto, &actualizado)?;
    if let Err(e) = mover(&datos_reales.join(relativa), ejecutar) {
        escribir_json_atomico(&manifiesto, &original)
            .map_err(|error| format!("{e} Además, no se pudo restaurar el inventario: {error}"))?;
        return Err(e);
    }
    Ok(())
}

pub(super) fn desinstalar(data: &Path, datos: Value) -> Result<Value, String> {
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or("Identificador de copia inválido.")?;
    let proyecto = datos.get("proyectoId").and_then(Value::as_str);
    let catalogo = cache::leer_catalogo(data)
        .ok_or("Actualiza el catálogo para revisar esta copia.")?
        .catalogo;
    match datos.get("origen").and_then(Value::as_str) {
        Some("instalada") => {
            desinstalar_instalada(
                data,
                proyecto.ok_or("Falta el proyecto de la instalación.")?,
                id,
                &catalogo,
                enviar_a_papelera,
            )?;
        }
        Some("local") => {
            instalacion::validar_sha256_hex(id)?;
            let repo = datos
                .get("repo")
                .and_then(Value::as_str)
                .map(Path::new)
                .filter(|p| p.is_absolute());
            #[allow(deprecated)]
            let home = std::env::home_dir();
            let escaneo = escanear(home.as_deref(), repo);
            let textos = detectar_texto(home.as_deref(), repo);
            let copia = escaneo
                .skills
                .values()
                .flat_map(|skill| &skill.copias)
                .chain(&textos)
                .find(|copia| copia.clave() == id)
                .ok_or("No se encontró la misma copia. Vuelve a buscar.")?;
            if !coincidencia(&catalogo, copia.tipo, "", &copia.relativa, &copia.nombre)
                .is_some_and(seguridad::bloqueado)
            {
                return Err("El catálogo actual no marca esta copia como bloqueada.".into());
            }
            super::skills_locales_disco::desinstalar_copia(data, proyecto, copia, || {
                mover(&copia.ruta, enviar_a_papelera)
            })?;
        }
        _ => return Err("Origen de copia inválido.".into()),
    }
    Ok(json!({ "movido": true }))
}

#[cfg(test)]
mod tests;
