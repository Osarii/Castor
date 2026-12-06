//! Preparación, aprobación atómica y descarte de propuestas reforzadas (L5).
use crate::biblioteca::{
    cache::sha256_hex,
    esquema::{validar_ruta_relativa, ElementoCatalogo},
    instalacion_disco::{
        asegurar_carpeta_segura, clave_elemento, clave_proyecto, eliminar_arbol_seguro,
        escribir_bytes_atomico, escribir_json_atomico, leer_json, ruta_segura_bajo,
        validar_no_enlace, validar_raiz_datos_quimera, MAX_PROPUESTA_BYTES,
    },
    instalacion_tipos::{
        calcular_sha256_conjunto, validar_commit_sha, validar_contenido_texto, validar_propuesta_id,
        validar_proyecto_id, validar_ruta_instalacion, validar_sha256_hex, ArchivoDescargado,
        ArchivoInstalado, ArchivoPropuesta, CommitRemoto, EstadoCambioArchivo, FUENTE_REPO_OFICIAL,
        MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ELEMENTO, MAX_PROPUESTAS_PENDIENTES, TTL_PROPUESTA_SEGS,
    },
    reforzado::{leer_manifiesto_reforzados, ruta_manifiesto_reforzados},
    reforzado_analisis::analizar_elemento_reforzado,
    reforzado_tipos::{
        validar_politica_reforzada, ElementoReforzado, ManifiestoReforzados, PropuestaReforzada,
        SolicitudAprobacionReforzada, MAX_REFORZADOS_PROYECTO, VERSION_REFORZADOS,
    },
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

fn recortar_opcional(texto: Option<&str>, max_chars: usize) -> Option<String> {
    let limpio: String = texto?.trim().chars().take(max_chars).collect();
    (!limpio.is_empty()).then_some(limpio)
}

fn ruta_propuesta_reforzada(data: &Path, propuesta_id: &str) -> PathBuf {
    data.join("propuestas-reforzadas")
        .join(format!("{propuesta_id}.json"))
}

fn podar_propuestas_reforzadas(carpeta: &Path, ahora: u64) {
    let Ok(entradas) = fs::read_dir(carpeta) else {
        return;
    };
    let mut archivos: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entrada in entradas.filter_map(Result::ok) {
        let ruta = entrada.path();
        let Ok(meta) = fs::symlink_metadata(&ruta) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.is_file() {
            continue;
        }
        if ruta.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(prop) = leer_json::<PropuestaReforzada>(&ruta, MAX_PROPUESTA_BYTES) {
            if ahora.saturating_sub(prop.creada_en) >= TTL_PROPUESTA_SEGS {
                let _ = fs::remove_file(&ruta);
                continue;
            }
        }
        archivos.push((meta.modified().unwrap_or(UNIX_EPOCH), ruta));
    }
    if archivos.len() <= MAX_PROPUESTAS_PENDIENTES {
        return;
    }
    archivos.sort_by_key(|(f, _)| *f);
    let sobrantes = archivos.len() - MAX_PROPUESTAS_PENDIENTES;
    for (_, ruta) in archivos.into_iter().take(sobrantes) {
        let _ = fs::remove_file(ruta);
    }
}

pub fn preparar_propuesta_reforzada(
    data: &Path,
    proyecto_id_crudo: &str,
    proyecto_nombre: Option<&str>,
    elemento: &ElementoCatalogo,
    commit: &CommitRemoto,
    archivos_descargados: &[ArchivoDescargado],
    ahora: u64,
) -> Result<PropuestaReforzada, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let requiere_precaucion =
        validar_politica_reforzada(elemento.tipo, super::seguridad::revision(elemento).as_ref())?;
    let commit_sha = validar_commit_sha(&commit.sha)?;

    if archivos_descargados.is_empty() {
        return Err(
            "BIBLIOTECA_ARCHIVO: el MCP o plugin no contiene archivos descargables para revisar."
                .into(),
        );
    }
    if archivos_descargados.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: el elemento supera el máximo permitido de {MAX_ARCHIVOS_ELEMENTO} archivos."
        ));
    }

    let existente = leer_manifiesto_reforzados(data, &proyecto_id)?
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
    let mut pares_analisis = Vec::with_capacity(archivos_descargados.len());
    let mut bytes_totales = 0usize;

    for descargado in archivos_descargados {
        let ruta_relativa = validar_ruta_instalacion(&descargado.ruta_relativa)?;
        let ruta_repo = validar_ruta_relativa(&descargado.ruta_repo)?;
        if !vistas.insert(ruta_relativa.clone()) {
            return Err(format!(
                "BIBLIOTECA_RUTA: archivo duplicado en la propuesta reforzada ('{ruta_relativa}')."
            ));
        }
        let contenido = validar_contenido_texto(&ruta_relativa, &descargado.bytes)?;
        let bytes = contenido.len();
        bytes_totales = bytes_totales.saturating_add(bytes);
        if bytes_totales > MAX_BYTES_ELEMENTO {
            return Err(format!(
                "BIBLIOTECA_LIMITE: el elemento supera el máximo permitido de {} KiB en total.",
                MAX_BYTES_ELEMENTO / 1024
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
        pares_analisis.push((ruta_relativa.clone(), contenido.clone()));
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
    pares_analisis.sort_by(|a, b| a.0.cmp(&b.0));

    let analisis = analizar_elemento_reforzado(
        elemento.tipo,
        elemento.contains.as_ref(),
        elemento.install_command.as_deref(),
        &pares_analisis,
    );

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

    let propuesta_id = format!("prop-ref-{}", uuid::Uuid::new_v4().simple());
    let propuesta = PropuestaReforzada {
        version: VERSION_REFORZADOS,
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
        analisis,
    };

    let carpeta = asegurar_carpeta_segura(data, &["propuestas-reforzadas"])?;
    escribir_json_atomico(&ruta_propuesta_reforzada(data, &propuesta_id), &propuesta)?;
    podar_propuestas_reforzadas(&carpeta, ahora);
    Ok(propuesta)
}

pub fn aprobar_propuesta_reforzada(
    data: &Path,
    solicitud: &SolicitudAprobacionReforzada,
    ahora: u64,
) -> Result<ElementoReforzado, String> {
    validar_raiz_datos_quimera(data)?;
    if !solicitud.aprobado {
        return Err(
            "BIBLIOTECA_APROBACION: se requiere aprobación explícita antes de instalar el MCP o plugin."
                .into(),
        );
    }
    if !solicitud.acepto_riesgos_ejecucion_red {
        return Err(
            "BIBLIOTECA_APROBACION: debes confirmar que revisaste qué ejecuta y a qué se conecta."
                .into(),
        );
    }

    let proyecto_id = validar_proyecto_id(&solicitud.proyecto_id)?;
    let propuesta_id = validar_propuesta_id(&solicitud.propuesta_id)?;
    let commit_pedido = validar_commit_sha(&solicitud.commit_sha)?;
    let sha_pedido = validar_sha256_hex(&solicitud.sha256_total)?;
    let _escritura = super::instalacion_disco::bloquear_proyecto(data, &proyecto_id)?;

    let ruta_prop = ruta_propuesta_reforzada(data, &propuesta_id);
    validar_no_enlace(&data.join("propuestas-reforzadas"))?;
    validar_no_enlace(&ruta_prop)?;
    let propuesta: PropuestaReforzada = leer_json(&ruta_prop, MAX_PROPUESTA_BYTES).ok_or_else(
        || {
            "BIBLIOTECA_PROPUESTA: la propuesta reforzada no existe o expiró; vuelve a revisar los archivos."
                .to_string()
        },
    )?;

    if propuesta.version != VERSION_REFORZADOS
        || propuesta.propuesta_id != propuesta_id
        || propuesta.proyecto_id != proyecto_id
    {
        return Err(
            "BIBLIOTECA_PROPUESTA: la propuesta reforzada no corresponde a este proyecto.".into(),
        );
    }
    if ahora >= propuesta.creada_en
        && ahora.saturating_sub(propuesta.creada_en) >= TTL_PROPUESTA_SEGS
    {
        let _ = fs::remove_file(&ruta_prop);
        return Err(
            "BIBLIOTECA_PROPUESTA: la propuesta reforzada expiró; vuelve a revisar todos los archivos."
                .into(),
        );
    }

    let requiere_precaucion =
        validar_politica_reforzada(propuesta.tipo, propuesta.skillspector.as_ref())? |
        validar_politica_reforzada(propuesta.tipo, super::seguridad::revision_actual(data, &propuesta.elemento_id).as_ref())?;
    if requiere_precaucion && !solicitud.acepto_precaucion {
        return Err(
            "BIBLIOTECA_APROBACION: debes confirmar que revisaste el aviso de precaución (CAUTION)."
                .into(),
        );
    }

    let commit_prop = validar_commit_sha(&propuesta.commit_sha)?;
    if commit_prop != commit_pedido {
        return Err(
            "BIBLIOTECA_INTEGRIDAD: el commit fijado no coincide con la propuesta aprobada.".into(),
        );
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
            return Err(
                "BIBLIOTECA_INTEGRIDAD: el hash de un archivo no coincide con lo revisado.".into(),
            );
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
        return Err(
            "BIBLIOTECA_INTEGRIDAD: la huella SHA-256 no coincide con la propuesta revisada."
                .into(),
        );
    }

    let mut manifiesto = leer_manifiesto_reforzados(data, &proyecto_id)?.unwrap_or(
        ManifiestoReforzados {
            version: VERSION_REFORZADOS,
            proyecto_id: proyecto_id.clone(),
            proyecto_nombre: propuesta.proyecto_nombre.clone(),
            actualizado_en: ahora,
            elementos: Vec::new(),
        },
    );
    if propuesta.proyecto_nombre.is_some() {
        manifiesto.proyecto_nombre = propuesta.proyecto_nombre.clone();
    }

    let pos_existente = manifiesto
        .elementos
        .iter()
        .position(|e| e.id == propuesta.elemento_id);
    if pos_existente.is_none() && manifiesto.elementos.len() >= MAX_REFORZADOS_PROYECTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: este proyecto alcanzó el máximo de {MAX_REFORZADOS_PROYECTO} MCPs y plugins instalados."
        ));
    }

    let hash_proy = clave_proyecto(&proyecto_id);
    let hash_el = clave_elemento(&propuesta.elemento_id);
    let carpeta_contenido =
        asegurar_carpeta_segura(data, &["proyectos", &hash_proy, "contenido-reforzado"])?;
    let destino_elemento = carpeta_contenido.join(&hash_el);
    let temporal_dir = carpeta_contenido.join(format!(".tmp-ref-{}", uuid::Uuid::new_v4()));
    validar_no_enlace(&destino_elemento)?;
    fs::create_dir(&temporal_dir).map_err(|_| {
        "BIBLIOTECA_DATOS: no se pudo preparar el directorio temporal de instalación reforzada."
            .to_string()
    })?;

    let escritura = (|| -> Result<(), String> {
        for arch in &propuesta.archivos {
            let ruta_destino = ruta_segura_bajo(&temporal_dir, &arch.ruta_relativa)?;
            if let Some(padre) = ruta_destino.parent() {
                fs::create_dir_all(padre).map_err(|_| {
                    "BIBLIOTECA_DATOS: no se pudo crear subcarpeta de archivo.".to_string()
                })?;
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

    let respaldo_dir = carpeta_contenido.join(format!(".bak-ref-{}", uuid::Uuid::new_v4()));
    let habia_previo = fs::symlink_metadata(&destino_elemento).is_ok();
    if habia_previo && fs::rename(&destino_elemento, &respaldo_dir).is_err() {
        let _ = eliminar_arbol_seguro(&temporal_dir);
        return Err("BIBLIOTECA_DATOS: no se pudo preparar el reemplazo del elemento.".into());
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

    // Regla L5: siempre apagado por defecto (incluso después de actualizar).
    let registro = ElementoReforzado {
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
        activo: false,
        doble_confirmacion: false,
        activado_en: None,
        archivos: archivos_instalados,
        analisis: propuesta.analisis,
    };

    if let Some(idx) = pos_existente {
        manifiesto.elementos[idx] = registro.clone();
    } else {
        manifiesto.elementos.push(registro.clone());
    }
    manifiesto.elementos.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    manifiesto.actualizado_en = ahora;

    let ruta_manifiesto = ruta_manifiesto_reforzados(data, &proyecto_id);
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

pub fn descartar_propuesta_reforzada(
    data: &Path,
    propuesta_id_crudo: &str,
) -> Result<bool, String> {
    validar_raiz_datos_quimera(data)?;
    let propuesta_id = validar_propuesta_id(propuesta_id_crudo)?;
    let ruta = ruta_propuesta_reforzada(data, &propuesta_id);
    validar_no_enlace(&data.join("propuestas-reforzadas"))?;
    validar_no_enlace(&ruta)?;
    if ruta.exists() {
        fs::remove_file(&ruta)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo descartar la propuesta.".to_string())?;
        Ok(true)
    } else {
        Ok(false)
    }
}
