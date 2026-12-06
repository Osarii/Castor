use fiber_rs::biblioteca::{
    cache,
    esquema::{TipoElemento, resolver_archivos_elemento},
    instalacion::{MAX_ARCHIVOS_ELEMENTO, ruta_relativa_desde_archivo, validar_sha256_hex},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

pub(super) async fn inventario(
    data: PathBuf,
    accion: String,
    datos: Value,
) -> Result<Value, String> {
    let ruta = data.clone();
    let existe =
        tauri::async_runtime::spawn_blocking(move || cache::ruta_catalogo(&ruta).is_file())
            .await
            .unwrap_or(false);
    if !existe {
        super::cargar_catalogo_si_disponible(&data).await;
    }
    tauri::async_runtime::spawn_blocking(move || {
        fiber_rs::biblioteca::comando(&data, &accion, datos)
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: no se pudo consultar el inventario".to_string())?
}

pub(super) async fn comparar_copia(data: &Path, datos: Value) -> Result<Value, String> {
    static DESCARGAS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(3);
    let _permiso = DESCARGAS
        .acquire()
        .await
        .map_err(|_| "No se pudo iniciar la comparación.")?;
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .ok_or("Falta el identificador del catálogo.")?;
    let hashes: BTreeMap<String, String> =
        serde_json::from_value(datos.get("hashes").cloned().unwrap_or_default())
            .map_err(|_| "Huellas de la copia inválidas.")?;
    if hashes.is_empty() || hashes.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err("No se pudo leer el contenido de la copia.".into());
    }
    for sha in hashes.values() {
        validar_sha256_hex(sha)?;
    }
    let (mem, _, _) = super::cargar_catalogo_en_memoria(data, false).await?;
    let el = mem
        .catalogo
        .elementos
        .iter()
        .find(|el| el.id == id)
        .ok_or("El catálogo ya no contiene este elemento.")?;
    if !matches!(
        el.tipo,
        TipoElemento::Skills | TipoElemento::Agents | TipoElemento::Commands
    ) {
        return Err("Este tipo de elemento no se compara como archivo de texto.".into());
    }
    let archivos = resolver_archivos_elemento(el);
    if archivos.len() != hashes.len() {
        return Ok(json!({ "distinta": true }));
    }
    for archivo in archivos {
        let local = if archivo.principal {
            if el.tipo == TipoElemento::Skills {
                hashes
                    .iter()
                    .find(|(ruta, _)| ruta.eq_ignore_ascii_case("SKILL.md"))
                    .map(|(_, sha)| sha)
            } else {
                hashes.get(&archivo.nombre).or_else(|| {
                    (hashes.len() == 1)
                        .then(|| hashes.values().next())
                        .flatten()
                })
            }
        } else {
            hashes.get(&ruta_relativa_desde_archivo(el, &archivo)?)
        };
        let Some(local) = local else {
            return Ok(json!({ "distinta": true }));
        };
        let remoto = if let Some(sha) = el.sha256.as_ref().filter(|_| archivo.principal) {
            sha.clone()
        } else {
            let respuesta = super::accion_archivo(
                data,
                json!({
                    "id": id, "rutaRepo": archivo.ruta_repo, "shaOriginal": true
                }),
            )
            .await?;
            respuesta
                .get("sha256Original")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or("No se pudo verificar la huella del archivo publicado.")?
        };
        if !local.eq_ignore_ascii_case(&remoto) {
            return Ok(json!({ "distinta": true }));
        }
    }
    Ok(json!({ "distinta": false }))
}
