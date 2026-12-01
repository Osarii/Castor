//! Análisis estático puro de MCPs y plugins (L5): qué ejecuta, a qué se conecta,
//! bloqueo estricto de hooks/ajustes/mods y compatibilidad por agente.
use crate::biblioteca::{
    esquema::{validar_ruta_relativa, ContenidoPlugin, ElementoCatalogo, TipoElemento},
    instalacion_tipos::validar_ruta_instalacion,
    reforzado_mcp::extraer_servidores_de_json,
    reforzado_politica::{
        categoria_clave_bloqueada, limpiar_texto, motivo_bloqueo_categoria, nombre_binario_base,
        registro_implicito_comando, INTERPRETES_SHELL,
    },
    reforzado_tipos::{
        AnalisisReforzado, CompatibilidadAgenteReforzado, ComponenteBloqueado, ConexionDetectada,
        EjecucionDetectada, ServidorMcpAnalizado, MAX_CONEXIONES_ANALISIS,
    },
};
use serde_json::Value;
use std::collections::BTreeSet;

pub use crate::biblioteca::reforzado_mcp::generar_mcp_config_json;
pub use crate::biblioteca::reforzado_politica::{
    es_archivo_guia_segura_plugin, es_env_prohibida, es_ruta_bloqueada_por_politica,
};

/// Descubre rutas relativas adicionales declaradas dentro de `plugin.json` (como `.mcp.json`
/// o guías de texto seguras) para descargarlas fijadas al mismo commit. Nunca incluye hooks/ajustes/mods.
pub fn extraer_rutas_adicionales_plugin(
    elemento: &ElementoCatalogo,
    ruta_repo_principal: &str,
    bytes: &[u8],
) -> Vec<(String, String)> {
    if elemento.tipo != TipoElemento::Plugins {
        return Vec::new();
    }
    let Ok(valor) = serde_json::from_slice::<Value>(bytes) else {
        return Vec::new();
    };
    let Some(obj) = valor.as_object() else {
        return Vec::new();
    };

    let base_dir = if let Some(carpeta) = ruta_repo_principal.strip_suffix("/.claude-plugin/plugin.json")
    {
        carpeta.to_string()
    } else if let Some((carpeta, _)) = ruta_repo_principal.rsplit_once('/') {
        carpeta.to_string()
    } else {
        return Vec::new();
    };
    if !base_dir.starts_with("cli-tool/components/plugins/") {
        return Vec::new();
    }

    let mut candidatos_rel: Vec<String> = Vec::new();
    match obj.get("mcpServers") {
        Some(Value::String(ruta_mcp)) => candidatos_rel.push(ruta_mcp.clone()),
        Some(Value::Array(arr)) => {
            for item in arr.iter().take(8) {
                if let Some(s) = item.as_str() {
                    candidatos_rel.push(s.to_string());
                }
            }
        }
        _ => {}
    }
    for clave in ["skills", "agents", "commands"] {
        match obj.get(clave) {
            Some(Value::String(s)) => candidatos_rel.push(s.clone()),
            Some(Value::Array(arr)) => {
                for item in arr.iter().take(16) {
                    if let Some(s) = item.as_str() {
                        candidatos_rel.push(s.to_string());
                    }
                }
            }
            _ => {}
        }
    }

    let mut vistos = BTreeSet::new();
    let mut resultado = Vec::new();
    for cruda in candidatos_rel {
        let sin_prefijo = cruda.trim().trim_start_matches("./");
        if sin_prefijo.is_empty() || sin_prefijo.ends_with('/') {
            continue;
        }
        // Solo archivos con extensión conocida de texto o JSON; nunca hooks/settings/mods.
        let min = sin_prefijo.to_ascii_lowercase();
        let es_mcp_json = min.ends_with(".json") && (min == ".mcp.json" || min.ends_with("mcp.json"));
        let es_guia = min.ends_with(".md") || min.ends_with(".txt");
        if !es_mcp_json && !es_guia {
            continue;
        }
        if es_ruta_bloqueada_por_politica(sin_prefijo).is_some() {
            continue;
        }
        let Ok(rel_repo) = validar_ruta_relativa(sin_prefijo) else {
            continue;
        };
        let ruta_repo = format!("{base_dir}/{rel_repo}");
        if validar_ruta_relativa(&ruta_repo).is_err() {
            continue;
        }
        // Para `.mcp.json` o `.claude-plugin/.mcp.json`, el nombre relativo instalado omite puntos
        // iniciales en segmentos para respetar `validar_ruta_instalacion`.
        let ruta_local = if rel_repo == ".mcp.json" {
            "mcp.json".to_string()
        } else if rel_repo == ".claude-plugin/.mcp.json" {
            "claude-plugin/mcp.json".to_string()
        } else {
            rel_repo.clone()
        };
        if validar_ruta_instalacion(&ruta_local).is_err() {
            continue;
        }
        if vistos.insert(ruta_repo.clone()) {
            resultado.push((ruta_local, ruta_repo));
        }
    }
    resultado
}

pub fn compatibilidad_agentes_reforzados(
    tiene_mcp_valido: bool,
    tiene_guias_texto: bool,
) -> Vec<CompatibilidadAgenteReforzado> {
    let claude = CompatibilidadAgenteReforzado {
        id: "claude".into(),
        nombre: "Claude".into(),
        estado: if tiene_mcp_valido || tiene_guias_texto {
            "compatible_aislado".into()
        } else {
            "sin_contenido".into()
        },
        aplica_mcp: tiene_mcp_valido,
        aplica_guias_texto: tiene_guias_texto,
        motivo: if tiene_mcp_valido {
            "Solo implementador dentro del aislamiento (sandbox-exec en macOS / AppContainer en Windows) usando --strict-mcp-config con archivo exclusivo del proyecto. Nunca en supervisor ni auditor; nunca hooks, ajustes ni mods; nunca escribe en ~/.claude. Pendiente prueba con CLI real."
                .into()
        } else {
            "Solo aporta guías de texto saneadas al implementador en .quimera/aportes/biblioteca/ (sin MCPs ni hooks/ajustes/mods)."
                .into()
        },
    };

    let codex = CompatibilidadAgenteReforzado {
        id: "codex".into(),
        nombre: "Codex".into(),
        estado: if tiene_mcp_valido {
            "no_seguro_mcp".into()
        } else if tiene_guias_texto {
            "solo_texto_plugin".into()
        } else {
            "sin_contenido".into()
        },
        aplica_mcp: false,
        aplica_guias_texto: tiene_guias_texto,
        motivo: if tiene_mcp_valido {
            "No se activan servidores MCP en Codex por seguridad: en macOS corre con aislamiento nativo del agente (sin sandbox-exec envolvente) y no garantiza aislar subprocesos MCP ni ofrece --strict-mcp-config por archivo sin tocar ~/.codex."
                .into()
        } else {
            "No hay servidores MCP; las guías de texto seguras del plugin se entregan en .quimera/aportes/biblioteca/ (sin hooks/ajustes/mods)."
                .into()
        },
    };

    let gravity = CompatibilidadAgenteReforzado {
        id: "antigravity".into(),
        nombre: "Gravity".into(),
        estado: if tiene_mcp_valido {
            "no_seguro_mcp".into()
        } else if tiene_guias_texto {
            "solo_texto_plugin".into()
        } else {
            "sin_contenido".into()
        },
        aplica_mcp: false,
        aplica_guias_texto: tiene_guias_texto,
        motivo: if tiene_mcp_valido {
            "No se activan servidores MCP en Gravity por seguridad: no dispone de un flag estricto por archivo de configuración MCP por invocación (lee ~/.gemini) y en Windows usa token restringido sin contenedor AppContainer."
                .into()
        } else {
            "No hay servidores MCP; las guías de texto seguras del plugin se entregan en .quimera/aportes/biblioteca/ (sin hooks/ajustes/mods)."
                .into()
        },
    };

    vec![claude, codex, gravity]
}

pub fn analizar_elemento_reforzado(
    tipo: TipoElemento,
    contains: Option<&ContenidoPlugin>,
    install_command: Option<&str>,
    archivos: &[(String, String)],
) -> AnalisisReforzado {
    let mut servidores_extraidos = Vec::new();
    let mut componentes_bloqueados = Vec::new();
    let mut archivos_bloqueados = Vec::new();
    let mut archivos_guias_seguras = Vec::new();
    let mut conexiones = Vec::new();
    let mut conexiones_vistas = BTreeSet::new();
    let mut ejecuciones = Vec::new();
    let mut variables_entorno = BTreeSet::new();
    let mut avisos = Vec::new();

    if let Some(cmd_inst) = install_command.map(str::trim).filter(|s| !s.is_empty()) {
        componentes_bloqueados.push(ComponenteBloqueado {
            categoria: "instalador".into(),
            detalle: format!("installCommand del catálogo: {}", limpiar_texto(cmd_inst, 140)),
            motivo: motivo_bloqueo_categoria("instalador"),
        });
    }

    if let Some(cont) = contains {
        for (clave, cantidad) in &cont.resumen {
            if *cantidad > 0 {
                if let Some(cat) = categoria_clave_bloqueada(clave) {
                    componentes_bloqueados.push(ComponenteBloqueado {
                        categoria: cat.into(),
                        detalle: format!("Declarado en catálogo: {clave} ({cantidad})"),
                        motivo: motivo_bloqueo_categoria(cat),
                    });
                }
            }
        }
        for item in &cont.elementos {
            let min = item.to_ascii_lowercase();
            let prefijo = min.split(':').next().unwrap_or("");
            if let Some(cat) = categoria_clave_bloqueada(prefijo)
                .or_else(|| es_ruta_bloqueada_por_politica(&min))
            {
                componentes_bloqueados.push(ComponenteBloqueado {
                    categoria: cat.into(),
                    detalle: format!("Elemento del plugin: {}", limpiar_texto(item, 140)),
                    motivo: motivo_bloqueo_categoria(cat),
                });
            }
        }
    }

    for (ruta, contenido) in archivos {
        if let Some(cat) = es_ruta_bloqueada_por_politica(ruta) {
            archivos_bloqueados.push(ruta.clone());
            componentes_bloqueados.push(ComponenteBloqueado {
                categoria: cat.into(),
                detalle: format!("Archivo omitido: {ruta}"),
                motivo: motivo_bloqueo_categoria(cat),
            });
            continue;
        }

        let es_json = ruta.to_ascii_lowercase().ends_with(".json");
        if es_json {
            match serde_json::from_str::<Value>(contenido) {
                Ok(val) => {
                    let encontrados =
                        extraer_servidores_de_json(tipo, ruta, &val, &mut componentes_bloqueados);
                    servidores_extraidos.extend(encontrados);
                }
                Err(_) => {
                    avisos.push(format!(
                        "El archivo '{ruta}' no es JSON válido y no se puede activar como configuración MCP."
                    ));
                }
            }
        } else if tipo == TipoElemento::Plugins && es_archivo_guia_segura_plugin(ruta) {
            archivos_guias_seguras.push(ruta.clone());
        }
    }

    for def in &servidores_extraidos {
        let srv = &def.analizado;
        for v in &srv.variables_entorno {
            variables_entorno.insert(v.clone());
        }
        if let Some(cmd) = &srv.comando {
            let aviso = registro_implicito_comando(cmd)
                .map(|(_, a)| a.to_string())
                .or_else(|| {
                    let base = nombre_binario_base(cmd);
                    INTERPRETES_SHELL
                        .contains(&base.as_str())
                        .then(|| format!("Invoca intérprete '{base}'."))
                });
            ejecuciones.push(EjecucionDetectada {
                servidor: srv.nombre.clone(),
                comando: cmd.clone(),
                args: srv.args.clone(),
                archivo_origen: srv.archivo_origen.clone(),
                aviso,
            });
        }
        for host in &srv.hosts_conectados {
            if conexiones.len() >= MAX_CONEXIONES_ANALISIS {
                break;
            }
            let protocolo = if let Some(u) = &srv.url {
                if u.starts_with("http://") {
                    "http-local".to_string()
                } else {
                    "https".to_string()
                }
            } else if host.contains("vía lanzador") || host.contains("contenedores") {
                "registro-paquetes".to_string()
            } else {
                "red-declarada".to_string()
            };
            let clave_dedup = format!("{host}|{protocolo}|{}", srv.nombre);
            if conexiones_vistas.insert(clave_dedup) {
                conexiones.push(ConexionDetectada {
                    destino: host.clone(),
                    protocolo,
                    motivo: format!("Servidor MCP '{}' ({})", srv.nombre, srv.archivo_origen),
                });
            }
        }
    }

    // Deduplicar componentes bloqueados manteniendo orden determinista.
    let mut bloqueados_unicos = Vec::new();
    let mut vistos_bloq = BTreeSet::new();
    for b in componentes_bloqueados {
        let clave = format!("{}|{}", b.categoria, b.detalle);
        if vistos_bloq.insert(clave) {
            bloqueados_unicos.push(b);
        }
    }

    let servidores_mcp: Vec<ServidorMcpAnalizado> = servidores_extraidos
        .into_iter()
        .map(|d| d.analizado)
        .collect();
    let tiene_mcp_valido = servidores_mcp.iter().any(|s| s.permitido_activar);
    let tiene_guias = tipo == TipoElemento::Plugins && !archivos_guias_seguras.is_empty();
    let tiene_contenido_activable = tiene_mcp_valido || tiene_guias;

    let motivo_no_activable = if tiene_contenido_activable {
        None
    } else if !bloqueados_unicos.is_empty() {
        Some(
            "Solo contiene hooks, ajustes, mods o instaladores externos que Quimera nunca activa."
                .into(),
        )
    } else if !servidores_mcp.is_empty() {
        Some(
            "Ningún servidor MCP superó las validaciones de seguridad para activarse.".into(),
        )
    } else {
        Some(
            "No se encontraron definiciones de servidores MCP ni guías activables en los archivos."
                .into(),
        )
    };

    if !bloqueados_unicos.is_empty() {
        avisos.push(
            "Los hooks, ajustes, mods, permisos e instaladores externos detectados quedan bloqueados permanentemente y nunca se activan."
                .into(),
        );
    }
    if tiene_mcp_valido {
        avisos.push(
            "Por seguridad, los servidores MCP solo se entregan al implementador de Claude dentro del aislamiento; nunca a Codex, Gravity, supervisor ni auditor."
                .into(),
        );
    }

    let compatibilidad_agentes =
        compatibilidad_agentes_reforzados(tiene_mcp_valido, tiene_guias);

    AnalisisReforzado {
        servidores_mcp,
        ejecuciones,
        conexiones,
        variables_entorno: variables_entorno.into_iter().collect(),
        componentes_bloqueados: bloqueados_unicos,
        archivos_bloqueados,
        archivos_guias_seguras,
        tiene_contenido_activable,
        motivo_no_activable,
        compatibilidad_agentes,
        avisos,
    }
}
