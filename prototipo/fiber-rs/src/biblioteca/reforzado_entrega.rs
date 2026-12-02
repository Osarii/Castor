//! Entrega aislada de MCPs y guías seguras de plugins activos al implementador (L5).
use crate::biblioteca::{
    aportes::{bloque_acotado_externo, sanear_frontmatter_restringido, MAX_CONTEXTO_BIBLIOTECA},
    cache::sha256_hex,
    esquema::TipoElemento,
    instalacion_disco::validar_raiz_datos_quimera,
    instalacion_tipos::{calcular_sha256_conjunto, validar_proyecto_id},
    reforzado::{leer_manifiesto_reforzados, leer_reforzado},
    reforzado_analisis::{
        es_archivo_guia_segura_plugin, es_ruta_bloqueada_por_politica, generar_mcp_config_json,
    },
    reforzado_tipos::{es_tipo_reforzado, validar_politica_reforzada, ElementoReforzado},
};
use crate::contratos::{ArchivoAportado, BloqueContexto};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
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
    Ok(config_mcp_activa(copia, agente)?.map(|(ruta, _)| ruta))
}

pub(crate) fn config_mcp_activa(
    copia: &Path,
    agente: &str,
) -> Result<Option<(PathBuf, Vec<String>)>, String> {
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
    let esperado = entrega.archivos.iter().find(|a| a.ruta == RUTA_APORTE_MCP_CONFIG)
        .ok_or("BIBLIOTECA_INTEGRIDAD: falta la configuración MCP aprobada.")?;
    // Validar también la copia que leerá el CLI, no solo los originales instalados.
    let mut bytes = Vec::new();
    fs::File::open(&ruta).and_then(|f| f.take(esperado.contenido.len() as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "BIBLIOTECA_INTEGRIDAD: no se pudo verificar la configuración MCP preparada.")?;
    if bytes != esperado.contenido.as_bytes() {
        return Err("BIBLIOTECA_INTEGRIDAD: cambió la configuración MCP de la copia; vuelve a preparar los aportes antes de ejecutar.".into());
    }
    let config: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| "BIBLIOTECA_MCP: la configuración MCP aprobada no es JSON válido.")?;
    let servidores = config["mcpServers"].as_object().filter(|mapa| !mapa.is_empty())
        .ok_or("BIBLIOTECA_MCP: la configuración aprobada no contiene servidores.")?;
    Ok(Some((ruta, servidores.keys().cloned().collect())))
}

pub(crate) fn ajustar_args_mcp(
    args: &mut Vec<String>,
    config: Option<(&Path, &[String])>,
) -> Result<(), String> {
    let Some((ruta, servidores)) = config else { return Ok(()); };
    if servidores.is_empty() || servidores.iter().any(|nombre| {
        nombre.trim() != nombre || !super::reforzado_politica::nombre_servidor_valido(nombre)
    }) {
        return Err("BIBLIOTECA_MCP: nombre de servidor MCP inválido.".into());
    }
    let ruta = ruta.to_str().ok_or("BIBLIOTECA_MCP: ruta de configuración MCP inválida.")?;
    let pos = args.iter().position(|arg| arg == "-p")
        .ok_or("BIBLIOTECA_MCP: falta el argumento -p de Claude.")?;
    if !args[..pos].windows(2).any(|w| w == ["--permission-mode", "acceptEdits"]) {
        return Err("BIBLIOTECA_MCP: se requiere una solicitud de Claude implementador.".into());
    }
    let safe_mode = args[..pos].iter().position(|arg| arg == "--safe-mode")
        .ok_or("BIBLIOTECA_MCP: falta el argumento --safe-mode de Claude.")?;
    let flags = ["--mcp-config", ruta, "--setting-sources", "", "--allowedTools"];
    args.remove(safe_mode);
    args.splice(pos - 1..pos - 1, flags.map(String::from).into_iter()
        .chain(servidores.iter().map(|nombre| format!("mcp__{nombre}"))));
    Ok(())
}
