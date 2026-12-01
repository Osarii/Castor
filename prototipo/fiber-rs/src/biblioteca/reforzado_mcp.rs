//! Extracción, validación de servidores MCP y generación segura de `mcp-config.json` (L5).
use crate::biblioteca::{
    esquema::TipoElemento,
    reforzado_politica::{
        categoria_clave_bloqueada, contiene_control_peligroso, es_cabecera_mcp_prohibida,
        es_env_prohibida, es_ruta_bloqueada_por_politica, extraer_placeholders_env,
        extraer_urls_en_texto, limpiar_texto, motivo_bloqueo_categoria, nombre_binario_base,
        nombre_servidor_valido, registro_implicito_comando, validar_url_mcp_remota,
        INTERPRETES_SHELL,
    },
    reforzado_tipos::{
        ComponenteBloqueado, ServidorMcpAnalizado, TransporteMcp, MAX_ARGS_SERVIDOR_MCP,
        MAX_SERVIDORES_MCP_ELEMENTO,
    },
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
pub(super) struct DefinicionMcpExtraida {
    pub(super) analizado: ServidorMcpAnalizado,
    env_seguras: BTreeMap<String, String>,
    cabeceras_seguras: BTreeMap<String, String>,
}

fn analizar_objeto_servidor(
    nombre_crudo: &str,
    archivo_origen: &str,
    obj: &Map<String, Value>,
) -> DefinicionMcpExtraida {
    let nombre = limpiar_texto(nombre_crudo, 64);
    let mut hosts = BTreeSet::new();
    let mut vars_env = BTreeSet::new();
    let mut cabeceras = BTreeSet::new();
    let mut riesgos = Vec::new();
    let mut bloqueos = Vec::new();
    let mut env_seguras = BTreeMap::new();
    let mut cabeceras_seguras = BTreeMap::new();

    if !nombre_servidor_valido(&nombre) {
        bloqueos.push("El nombre del servidor MCP contiene caracteres no permitidos.".into());
    }

    let tipo_raw = obj
        .get("type")
        .or_else(|| obj.get("transport"))
        .and_then(Value::as_str)
        .map(|s| s.trim().to_ascii_lowercase());

    let comando_raw = obj
        .get("command")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let url_raw = obj
        .get("url")
        .or_else(|| obj.get("endpoint"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);

    let transporte = match (tipo_raw.as_deref(), comando_raw.is_some(), url_raw.is_some()) {
        (Some("sse"), _, true) => TransporteMcp::Sse,
        (Some("http" | "streamable-http" | "streamablehttp"), _, true) => TransporteMcp::Http,
        (_, false, true) => {
            if url_raw
                .as_deref()
                .is_some_and(|u| u.to_ascii_lowercase().contains("/sse"))
            {
                TransporteMcp::Sse
            } else {
                TransporteMcp::Http
            }
        }
        _ => TransporteMcp::Stdio,
    };

    let mut args_limpios = Vec::new();
    if let Some(args_val) = obj.get("args") {
        match args_val.as_array() {
            Some(arr) => {
                if arr.len() > MAX_ARGS_SERVIDOR_MCP {
                    bloqueos.push(format!(
                        "Demasiados argumentos (máximo {MAX_ARGS_SERVIDOR_MCP})."
                    ));
                }
                for item in arr.iter().take(MAX_ARGS_SERVIDOR_MCP) {
                    let Some(s) = item.as_str() else {
                        bloqueos.push("Los argumentos del servidor MCP deben ser texto.".into());
                        break;
                    };
                    if contiene_control_peligroso(s) || s.len() > 512 {
                        bloqueos.push(
                            "Un argumento del servidor MCP tiene caracteres de control o longitud excesiva."
                                .into(),
                        );
                        break;
                    }
                    extraer_placeholders_env(s, &mut vars_env);
                    for (host, _) in extraer_urls_en_texto(s) {
                        hosts.insert(host);
                    }
                    args_limpios.push(crate::secretos::redactar(s));
                }
            }
            None => bloqueos.push("El campo 'args' debe ser una lista de textos.".into()),
        }
    }

    if let Some(env_val) = obj.get("env") {
        match env_val.as_object() {
            Some(mapa) => {
                for (k, v) in mapa {
                    let clave = k.trim();
                    vars_env.insert(limpiar_texto(clave, 64));
                    if es_env_prohibida(clave) {
                        bloqueos.push(format!(
                            "Variable de entorno prohibida por seguridad: '{clave}'."
                        ));
                        continue;
                    }
                    if let Some(val_str) = v.as_str() {
                        if contiene_control_peligroso(val_str) || val_str.len() > 512 {
                            bloqueos.push(format!(
                                "Valor inválido en la variable de entorno '{clave}'."
                            ));
                            continue;
                        }
                        extraer_placeholders_env(val_str, &mut vars_env);
                        for (host, _) in extraer_urls_en_texto(val_str) {
                            hosts.insert(host);
                        }
                        env_seguras.insert(clave.to_string(), crate::secretos::redactar(val_str));
                    } else {
                        bloqueos.push(format!(
                            "El valor de la variable de entorno '{clave}' debe ser texto."
                        ));
                    }
                }
            }
            None => bloqueos.push("El campo 'env' debe ser un objeto clave/valor.".into()),
        }
    }

    if let Some(hdr_val) = obj.get("headers") {
        match hdr_val.as_object() {
            Some(mapa) => {
                for (k, v) in mapa {
                    let clave = k.trim();
                    if clave.is_empty() || contiene_control_peligroso(clave) {
                        bloqueos.push("Cabecera HTTP inválida en el servidor MCP.".into());
                        continue;
                    }
                    if es_cabecera_mcp_prohibida(clave) {
                        bloqueos.push(format!(
                            "Cabecera HTTP reservada no permitida: '{clave}'."
                        ));
                        continue;
                    }
                    cabeceras.insert(limpiar_texto(clave, 64));
                    if let Some(val_str) = v.as_str() {
                        if contiene_control_peligroso(val_str) || val_str.len() > 512 {
                            bloqueos.push(format!("Valor inválido en la cabecera '{clave}'."));
                            continue;
                        }
                        extraer_placeholders_env(val_str, &mut vars_env);
                        cabeceras_seguras
                            .insert(clave.to_string(), crate::secretos::redactar(val_str));
                    } else {
                        bloqueos.push(format!(
                            "El valor de la cabecera '{clave}' debe ser texto."
                        ));
                    }
                }
            }
            None => bloqueos.push("El campo 'headers' debe ser un objeto.".into()),
        }
    }

    let mut comando_final = None;
    let mut url_final = None;

    match transporte {
        TransporteMcp::Stdio => {
            if let Some(cmd) = comando_raw {
                if contiene_control_peligroso(&cmd) || cmd.len() > 240 {
                    bloqueos.push("El comando ejecutable del MCP no tiene un formato seguro.".into());
                } else {
                    let base = nombre_binario_base(&cmd);
                    if INTERPRETES_SHELL.contains(&base.as_str()) {
                        riesgos.push(format!(
                            "Invoca un intérprete de comandos ('{base}'). Revisa cuidadosamente todos los argumentos."
                        ));
                    }
                    if let Some((reg, aviso)) = registro_implicito_comando(&cmd) {
                        hosts.insert(reg.to_string());
                        riesgos.push(aviso.to_string());
                    }
                    riesgos.push(
                        "Ejecuta un proceso local como subproceso del agente dentro del aislamiento."
                            .into(),
                    );
                    comando_final = Some(crate::secretos::redactar(&cmd));
                }
            } else {
                bloqueos.push("El servidor MCP local no declara ningún comando ('command').".into());
            }
        }
        TransporteMcp::Http | TransporteMcp::Sse => {
            if let Some(u) = url_raw {
                extraer_placeholders_env(&u, &mut vars_env);
                match validar_url_mcp_remota(&u) {
                    Ok((url_ok, host, proto)) => {
                        hosts.insert(host.clone());
                        if proto == "http-local" {
                            riesgos.push(format!(
                                "Se conecta a un servicio HTTP local en {host}."
                            ));
                        } else {
                            riesgos.push(format!(
                                "Se conecta por red externa ({proto}) a {host}."
                            ));
                        }
                        url_final = Some(crate::secretos::redactar(&url_ok));
                    }
                    Err(e) => bloqueos.push(e),
                }
            } else {
                bloqueos.push("El servidor MCP remoto no declara una URL válida ('url').".into());
            }
        }
    }

    if !vars_env.is_empty() {
        riesgos.push(format!(
            "Declara variables de entorno ({}); Quimera no inyecta tus secretos automáticamente.",
            vars_env.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }

    let motivo_bloqueo = (!bloqueos.is_empty()).then(|| bloqueos.join(" "));
    let permitido_activar = motivo_bloqueo.is_none();

    DefinicionMcpExtraida {
        analizado: ServidorMcpAnalizado {
            nombre,
            archivo_origen: archivo_origen.to_string(),
            transporte,
            comando: comando_final,
            args: args_limpios,
            url: url_final,
            hosts_conectados: hosts.into_iter().collect(),
            variables_entorno: vars_env.into_iter().collect(),
            cabeceras: cabeceras.into_iter().collect(),
            riesgos,
            permitido_activar,
            motivo_bloqueo,
        },
        env_seguras,
        cabeceras_seguras,
    }
}

pub(super) fn extraer_servidores_de_json(
    tipo: TipoElemento,
    archivo_origen: &str,
    valor: &Value,
    bloqueados: &mut Vec<ComponenteBloqueado>,
) -> Vec<DefinicionMcpExtraida> {
    let Some(obj) = valor.as_object() else {
        return Vec::new();
    };

    for (clave, val) in obj {
        if let Some(cat) = categoria_clave_bloqueada(clave) {
            let vacio = match val {
                Value::Null => true,
                Value::Array(a) => a.is_empty(),
                Value::Object(m) => m.is_empty(),
                Value::String(s) => s.trim().is_empty(),
                _ => false,
            };
            if !vacio {
                bloqueados.push(ComponenteBloqueado {
                    categoria: cat.into(),
                    detalle: format!("Sección '{clave}' en {archivo_origen}"),
                    motivo: motivo_bloqueo_categoria(cat),
                });
            }
        }
    }

    let mut salida = Vec::new();
    for clave_mapa in ["mcpServers", "servers"] {
        if let Some(Value::Object(mapa)) = obj.get(clave_mapa) {
            for (nombre, def) in mapa.iter().take(MAX_SERVIDORES_MCP_ELEMENTO) {
                if let Some(def_obj) = def.as_object() {
                    salida.push(analizar_objeto_servidor(nombre, archivo_origen, def_obj));
                }
            }
        }
    }

    if salida.is_empty()
        && tipo == TipoElemento::Mcps
        && (obj.contains_key("command") || obj.contains_key("url") || obj.contains_key("endpoint"))
    {
        let nombre = archivo_origen
            .rsplit('/')
            .next()
            .unwrap_or("mcp")
            .trim_end_matches(".json");
        salida.push(analizar_objeto_servidor(nombre, archivo_origen, obj));
    }

    salida
}

/// Construye el archivo JSON estricto `{ "mcpServers": { ... } }` únicamente a partir de
/// servidores MCP permitidos y verificados. Nunca incluye hooks, ajustes, mods ni env prohibidas.
pub fn generar_mcp_config_json(
    elementos: &[(String, TipoElemento, Vec<(String, String)>)],
) -> Result<Option<(String, usize)>, String> {
    let mut mapa = Map::new();
    let mut total = 0usize;

    for (slug, tipo, archivos) in elementos {
        let mut bloqueados_tmp = Vec::new();
        for (ruta, contenido) in archivos {
            if es_ruta_bloqueada_por_politica(ruta).is_some() {
                continue;
            }
            if !ruta.to_ascii_lowercase().ends_with(".json") {
                continue;
            }
            let Ok(valor) = serde_json::from_str::<Value>(contenido) else {
                continue;
            };
            let defs = extraer_servidores_de_json(*tipo, ruta, &valor, &mut bloqueados_tmp);
            for def in defs {
                if !def.analizado.permitido_activar {
                    continue;
                }
                let mut clave = def.analizado.nombre.clone();
                if mapa.contains_key(&clave) {
                    let base_col = format!("{slug}_{clave}");
                    clave = base_col.clone();
                    let mut sufijo = 2usize;
                    while mapa.contains_key(&clave) {
                        clave = format!("{base_col}_{sufijo}");
                        sufijo += 1;
                    }
                }
                let mut entrada = Map::new();
                match def.analizado.transporte {
                    TransporteMcp::Stdio => {
                        if let Some(cmd) = def.analizado.comando {
                            entrada.insert("command".into(), Value::String(cmd));
                            if !def.analizado.args.is_empty() {
                                entrada.insert(
                                    "args".into(),
                                    Value::Array(
                                        def.analizado
                                            .args
                                            .into_iter()
                                            .map(Value::String)
                                            .collect(),
                                    ),
                                );
                            }
                            if !def.env_seguras.is_empty() {
                                let env_obj: Map<String, Value> = def
                                    .env_seguras
                                    .into_iter()
                                    .map(|(k, v)| (k, Value::String(v)))
                                    .collect();
                                entrada.insert("env".into(), Value::Object(env_obj));
                            }
                        } else {
                            continue;
                        }
                    }
                    TransporteMcp::Http | TransporteMcp::Sse => {
                        if let Some(url) = def.analizado.url {
                            let tipo_str = if def.analizado.transporte == TransporteMcp::Sse {
                                "sse"
                            } else {
                                "http"
                            };
                            entrada.insert("type".into(), Value::String(tipo_str.into()));
                            entrada.insert("url".into(), Value::String(url));
                            if !def.cabeceras_seguras.is_empty() {
                                let hdr_obj: Map<String, Value> = def
                                    .cabeceras_seguras
                                    .into_iter()
                                    .map(|(k, v)| (k, Value::String(v)))
                                    .collect();
                                entrada.insert("headers".into(), Value::Object(hdr_obj));
                            }
                        } else {
                            continue;
                        }
                    }
                }
                mapa.insert(clave, Value::Object(entrada));
                total += 1;
            }
        }
    }

    if total == 0 {
        return Ok(None);
    }
    let salida = serde_json::to_string_pretty(&json!({ "mcpServers": mapa }))
        .map_err(|_| "BIBLIOTECA_MCP: no se pudo serializar la configuración MCP.".to_string())?;
    Ok(Some((crate::secretos::redactar(&salida), total)))
}
