//! Motor puro de instalación, actualización y borrado por proyecto (L3).
use crate::biblioteca::{
    cache::{ahora_unix, sha256_hex},
    esquema::{validar_ruta_relativa, ElementoCatalogo, TipoElemento},
    instalacion_disco::{
        asegurar_carpeta_segura, clave_elemento, clave_proyecto, eliminar_arbol_seguro,
        escribir_bytes_atomico, escribir_json_atomico, etiqueta_ubicacion, leer_json,
        leer_manifiesto, podar_propuestas, ruta_carpeta_proyecto, ruta_contenido_elemento,
        ruta_manifiesto_proyecto, ruta_propuesta, ruta_segura_bajo, validar_no_enlace,
        MAX_PROPUESTA_BYTES,
    },
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub use crate::biblioteca::instalacion_disco::validar_raiz_datos_quimera;
pub use crate::biblioteca::instalacion_tipos::{
    calcular_sha256_conjunto, es_tipo_instalable, parsear_commit_github,
    ruta_relativa_desde_archivo, validar_commit_sha, validar_contenido_texto,
    validar_politica_y_seguridad, validar_propuesta_id, validar_proyecto_id,
    validar_ruta_instalacion, validar_sha256_hex, ArchivoDescargado, ArchivoInstalado,
    ArchivoLocalLeido, ArchivoPropuesta, CommitRemoto, DetalleInstalado, ElementoInstalado,
    EstadoCambioArchivo, ManifiestoProyecto, PropuestaInstalacion, RespuestaInstalados,
    SolicitudAprobacion, FUENTE_REPO_OFICIAL, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO,
    MAX_BYTES_ELEMENTO, MAX_INSTALADOS_PROYECTO, MAX_PROPUESTAS_PENDIENTES, TTL_PROPUESTA_SEGS,
    VERSION_INSTALADOS,
};

fn recortar_opcional(texto: Option<&str>, max_chars: usize) -> Option<String> {
    let limpio: String = texto?.trim().chars().take(max_chars).collect();
    (!limpio.is_empty()).then_some(limpio)
}

pub fn preparar_propuesta(
    data: &Path,
    proyecto_id_crudo: &str,
    proyecto_nombre: Option<&str>,
    elemento: &ElementoCatalogo,
    commit: &CommitRemoto,
    archivos_descargados: &[ArchivoDescargado],
    ahora: u64,
) -> Result<PropuestaInstalacion, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let requiere_precaucion =
        validar_politica_y_seguridad(elemento.tipo, super::seguridad::revision(elemento).as_ref())?;
    let commit_sha = validar_commit_sha(&commit.sha)?;

    if archivos_descargados.is_empty() {
        return Err("BIBLIOTECA_ARCHIVO: el elemento no contiene archivos descargables para revisar.".into());
    }
    if archivos_descargados.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: Este elemento trae {} archivos; el máximo es {MAX_ARCHIVOS_ELEMENTO}.",
            archivos_descargados.len()
        ));
    }

    let existente = leer_manifiesto(data, &proyecto_id)?
        .and_then(|m| m.elementos.into_iter().find(|e| e.id == elemento.id));
    let hashes_anteriores: BTreeMap<String, String> = existente
        .as_ref()
        .map(|e| {
            e.archivos
                .iter()
                .map(|a| (a.ruta_relativa.clone(), a.sha256.clone()))
                .collect()
        })
        .unwrap_or_default();

    let mut vistas = BTreeSet::new();
    let mut archivos = Vec::with_capacity(archivos_descargados.len());
    let mut pares_hash = Vec::with_capacity(archivos_descargados.len());
    let mut bytes_totales = 0usize;

    for descargado in archivos_descargados {
        let ruta_relativa = validar_ruta_instalacion(&descargado.ruta_relativa)?;
        let ruta_repo = validar_ruta_relativa(&descargado.ruta_repo)?;
        if !vistas.insert(ruta_relativa.clone()) {
            return Err(format!(
                "BIBLIOTECA_RUTA: archivo duplicado en la propuesta ('{ruta_relativa}')."
            ));
        }
        let contenido = validar_contenido_texto(&ruta_relativa, &descargado.bytes)?;
        let bytes = contenido.len();
        bytes_totales = bytes_totales.saturating_add(bytes);
        if bytes_totales > MAX_BYTES_ELEMENTO {
            return Err(format!(
                "BIBLIOTECA_LIMITE: Los archivos de este elemento superan el máximo de {} MiB en total.",
                MAX_BYTES_ELEMENTO / (1024 * 1024)
            ));
        }
        let sha256 = sha256_hex(contenido.as_bytes());
        let estado_cambio = match hashes_anteriores.get(&ruta_relativa) {
            None => EstadoCambioArchivo::Nuevo,
            Some(prev) if prev == &sha256 => EstadoCambioArchivo::SinCambios,
            Some(_) => EstadoCambioArchivo::Modificado,
        };
        let nombre = if descargado.nombre.trim().is_empty() {
            ruta_relativa
                .rsplit('/')
                .next()
                .unwrap_or(&ruta_relativa)
                .to_string()
        } else {
            descargado.nombre.trim().chars().take(120).collect()
        };
        pares_hash.push((ruta_relativa.clone(), sha256.clone(), bytes));
        archivos.push(ArchivoPropuesta {
            nombre,
            ruta_relativa,
            ruta_repo,
            sha256,
            bytes,
            contenido,
            estado_cambio,
        });
    }

    archivos.sort_by(|a, b| a.ruta_relativa.cmp(&b.ruta_relativa));
    let archivos_eliminados: Vec<String> = hashes_anteriores
        .keys()
        .filter(|ruta| !vistas.contains(*ruta))
        .cloned()
        .collect();

    let sha256_total = calcular_sha256_conjunto(&commit_sha, &pares_hash);
    let es_actualizacion = existente.is_some();
    let commit_anterior = existente.as_ref().map(|e| e.commit_sha.clone());
    let sha256_anterior = existente.as_ref().map(|e| e.sha256_total.clone());
    let hay_cambios = match &existente {
        None => true,
        Some(prev) => prev.commit_sha != commit_sha || prev.sha256_total != sha256_total,
    };

    let propuesta_id = format!("prop-{}", uuid::Uuid::new_v4().simple());
    let propuesta = PropuestaInstalacion {
        version: VERSION_INSTALADOS,
        propuesta_id: propuesta_id.clone(),
        proyecto_id,
        proyecto_nombre: recortar_opcional(proyecto_nombre, 120),
        elemento_id: elemento.id.clone(),
        tipo: elemento.tipo,
        name: elemento.name.clone(),
        path: elemento.path.clone(),
        category: elemento.category.clone(),
        description: elemento.description.clone(),
        author: elemento.author.clone(),
        repo: elemento.repo.clone(),
        version_elemento: elemento.version.clone(),
        license: elemento.license.clone(),
        skillspector: super::seguridad::revision(elemento),
        requiere_confirmar_precaucion: requiere_precaucion,
        fuente_repo: FUENTE_REPO_OFICIAL.into(),
        commit_sha,
        commit_fecha: commit.fecha.clone(),
        sha256_total,
        bytes_totales,
        creada_en: ahora,
        es_actualizacion,
        hay_cambios,
        commit_anterior,
        sha256_anterior,
        archivos,
        archivos_eliminados,
    };

    let carpeta_propuestas = asegurar_carpeta_segura(data, &["propuestas"])?;
    escribir_json_atomico(&ruta_propuesta(data, &propuesta_id), &propuesta)?;
    podar_propuestas(&carpeta_propuestas, ahora);
    Ok(propuesta)
}

pub fn aprobar_propuesta(
    data: &Path,
    solicitud: &SolicitudAprobacion,
    ahora: u64,
) -> Result<ElementoInstalado, String> {
    validar_raiz_datos_quimera(data)?;
    if !solicitud.aprobado {
        return Err("BIBLIOTECA_APROBACION: se requiere aprobación explícita antes de instalar.".into());
    }
    let proyecto_id = validar_proyecto_id(&solicitud.proyecto_id)?;
    let propuesta_id = validar_propuesta_id(&solicitud.propuesta_id)?;
    let commit_pedido = validar_commit_sha(&solicitud.commit_sha)?;
    let sha_pedido = validar_sha256_hex(&solicitud.sha256_total)?;
    let _escritura = super::instalacion_disco::bloquear_proyecto(data, &proyecto_id)?;

    let ruta_prop = ruta_propuesta(data, &propuesta_id);
    validar_no_enlace(&data.join("propuestas"))?;
    validar_no_enlace(&ruta_prop)?;
    let propuesta: PropuestaInstalacion = leer_json(&ruta_prop, MAX_PROPUESTA_BYTES).ok_or_else(|| {
        "BIBLIOTECA_PROPUESTA: la propuesta no existe o expiró; vuelve a revisar los archivos.".to_string()
    })?;

    if propuesta.version != VERSION_INSTALADOS
        || propuesta.propuesta_id != propuesta_id
        || propuesta.proyecto_id != proyecto_id
    {
        return Err("BIBLIOTECA_PROPUESTA: la propuesta no corresponde a este proyecto.".into());
    }
    if ahora >= propuesta.creada_en
        && ahora.saturating_sub(propuesta.creada_en) >= TTL_PROPUESTA_SEGS
    {
        let _ = fs::remove_file(&ruta_prop);
        return Err("BIBLIOTECA_PROPUESTA: la propuesta expiró; vuelve a revisar todos los archivos.".into());
    }

    let requiere_precaucion =
        validar_politica_y_seguridad(propuesta.tipo, propuesta.skillspector.as_ref())? |
        validar_politica_y_seguridad(propuesta.tipo, super::seguridad::revision_actual(data, &propuesta.elemento_id).as_ref())?;
    if requiere_precaucion && !solicitud.acepto_precaucion {
        return Err(
            "BIBLIOTECA_APROBACION: debes confirmar que revisaste el aviso de precaución (CAUTION)."
                .into(),
        );
    }

    let commit_prop = validar_commit_sha(&propuesta.commit_sha)?;
    if commit_prop != commit_pedido {
        return Err("BIBLIOTECA_INTEGRIDAD: el commit fijado no coincide con la propuesta aprobada.".into());
    }
    if propuesta.archivos.is_empty() || propuesta.archivos.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err("BIBLIOTECA_LIMITE: cantidad de archivos fuera de rango en la propuesta.".into());
    }

    let revisados: BTreeSet<&str> = solicitud
        .archivos_revisados
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();

    let mut pares_hash = Vec::with_capacity(propuesta.archivos.len());
    let mut archivos_instalados = Vec::with_capacity(propuesta.archivos.len());
    let mut bytes_totales = 0usize;
    let mut vistas = BTreeSet::new();

    for arch in &propuesta.archivos {
        let ruta_rel = validar_ruta_instalacion(&arch.ruta_relativa)?;
        let _ = validar_ruta_relativa(&arch.ruta_repo)?;
        if !vistas.insert(ruta_rel.clone()) {
            return Err("BIBLIOTECA_RUTA: archivo duplicado al aprobar.".into());
        }
        if !revisados.contains(ruta_rel.as_str()) {
            return Err(format!(
                "BIBLIOTECA_APROBACION: debes revisar todos los archivos antes de aprobar (falta '{ruta_rel}')."
            ));
        }
        let texto = validar_contenido_texto(&ruta_rel, arch.contenido.as_bytes())?;
        let sha_real = sha256_hex(texto.as_bytes());
        if sha_real != arch.sha256 {
            return Err("BIBLIOTECA_INTEGRIDAD: el hash de un archivo no coincide con lo revisado.".into());
        }
        bytes_totales = bytes_totales.saturating_add(texto.len());
        if bytes_totales > MAX_BYTES_ELEMENTO {
            return Err("BIBLIOTECA_LIMITE: el total de bytes excede el máximo permitido.".into());
        }
        pares_hash.push((ruta_rel.clone(), sha_real.clone(), texto.len()));
        archivos_instalados.push(ArchivoInstalado {
            nombre: arch.nombre.clone(),
            ruta_relativa: ruta_rel,
            ruta_repo: arch.ruta_repo.clone(),
            sha256: sha_real,
            bytes: texto.len(),
        });
    }

    let sha_recalculado = calcular_sha256_conjunto(&commit_prop, &pares_hash);
    if sha_recalculado != propuesta.sha256_total || sha_recalculado != sha_pedido {
        return Err("BIBLIOTECA_INTEGRIDAD: la huella SHA-256 no coincide con la propuesta revisada.".into());
    }

    let mut manifiesto = leer_manifiesto(data, &proyecto_id)?.unwrap_or(ManifiestoProyecto {
        version: VERSION_INSTALADOS,
        proyecto_id: proyecto_id.clone(),
        proyecto_nombre: propuesta.proyecto_nombre.clone(),
        actualizado_en: ahora,
        elementos: Vec::new(),
    });
    if propuesta.proyecto_nombre.is_some() {
        manifiesto.proyecto_nombre = propuesta.proyecto_nombre.clone();
    }

    let pos_existente = manifiesto
        .elementos
        .iter()
        .position(|e| e.id == propuesta.elemento_id);
    if pos_existente.is_none() && manifiesto.elementos.len() >= MAX_INSTALADOS_PROYECTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: este proyecto alcanzó el máximo de {MAX_INSTALADOS_PROYECTO} elementos instalados."
        ));
    }

    let hash_proy = clave_proyecto(&proyecto_id);
    let hash_el = clave_elemento(&propuesta.elemento_id);
    let carpeta_contenido = asegurar_carpeta_segura(data, &["proyectos", &hash_proy, "contenido"])?;
    let destino_elemento = carpeta_contenido.join(&hash_el);
    let temporal_dir = carpeta_contenido.join(format!(".tmp-inst-{}", uuid::Uuid::new_v4()));
    validar_no_enlace(&destino_elemento)?;
    fs::create_dir(&temporal_dir)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo preparar el directorio temporal de instalación.".to_string())?;

    let escritura = (|| -> Result<(), String> {
        for arch in &propuesta.archivos {
            let ruta_destino = ruta_segura_bajo(&temporal_dir, &arch.ruta_relativa)?;
            if let Some(padre) = ruta_destino.parent() {
                fs::create_dir_all(padre)
                    .map_err(|_| "BIBLIOTECA_DATOS: no se pudo crear subcarpeta de archivo.".to_string())?;
            }
            let ruta_destino = ruta_segura_bajo(&temporal_dir, &arch.ruta_relativa)?;
            escribir_bytes_atomico(&ruta_destino, arch.contenido.as_bytes())?;
        }
        Ok(())
    })();
    if let Err(err) = escritura {
        let _ = eliminar_arbol_seguro(&temporal_dir);
        return Err(err);
    }

    let respaldo_dir = carpeta_contenido.join(format!(".bak-inst-{}", uuid::Uuid::new_v4()));
    let habia_previo = fs::symlink_metadata(&destino_elemento).is_ok();
    if habia_previo && fs::rename(&destino_elemento, &respaldo_dir).is_err() {
        let _ = eliminar_arbol_seguro(&temporal_dir);
        return Err("BIBLIOTECA_DATOS: no se pudo preparar el reemplazo del elemento instalado.".into());
    }
    if fs::rename(&temporal_dir, &destino_elemento).is_err() {
        let _ = eliminar_arbol_seguro(&temporal_dir);
        if habia_previo {
            let _ = fs::rename(&respaldo_dir, &destino_elemento);
        }
        return Err("BIBLIOTECA_DATOS: no se pudo confirmar los archivos instalados.".into());
    }

    let instalado_en = pos_existente
        .map(|i| manifiesto.elementos[i].instalado_en)
        .unwrap_or(ahora);
    let registro = ElementoInstalado {
        id: propuesta.elemento_id.clone(),
        tipo: propuesta.tipo,
        name: propuesta.name,
        path: propuesta.path,
        category: propuesta.category,
        description: propuesta.description,
        author: propuesta.author,
        repo: propuesta.repo,
        version: propuesta.version_elemento,
        license: propuesta.license,
        skillspector: propuesta.skillspector,
        fuente_repo: propuesta.fuente_repo,
        commit_sha: commit_prop,
        commit_fecha: propuesta.commit_fecha,
        sha256_total: sha_recalculado,
        bytes_totales,
        instalado_en,
        actualizado_en: ahora,
        archivos: archivos_instalados,
    };

    if let Some(idx) = pos_existente {
        manifiesto.elementos[idx] = registro.clone();
    } else {
        manifiesto.elementos.push(registro.clone());
    }
    manifiesto
        .elementos
        .sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    manifiesto.actualizado_en = ahora;

    let ruta_manifiesto = ruta_manifiesto_proyecto(data, &proyecto_id);
    if let Err(err) = escribir_json_atomico(&ruta_manifiesto, &manifiesto) {
        let _ = eliminar_arbol_seguro(&destino_elemento);
        if habia_previo {
            let _ = fs::rename(&respaldo_dir, &destino_elemento);
        }
        return Err(err);
    }

    if habia_previo {
        let _ = eliminar_arbol_seguro(&respaldo_dir);
    }
    let _ = fs::remove_file(&ruta_prop);
    Ok(registro)
}

pub fn descartar_propuesta(data: &Path, propuesta_id_crudo: &str) -> Result<bool, String> {
    validar_raiz_datos_quimera(data)?;
    let propuesta_id = validar_propuesta_id(propuesta_id_crudo)?;
    let ruta = ruta_propuesta(data, &propuesta_id);
    validar_no_enlace(&data.join("propuestas"))?;
    validar_no_enlace(&ruta)?;
    if ruta.exists() {
        fs::remove_file(&ruta)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo descartar la propuesta.".to_string())?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn listar_instalados(
    data: &Path,
    proyecto_id_crudo: &str,
    tipo_filtro: Option<&str>,
    texto_filtro: Option<&str>,
) -> Result<RespuestaInstalados, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let manifiesto = leer_manifiesto(data, &proyecto_id)?;

    let mut conteos = BTreeMap::new();
    for t in [TipoElemento::Skills, TipoElemento::Agents, TipoElemento::Commands] {
        conteos.insert(t.clave().to_string(), 0usize);
    }

    let Some(m) = manifiesto else {
        return Ok(RespuestaInstalados {
            version: VERSION_INSTALADOS,
            proyecto_id: proyecto_id.clone(),
            proyecto_nombre: None,
            ubicacion: etiqueta_ubicacion(&proyecto_id),
            total: 0,
            conteos,
            elementos: Vec::new(),
        });
    };

    for el in &m.elementos {
        *conteos.entry(el.tipo.clave().to_string()).or_insert(0) += 1;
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

    let elementos: Vec<ElementoInstalado> = m
        .elementos
        .into_iter()
        .filter(|el| tipo_buscado.is_none_or(|t| el.tipo == t))
        .filter(|el| {
            if palabras.is_empty() {
                return true;
            }
            let nombre = el.name.to_lowercase();
            let desc = el.description.to_lowercase();
            let cat = el.category.to_lowercase();
            let ruta = el.path.to_lowercase();
            let autor = el.author.as_deref().unwrap_or("").to_lowercase();
            palabras.iter().all(|p| {
                nombre.contains(p)
                    || desc.contains(p)
                    || cat.contains(p)
                    || ruta.contains(p)
                    || autor.contains(p)
            })
        })
        .collect();

    Ok(RespuestaInstalados {
        version: VERSION_INSTALADOS,
        proyecto_id: proyecto_id.clone(),
        proyecto_nombre: m.proyecto_nombre,
        ubicacion: etiqueta_ubicacion(&proyecto_id),
        total: elementos.len(),
        conteos,
        elementos,
    })
}

pub fn leer_instalado(
    data: &Path,
    proyecto_id_crudo: &str,
    elemento_id: &str,
) -> Result<DetalleInstalado, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let id_limpio = elemento_id.trim();
    if id_limpio.is_empty() {
        return Err("BIBLIOTECA_DATOS: falta el identificador del elemento instalado.".into());
    }
    let manifiesto = leer_manifiesto(data, &proyecto_id)?
        .ok_or_else(|| "BIBLIOTECA_NO_ENCONTRADO: no hay elementos instalados en este proyecto.".to_string())?;
    let elemento = manifiesto
        .elementos
        .into_iter()
        .find(|e| e.id == id_limpio)
        .ok_or_else(|| "BIBLIOTECA_NO_ENCONTRADO: elemento no instalado en este proyecto.".to_string())?;

    let archivos = leer_archivos_instalados(data, &proyecto_id, &elemento)?;
    Ok(DetalleInstalado {
        version: VERSION_INSTALADOS,
        proyecto_id: proyecto_id.clone(),
        proyecto_nombre: manifiesto.proyecto_nombre,
        ubicacion: etiqueta_ubicacion(&proyecto_id),
        elemento,
        archivos,
    })
}
pub(super) fn leer_archivos_instalados(
    data: &Path,
    proyecto_id: &str,
    elemento: &ElementoInstalado,
) -> Result<Vec<ArchivoLocalLeido>, String> {
    let carpeta_contenido = ruta_carpeta_proyecto(data, proyecto_id).join("contenido");
    validar_no_enlace(&carpeta_contenido)?;
    let carpeta_el = ruta_contenido_elemento(data, proyecto_id, &elemento.id);
    validar_no_enlace(&carpeta_el)?;
    let mut archivos = Vec::with_capacity(elemento.archivos.len());
    for arch in &elemento.archivos {
        let ruta_disco = ruta_segura_bajo(&carpeta_el, &arch.ruta_relativa)?;
        let meta = fs::symlink_metadata(&ruta_disco).map_err(|_| {
            format!("BIBLIOTECA_INTEGRIDAD: falta el archivo local '{}'.", arch.ruta_relativa)
        })?;
        if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > MAX_BYTES_ARCHIVO as u64 {
            return Err(format!(
                "BIBLIOTECA_INTEGRIDAD: el archivo local '{}' no es válido.",
                arch.ruta_relativa
            ));
        }
        let bytes = fs::read(&ruta_disco).map_err(|_| {
            format!("BIBLIOTECA_DATOS: no se pudo leer el archivo local '{}'.", arch.ruta_relativa)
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

    Ok(archivos)
}


pub fn quitar_instalado(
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
    let Some(mut manifiesto) = leer_manifiesto(data, &proyecto_id)? else {
        return Ok(false);
    };
    if let Some(elemento) = manifiesto.elementos.iter().find(|el| el.id == id_limpio) {
        if super::cache::leer_catalogo(data).is_some_and(|c| super::seguridad_copias::instalada_bloqueada(elemento, &c.catalogo)) {
            return Err("BIBLIOTECA_BLOQUEADO: usa Desinstalar para mover esta copia a la Papelera.".into());
        }
    }
    let antes = manifiesto.elementos.len();
    manifiesto.elementos.retain(|e| e.id != id_limpio);
    if manifiesto.elementos.len() == antes {
        return Ok(false);
    }
    manifiesto.actualizado_en = ahora;
    let ruta_manifiesto = ruta_manifiesto_proyecto(data, &proyecto_id);
    escribir_json_atomico(&ruta_manifiesto, &manifiesto)?;
    let carpeta_contenido = ruta_carpeta_proyecto(data, &proyecto_id).join("contenido");
    validar_no_enlace(&carpeta_contenido)?;
    let carpeta_el = ruta_contenido_elemento(data, &proyecto_id, id_limpio);
    eliminar_arbol_seguro(&carpeta_el)?;
    Ok(true)
}

pub fn comando_instalacion(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let ahora = ahora_unix();
    match accion {
        "listar_instalados" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let tipo = datos.get("tipo").and_then(Value::as_str);
            let texto = datos.get("texto").and_then(Value::as_str);
            let resp = listar_instalados(data, proyecto_id, tipo, texto)?;
            let revisiones = super::seguridad_copias::revisiones_instaladas(data, proyecto_id, &resp.elementos);
            let mut salida = serde_json::to_value(resp)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar los instalados.")?;
            salida["revisiones"] = revisiones;
            Ok(salida)
        }
        "detalle_instalado" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento.")?;
            let det = leer_instalado(data, proyecto_id, id)?;
            serde_json::to_value(det)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el detalle instalado.".into())
        }
        "aprobar_instalacion" => {
            let solicitud: SolicitudAprobacion = serde_json::from_value(datos)
                .map_err(|_| "BIBLIOTECA_APROBACION: datos de aprobación inválidos.".to_string())?;
            let instalado = aprobar_propuesta(data, &solicitud, ahora)?;
            serde_json::to_value(instalado)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el elemento instalado.".into())
        }
        "descartar_propuesta" => {
            let propuesta_id = datos
                .get("propuestaId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROPUESTA: falta el identificador de propuesta.")?;
            let descartada = descartar_propuesta(data, propuesta_id)?;
            Ok(serde_json::json!({ "version": VERSION_INSTALADOS, "descartada": descartada }))
        }
        "quitar_instalado" => {
            let proyecto_id = datos
                .get("proyectoId")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
            let id = datos
                .get("id")
                .and_then(Value::as_str)
                .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento.")?;
            let quitado = quitar_instalado(data, proyecto_id, id, ahora)?;
            Ok(serde_json::json!({ "version": VERSION_INSTALADOS, "quitado": quitado, "id": id }))
        }
        _ => Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into()),
    }
}
