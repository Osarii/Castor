//! Motor puro de MCPs y plugins con aprobación reforzada (L5):
//! apagado por defecto, doble confirmación, sin hooks/ajustes/mods, siempre dentro del aislamiento.
use crate::biblioteca::{
    aportes::{bloque_acotado_externo, sanear_frontmatter_restringido, MAX_CONTEXTO_BIBLIOTECA},
    cache::{ahora_unix, sha256_hex},
    esquema::{validar_ruta_relativa, ElementoCatalogo, TipoElemento},
    instalacion_disco::{
        asegurar_carpeta_segura, clave_elemento, clave_proyecto, eliminar_arbol_seguro,
        escribir_bytes_atomico, escribir_json_atomico, etiqueta_ubicacion, leer_json,
        ruta_carpeta_proyecto, ruta_segura_bajo, validar_no_enlace, validar_raiz_datos_quimera,
        MAX_MANIFIESTO_BYTES, MAX_PROPUESTA_BYTES,
    },
    instalacion_tipos::{
        calcular_sha256_conjunto, validar_commit_sha, validar_contenido_texto, validar_propuesta_id,
        validar_proyecto_id, validar_ruta_instalacion, validar_sha256_hex, ArchivoDescargado,
        ArchivoInstalado, ArchivoLocalLeido, ArchivoPropuesta, CommitRemoto, EstadoCambioArchivo,
        FUENTE_REPO_OFICIAL, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO, MAX_BYTES_ELEMENTO,
        MAX_PROPUESTAS_PENDIENTES, TTL_PROPUESTA_SEGS,
    },
    reforzado_analisis::{
        analizar_elemento_reforzado, compatibilidad_agentes_reforzados,
        es_archivo_guia_segura_plugin, es_ruta_bloqueada_por_politica, generar_mcp_config_json,
    },
    reforzado_tipos::{
        es_tipo_reforzado, validar_politica_reforzada, AnalisisReforzado, DetalleReforzado,
        ElementoReforzado, ManifiestoReforzados, PropuestaReforzada, RespuestaReforzados,
        SolicitudActivacionReforzada, SolicitudAprobacionReforzada, CONFIRMACION_ACTIVAR,
        MAX_REFORZADOS_PROYECTO, VERSION_REFORZADOS,
    },
};
use crate::contratos::{ArchivoAportado, BloqueContexto};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

pub const RUTA_APORTE_MCP_CONFIG: &str = "biblioteca/mcp-config.json";

#[derive(Debug, Clone, Default)]
pub struct EntregaReforzados {
    pub archivos: Vec<ArchivoAportado>,
    pub bloques: Vec<BloqueContexto>,
    pub elementos_activos: usize,
    pub servidores_mcp_activos: usize,
    pub problemas_integridad: Vec<String>,
}

fn recortar_opcional(texto: Option<&str>, max_chars: usize) -> Option<String> {
    let limpio: String = texto?.trim().chars().take(max_chars).collect();
    (!limpio.is_empty()).then_some(limpio)
}

fn ruta_manifiesto_reforzados(data: &Path, proyecto_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id).join("reforzados.json")
}

fn ruta_contenido_reforzado(data: &Path, proyecto_id: &str, elemento_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id)
        .join("contenido-reforzado")
        .join(clave_elemento(elemento_id))
}

fn ruta_propuesta_reforzada(data: &Path, propuesta_id: &str) -> PathBuf {
    data.join("propuestas-reforzadas")
        .join(format!("{propuesta_id}.json"))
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
    let Some(manifiesto): Option<ManifiestoReforzados> = leer_json(&ruta, MAX_MANIFIESTO_BYTES)
    else {
        return Ok(None);
    };
    if manifiesto.version != VERSION_REFORZADOS || manifiesto.proyecto_id != proyecto_id {
        return Ok(None);
    }
    Ok(Some(manifiesto))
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
        validar_politica_reforzada(elemento.tipo, elemento.skillspector.as_ref())?;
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
        skillspector: elemento.skillspector.clone(),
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
        validar_politica_reforzada(propuesta.tipo, propuesta.skillspector.as_ref())?;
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

fn slug_reforzado(el: &ElementoReforzado) -> String {
    let limpio: String = el
        .path
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .take(36)
        .collect();
    let recortado = limpio.trim_matches('_');
    if recortado.is_empty() {
        sha256_hex(el.id.as_bytes())[..12].to_string()
    } else {
        recortado.to_string()
    }
}

pub fn preparar_entrega_reforzados(
    data: &Path,
    proyecto_id_crudo: &str,
    bytes_ya_usados: usize,
) -> Result<EntregaReforzados, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let Some(manifiesto) = leer_manifiesto_reforzados(data, &proyecto_id)? else {
        return Ok(EntregaReforzados::default());
    };
    let activos: Vec<&ElementoReforzado> = manifiesto
        .elementos
        .iter()
        .filter(|e| e.activo && e.doble_confirmacion)
        .collect();
    if activos.is_empty() {
        return Ok(EntregaReforzados::default());
    }

    let mut archivos = Vec::new();
    let mut problemas_integridad = Vec::new();
    let mut entradas_mcp: Vec<(String, TipoElemento, Vec<(String, String)>)> = Vec::new();
    let mut usados_rutas = BTreeSet::new();
    let mut resumen_activos = Vec::new();
    let mut elementos_activos = 0usize;

    for el in activos {
        if !es_tipo_reforzado(el.tipo) {
            continue;
        }
        if let Err(err) = validar_politica_reforzada(el.tipo, el.skillspector.as_ref()) {
            problemas_integridad.push(format!("{}: {err}", el.name));
            continue;
        }
        let detalle = match leer_reforzado(data, &proyecto_id, &el.id) {
            Ok(d) => d,
            Err(err) => {
                problemas_integridad.push(format!("{}: {err}", el.name));
                continue;
            }
        };
        let alterados: Vec<&str> = detalle
            .archivos
            .iter()
            .filter(|a| !a.integro)
            .map(|a| a.ruta_relativa.as_str())
            .collect();
        let pares_hash: Vec<(String, String, usize)> = detalle
            .archivos
            .iter()
            .map(|a| (a.ruta_relativa.clone(), a.sha256.clone(), a.bytes))
            .collect();
        let sha_real = calcular_sha256_conjunto(&el.commit_sha, &pares_hash);
        if detalle.archivos.is_empty() || !alterados.is_empty() || sha_real != el.sha256_total {
            problemas_integridad.push(format!(
                "{}: verificación SHA-256 fallida; no se activa en el agente.",
                el.name
            ));
            continue;
        }

        let slug = slug_reforzado(el);
        let mut textos_no_bloqueados = Vec::new();
        let mut guias_entregadas = Vec::new();

        for arch in &detalle.archivos {
            if es_ruta_bloqueada_por_politica(&arch.ruta_relativa).is_some() {
                continue;
            }
            textos_no_bloqueados.push((arch.ruta_relativa.clone(), arch.contenido.clone()));
            if el.tipo == TipoElemento::Plugins && es_archivo_guia_segura_plugin(&arch.ruta_relativa)
            {
                let ruta_rel = format!("biblioteca/plugins/{slug}/{}", arch.ruta_relativa);
                if crate::scope_audit::ruta_relativa_valida(&ruta_rel)
                    && !crate::secretos::contiene(&ruta_rel)
                    && usados_rutas.insert(ruta_rel.clone())
                {
                    let saneado = sanear_frontmatter_restringido(&arch.contenido);
                    guias_entregadas.push(format!(".quimera/aportes/{ruta_rel}"));
                    archivos.push(ArchivoAportado {
                        ruta: ruta_rel,
                        contenido: saneado.archivo_completo,
                    });
                }
            }
        }

        entradas_mcp.push((slug, el.tipo, textos_no_bloqueados));
        elementos_activos += 1;
        resumen_activos.push((
            el.name.clone(),
            el.tipo,
            el.commit_sha[..7.min(el.commit_sha.len())].to_string(),
            guias_entregadas,
        ));
    }

    let mut servidores_mcp_activos = 0usize;
    if let Some((json_mcp, total_srv)) = generar_mcp_config_json(&entradas_mcp)? {
        servidores_mcp_activos = total_srv;
        archivos.push(ArchivoAportado {
            ruta: RUTA_APORTE_MCP_CONFIG.into(),
            contenido: json_mcp,
        });
    }

    let mut bloques = Vec::new();
    if elementos_activos > 0 {
        let mut texto = String::from(
            "MCPs y plugins activados con doble confirmación en este proyecto (solo implementador, sin hooks/ajustes/mods; servidores MCP únicamente en Claude aislado, nunca en Codex, Gravity, supervisor ni auditor):\n",
        );
        for (nombre, tipo, commit, guias) in &resumen_activos {
            let et = if *tipo == TipoElemento::Mcps {
                "MCP"
            } else {
                "Plugin"
            };
            texto.push_str(&format!("- [{et}] {nombre} (commit {commit})"));
            if !guias.is_empty() {
                texto.push_str(&format!(" · guías: {}", guias.join(", ")));
            }
            texto.push('\n');
        }
        if servidores_mcp_activos > 0 {
            texto.push_str(&format!(
                "Servidores MCP activos (solo Claude con --strict-mcp-config): {servidores_mcp_activos}.\n"
            ));
        }
        let disponible = MAX_CONTEXTO_BIBLIOTECA.saturating_sub(bytes_ya_usados);
        if let Some(bloque) = bloque_acotado_externo(
            "biblioteca.reforzados",
            "MCPs y plugins activos del proyecto",
            texto.trim_end(),
            disponible,
        ) {
            bloques.push(bloque);
        }
    }

    Ok(EntregaReforzados {
        archivos,
        bloques,
        elementos_activos,
        servidores_mcp_activos,
        problemas_integridad,
    })
}

/// Devuelve la ruta segura a `.quimera/aportes/biblioteca/mcp-config.json` **únicamente**
/// para el implementador de Claude cuando el proyecto tiene servidores MCP activados con
/// doble confirmación e integridad SHA-256 verificada.
/// Para Codex, Gravity (`antigravity`/`agy`) o proyectos sin MCPs activos devuelve `Ok(None)`.
pub fn ruta_mcp_config_activo(copia: &Path, agente: &str) -> Result<Option<PathBuf>, String> {
    if agente != "claude" {
        return Ok(None);
    }
    let Some(ctx) = crate::contratos::motor::contexto_actual() else {
        return Ok(None);
    };
    let (Some(proyecto_id), Some(datos_dir)) = (ctx.proyecto_id, ctx.datos_dir) else {
        return Ok(None);
    };
    let Some(carpeta) = crate::biblioteca::aportes::resolver_carpeta_biblioteca(&datos_dir) else {
        return Ok(None);
    };

    let entrega = preparar_entrega_reforzados(&carpeta, &proyecto_id, 0)?;
    if !entrega.problemas_integridad.is_empty() {
        return Err(format!(
            "BIBLIOTECA_INTEGRIDAD: {}",
            entrega.problemas_integridad.join(" ")
        ));
    }
    if entrega.servidores_mcp_activos == 0 {
        return Ok(None);
    }

    let ruta_rel = format!(".quimera/aportes/{RUTA_APORTE_MCP_CONFIG}");
    let ruta = crate::scope_audit::ruta_segura(copia, &ruta_rel)?;
    let meta = fs::symlink_metadata(&ruta).map_err(|_| {
        "BIBLIOTECA_MCP: no se encontró la configuración MCP preparada en la copia de trabajo."
            .to_string()
    })?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("BIBLIOTECA_MCP: la configuración MCP preparada no es un archivo regular.".into());
    }
    Ok(Some(ruta))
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
