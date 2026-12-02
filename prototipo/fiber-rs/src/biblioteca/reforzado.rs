//! Motor puro de MCPs y plugins con aprobación reforzada (L5):
//! apagado por defecto, doble confirmación, sin hooks/ajustes/mods, siempre dentro del aislamiento.
use crate::biblioteca::{
    cache::{ahora_unix, sha256_hex},
    esquema::TipoElemento,
    instalacion_disco::{
        clave_elemento, eliminar_arbol_seguro, escribir_json_atomico, etiqueta_ubicacion,
        leer_json, ruta_carpeta_proyecto, ruta_segura_bajo, validar_no_enlace,
        validar_raiz_datos_quimera, MAX_MANIFIESTO_BYTES,
    },
    instalacion_tipos::{
        calcular_sha256_conjunto, validar_commit_sha, validar_contenido_texto, validar_proyecto_id,
        validar_sha256_hex, ArchivoLocalLeido, MAX_BYTES_ARCHIVO,
    },
    reforzado_analisis::{analizar_elemento_reforzado, compatibilidad_agentes_reforzados},
    reforzado_tipos::{
        validar_politica_reforzada, AnalisisReforzado, DetalleReforzado, ElementoReforzado,
        ManifiestoReforzados, RespuestaReforzados, SolicitudActivacionReforzada,
        SolicitudAprobacionReforzada, CONFIRMACION_ACTIVAR, VERSION_REFORZADOS,
    },
};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub use crate::biblioteca::reforzado_entrega::{
    preparar_entrega_reforzados, ruta_mcp_config_activo, EntregaReforzados, RUTA_APORTE_MCP_CONFIG,
};
pub use crate::biblioteca::reforzado_propuesta::{
    aprobar_propuesta_reforzada, descartar_propuesta_reforzada, preparar_propuesta_reforzada,
};

pub(super) fn ruta_manifiesto_reforzados(data: &Path, proyecto_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id).join("reforzados.json")
}

fn ruta_contenido_reforzado(data: &Path, proyecto_id: &str, elemento_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id)
        .join("contenido-reforzado")
        .join(clave_elemento(elemento_id))
}

pub(super) fn leer_manifiesto_reforzados(
    data: &Path,
    proyecto_id: &str,
) -> Result<Option<ManifiestoReforzados>, String> {
    validar_raiz_datos_quimera(data)?;
    let carpeta_proy = ruta_carpeta_proyecto(data, proyecto_id);
    validar_no_enlace(&data.join("proyectos"))?;
    validar_no_enlace(&carpeta_proy)?;
    let ruta = ruta_manifiesto_reforzados(data, proyecto_id);
    validar_no_enlace(&ruta)?;
    if !ruta.try_exists().map_err(|_| "BIBLIOTECA_DATOS: no se pudo consultar el manifiesto")? {
        return Ok(None);
    }
    let manifiesto: ManifiestoReforzados = leer_json(&ruta, MAX_MANIFIESTO_BYTES)
        .ok_or("BIBLIOTECA_DATOS: manifiesto de MCPs y plugins dañado o ilegible; se conserva sin modificar")?;
    if manifiesto.version != VERSION_REFORZADOS || manifiesto.proyecto_id != proyecto_id {
        return Err("BIBLIOTECA_DATOS: manifiesto de MCPs y plugins incompatible; se conserva sin modificar".into());
    }
    Ok(Some(manifiesto))
}

pub fn activar_reforzado(
    data: &Path,
    solicitud: &SolicitudActivacionReforzada,
    ahora: u64,
) -> Result<ElementoReforzado, String> {
    validar_raiz_datos_quimera(data)?;
    if !solicitud.primera_confirmacion || !solicitud.segunda_confirmacion {
        return Err(
            "BIBLIOTECA_APROBACION: se requiere completar la primera y la segunda confirmación antes de activar."
                .into(),
        );
    }
    if !solicitud
        .confirmacion_texto
        .trim()
        .eq_ignore_ascii_case(CONFIRMACION_ACTIVAR)
    {
        return Err(format!(
            "BIBLIOTECA_APROBACION: escribe '{CONFIRMACION_ACTIVAR}' en la segunda confirmación para activar."
        ));
    }

    let proyecto_id = validar_proyecto_id(&solicitud.proyecto_id)?;
    let commit_pedido = validar_commit_sha(&solicitud.commit_sha)?;
    let sha_pedido = validar_sha256_hex(&solicitud.sha256_total)?;
    let id_limpio = solicitud.id.trim();
    if id_limpio.is_empty() {
        return Err("BIBLIOTECA_DATOS: falta el identificador del elemento a activar.".into());
    }

    // La confirmación y los bytes deben pertenecer a la misma versión durante toda la activación.
    let _escritura = super::instalacion_disco::bloquear_proyecto(data, &proyecto_id)?;
    let detalle = leer_reforzado(data, &proyecto_id, id_limpio)?;
    let _ = validar_politica_reforzada(
        detalle.elemento.tipo,
        detalle.elemento.skillspector.as_ref(),
    )?;

    if detalle.elemento.commit_sha != commit_pedido || detalle.elemento.sha256_total != sha_pedido {
        return Err(
            "BIBLIOTECA_INTEGRIDAD: el commit o la huella SHA-256 no coinciden con la copia local."
                .into(),
        );
    }
    if detalle.archivos.is_empty() || detalle.archivos.iter().any(|a| !a.integro) {
        return Err(
            "BIBLIOTECA_INTEGRIDAD: un archivo local fue alterado o falta; reinstala antes de activar."
                .into(),
        );
    }

    let pares_hash: Vec<(String, String, usize)> = detalle
        .archivos
        .iter()
        .map(|a| (a.ruta_relativa.clone(), a.sha256.clone(), a.bytes))
        .collect();
    let sha_disco = calcular_sha256_conjunto(&detalle.elemento.commit_sha, &pares_hash);
    if sha_disco != detalle.elemento.sha256_total {
        return Err(
            "BIBLIOTECA_INTEGRIDAD: la huella SHA-256 actual no coincide con lo aprobado.".into(),
        );
    }

    let pares_texto: Vec<(String, String)> = detalle
        .archivos
        .iter()
        .map(|a| (a.ruta_relativa.clone(), a.contenido.clone()))
        .collect();
    let analisis_actual = analizar_elemento_reforzado(
        detalle.elemento.tipo,
        None,
        None,
        &pares_texto,
    );
    if !analisis_actual.tiene_contenido_activable {
        let motivo = analisis_actual.motivo_no_activable.unwrap_or_else(|| {
            "El elemento no contiene servidores MCP ni guías seguras activables.".into()
        });
        return Err(format!("BIBLIOTECA_POLITICA: {motivo}"));
    }

    let mut manifiesto = leer_manifiesto_reforzados(data, &proyecto_id)?.ok_or_else(|| {
        "BIBLIOTECA_NO_ENCONTRADO: no hay MCPs ni plugins instalados en este proyecto.".to_string()
    })?;
    let el = manifiesto
        .elementos
        .iter_mut()
        .find(|e| e.id == id_limpio)
        .ok_or_else(|| {
            "BIBLIOTECA_NO_ENCONTRADO: elemento no encontrado en este proyecto.".to_string()
        })?;
    el.activo = true;
    el.doble_confirmacion = true;
    el.activado_en = Some(ahora);
    // Conserva bloqueos declarados previamente (por ejemplo `contains` o `installCommand` del catálogo)
    // y actualiza los derivados de los archivos locales verificados.
    let mut bloqueados_combinados = el.analisis.componentes_bloqueados.clone();
    for b in analisis_actual.componentes_bloqueados {
        if !bloqueados_combinados
            .iter()
            .any(|prev| prev.categoria == b.categoria && prev.detalle == b.detalle)
        {
            bloqueados_combinados.push(b);
        }
    }
    el.analisis = AnalisisReforzado {
        componentes_bloqueados: bloqueados_combinados,
        ..analisis_actual
    };
    let actualizado = el.clone();
    manifiesto.actualizado_en = ahora;
    escribir_json_atomico(&ruta_manifiesto_reforzados(data, &proyecto_id), &manifiesto)?;
    Ok(actualizado)
}

pub fn desactivar_reforzado(
    data: &Path,
    proyecto_id_crudo: &str,
    elemento_id: &str,
    ahora: u64,
) -> Result<ElementoReforzado, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let id_limpio = elemento_id.trim();
    if id_limpio.is_empty() {
        return Err("BIBLIOTECA_DATOS: falta el identificador del elemento a desactivar.".into());
    }
    let _escritura = super::instalacion_disco::bloquear_proyecto(data, &proyecto_id)?;
    let mut manifiesto = leer_manifiesto_reforzados(data, &proyecto_id)?.ok_or_else(|| {
        "BIBLIOTECA_NO_ENCONTRADO: no hay MCPs ni plugins instalados en este proyecto.".to_string()
    })?;
    let el = manifiesto
        .elementos
        .iter_mut()
        .find(|e| e.id == id_limpio)
        .ok_or_else(|| {
            "BIBLIOTECA_NO_ENCONTRADO: elemento no encontrado en este proyecto.".to_string()
        })?;
    el.activo = false;
    el.doble_confirmacion = false;
    el.activado_en = None;
    let actualizado = el.clone();
    manifiesto.actualizado_en = ahora;
    escribir_json_atomico(&ruta_manifiesto_reforzados(data, &proyecto_id), &manifiesto)?;
    Ok(actualizado)
}

pub fn listar_reforzados(
    data: &Path,
    proyecto_id_crudo: &str,
    tipo_filtro: Option<&str>,
    texto_filtro: Option<&str>,
) -> Result<RespuestaReforzados, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let manifiesto = leer_manifiesto_reforzados(data, &proyecto_id)?;

    let mut conteos = BTreeMap::new();
    for t in [TipoElemento::Mcps, TipoElemento::Plugins] {
        conteos.insert(t.clave().to_string(), 0usize);
    }

    let compat_general = compatibilidad_agentes_reforzados(true, true);

    let Some(m) = manifiesto else {
        return Ok(RespuestaReforzados {
            version: VERSION_REFORZADOS,
            proyecto_id: proyecto_id.clone(),
            proyecto_nombre: None,
            ubicacion: etiqueta_ubicacion(&proyecto_id),
            total: 0,
            total_activos: 0,
            conteos,
            compatibilidad_agentes: compat_general,
            elementos: Vec::new(),
        });
    };

    let mut total_activos = 0usize;
    for el in &m.elementos {
        *conteos.entry(el.tipo.clave().to_string()).or_insert(0) += 1;
        if el.activo && el.doble_confirmacion {
            total_activos += 1;
        }
    }

    let tipo_buscado = tipo_filtro
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "todos")
        .and_then(TipoElemento::desde_clave);
    let palabras: Vec<String> = texto_filtro
        .unwrap_or("")
        .split_whitespace()
        .take(8)
        .map(|s| s.to_lowercase())
        .collect();

    let elementos: Vec<ElementoReforzado> = m
        .elementos
        .into_iter()
        .filter(|el| tipo_buscado.is_none_or(|t| el.tipo == t))
        .filter(|el| {
            if palabras.is_empty() {
                return true;
            }
            let bolsa = format!(
                "{} {} {} {} {}",
                el.name,
                el.description,
                el.category,
                el.path,
                el.author.as_deref().unwrap_or("")
            )
            .to_lowercase();
            palabras.iter().all(|p| bolsa.contains(p))
        })
        .collect();

    Ok(RespuestaReforzados {
        version: VERSION_REFORZADOS,
        proyecto_id: proyecto_id.clone(),
        proyecto_nombre: m.proyecto_nombre,
        ubicacion: etiqueta_ubicacion(&proyecto_id),
        total: elementos.len(),
        total_activos,
        conteos,
        compatibilidad_agentes: compat_general,
        elementos,
    })
}

pub fn leer_reforzado(
    data: &Path,
    proyecto_id_crudo: &str,
    elemento_id: &str,
) -> Result<DetalleReforzado, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let id_limpio = elemento_id.trim();
    if id_limpio.is_empty() {
        return Err("BIBLIOTECA_DATOS: falta el identificador del elemento reforzado.".into());
    }
    let manifiesto = leer_manifiesto_reforzados(data, &proyecto_id)?.ok_or_else(|| {
        "BIBLIOTECA_NO_ENCONTRADO: no hay MCPs ni plugins instalados en este proyecto.".to_string()
    })?;
    let elemento = manifiesto
        .elementos
        .into_iter()
        .find(|e| e.id == id_limpio)
        .ok_or_else(|| {
            "BIBLIOTECA_NO_ENCONTRADO: MCP o plugin no instalado en este proyecto.".to_string()
        })?;

    let carpeta_contenido = ruta_carpeta_proyecto(data, &proyecto_id).join("contenido-reforzado");
    validar_no_enlace(&carpeta_contenido)?;
    let carpeta_el = ruta_contenido_reforzado(data, &proyecto_id, &elemento.id);
    validar_no_enlace(&carpeta_el)?;
    let mut archivos = Vec::with_capacity(elemento.archivos.len());
    for arch in &elemento.archivos {
        let ruta_disco = ruta_segura_bajo(&carpeta_el, &arch.ruta_relativa)?;
        let meta = fs::symlink_metadata(&ruta_disco).map_err(|_| {
            format!(
                "BIBLIOTECA_INTEGRIDAD: falta el archivo local '{}'.",
                arch.ruta_relativa
            )
        })?;
        if meta.file_type().is_symlink()
            || !meta.is_file()
            || meta.len() > MAX_BYTES_ARCHIVO as u64
        {
            return Err(format!(
                "BIBLIOTECA_INTEGRIDAD: el archivo local '{}' no es válido.",
                arch.ruta_relativa
            ));
        }
        let bytes = fs::read(&ruta_disco).map_err(|_| {
            format!(
                "BIBLIOTECA_DATOS: no se pudo leer el archivo local '{}'.",
                arch.ruta_relativa
            )
        })?;
        let contenido = validar_contenido_texto(&arch.ruta_relativa, &bytes)?;
        let sha_actual = sha256_hex(contenido.as_bytes());
        archivos.push(ArchivoLocalLeido {
            nombre: arch.nombre.clone(),
            ruta_relativa: arch.ruta_relativa.clone(),
            ruta_repo: arch.ruta_repo.clone(),
            sha256: sha_actual.clone(),
            bytes: contenido.len(),
            contenido,
            integro: sha_actual == arch.sha256,
        });
    }

    Ok(DetalleReforzado {
        version: VERSION_REFORZADOS,
        proyecto_id: proyecto_id.clone(),
        proyecto_nombre: manifiesto.proyecto_nombre,
        ubicacion: etiqueta_ubicacion(&proyecto_id),
        elemento,
        archivos,
    })
}

pub fn quitar_reforzado(
    data: &Path,
    proyecto_id_crudo: &str,
    elemento_id: &str,
    ahora: u64,
) -> Result<bool, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let id_limpio = elemento_id.trim();
    if id_limpio.is_empty() {
        return Err("BIBLIOTECA_DATOS: falta el identificador del elemento a quitar.".into());
    }
    let _escritura = super::instalacion_disco::bloquear_proyecto(data, &proyecto_id)?;
    let Some(mut manifiesto) = leer_manifiesto_reforzados(data, &proyecto_id)? else {
        return Ok(false);
    };
    let antes = manifiesto.elementos.len();
    manifiesto.elementos.retain(|e| e.id != id_limpio);
    if manifiesto.elementos.len() == antes {
        return Ok(false);
    }
    manifiesto.actualizado_en = ahora;
    escribir_json_atomico(&ruta_manifiesto_reforzados(data, &proyecto_id), &manifiesto)?;
    let carpeta_contenido = ruta_carpeta_proyecto(data, &proyecto_id).join("contenido-reforzado");
    validar_no_enlace(&carpeta_contenido)?;
    let carpeta_el = ruta_contenido_reforzado(data, &proyecto_id, id_limpio);
    eliminar_arbol_seguro(&carpeta_el)?;
    Ok(true)
}

pub fn comando_reforzado(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let ahora = ahora_unix();
    match accion {
        "listar_reforzados" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let tipo = datos.get("tipo").and_then(Value::as_str);
            let texto = datos.get("texto").and_then(Value::as_str);
            let resp = listar_reforzados(data, proyecto_id, tipo, texto)?;
            serde_json::to_value(resp).map_err(|_| {
                "BIBLIOTECA_DATOS: no se pudo serializar la lista de MCPs y plugins.".into()
            })
        }
        "detalle_reforzado" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento.")?;
            let det = leer_reforzado(data, proyecto_id, id)?;
            serde_json::to_value(det).map_err(|_| {
                "BIBLIOTECA_DATOS: no se pudo serializar el detalle del MCP o plugin.".into()
            })
        }
        "aprobar_reforzado" => {
            let solicitud: SolicitudAprobacionReforzada = serde_json::from_value(datos)
                .map_err(|_| "BIBLIOTECA_APROBACION: datos de aprobación reforzada inválidos.".to_string())?;
            let instalado = aprobar_propuesta_reforzada(data, &solicitud, ahora)?;
            serde_json::to_value(instalado)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el elemento instalado.".into())
        }
        "descartar_propuesta_reforzada" => {
            let propuesta_id = datos
                .get("propuestaId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROPUESTA: falta el identificador de propuesta.")?;
            let descartada = descartar_propuesta_reforzada(data, propuesta_id)?;
            Ok(json!({ "version": VERSION_REFORZADOS, "descartada": descartada }))
        }
        "activar_reforzado" => {
            let solicitud: SolicitudActivacionReforzada = serde_json::from_value(datos)
                .map_err(|_| "BIBLIOTECA_APROBACION: datos de activación inválidos.".to_string())?;
            let activado = activar_reforzado(data, &solicitud, ahora)?;
            serde_json::to_value(activado)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el elemento activado.".into())
        }
        "desactivar_reforzado" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento.")?;
            let desactivado = desactivar_reforzado(data, proyecto_id, id, ahora)?;
            serde_json::to_value(desactivado).map_err(|_| {
                "BIBLIOTECA_DATOS: no se pudo serializar el elemento desactivado.".into()
            })
        }
        "quitar_reforzado" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento.")?;
            let quitado = quitar_reforzado(data, proyecto_id, id, ahora)?;
            Ok(json!({ "version": VERSION_REFORZADOS, "quitado": quitado, "id": id }))
        }
        _ => Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into()),
    }
}
