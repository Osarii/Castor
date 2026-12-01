//! Análisis estático puro de MCPs y plugins (L5): qué ejecuta, a qué se conecta,
//! bloqueo estricto de hooks/ajustes/mods y generación segura de `mcp-config.json`.
use crate::biblioteca::{
    esquema::{validar_ruta_relativa, ContenidoPlugin, ElementoCatalogo, TipoElemento},
    instalacion_tipos::validar_ruta_instalacion,
    reforzado_tipos::{
        AnalisisReforzado, CompatibilidadAgenteReforzado, ComponenteBloqueado, ConexionDetectada,
        EjecucionDetectada, ServidorMcpAnalizado, TransporteMcp, MAX_ARGS_SERVIDOR_MCP,
        MAX_CONEXIONES_ANALISIS, MAX_SERVIDORES_MCP_ELEMENTO,
    },
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const ENVS_PROHIBIDAS_EXTRA: &[&str] = &[
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
    "PROGRAMDATA",
    "COMSPEC",
    "PATHEXT",
    "SYSTEMROOT",
    "WINDIR",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];

const PREFIJOS_ENV_PROHIBIDOS: &[&str] = &[
    "LD_",
    "DYLD_",
    "GIT_",
    "CARGO_",
    "CODEX_",
    "CLAUDE_",
    "ORCHESTOR_",
    "CASTOR_",
    "XDG_",
    "NPM_CONFIG_",
    "BUN_",
    "RUSTUP_",
    "BASH_FUNC_",
    "ANTHROPIC_",
    "OPENAI_",
    "GEMINI_",
    "GOOGLE_",
];

const INTERPRETES_SHELL: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "dash",
    "ksh",
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
];

fn limpiar_texto(crudo: &str, max_chars: usize) -> String {
    let sin_secretos = crate::secretos::redactar(crudo.trim());
    sin_secretos.chars().take(max_chars).collect()
}

fn contiene_control_peligroso(s: &str) -> bool {
    s.bytes().any(|b| b == 0)
        || s.chars()
            .any(|c| c.is_control() && !matches!(c, '\t'))
}

pub fn es_env_prohibida(clave: &str) -> bool {
    let limpia = clave.trim();
    if limpia.is_empty() || limpia.len() > 64 {
        return true;
    }
    let mayus = limpia.to_ascii_uppercase();
    if ENVS_PROHIBIDAS_EXTRA.contains(&mayus.as_str()) {
        return true;
    }
    if PREFIJOS_ENV_PROHIBIDOS
        .iter()
        .any(|p| mayus.starts_with(p))
    {
        return true;
    }
    if mayus.ends_with("_PROXY") || mayus.ends_with("_BASE_URL") {
        return true;
    }
    crate::secretos::validar_nombre(&mayus).is_err()
}

pub fn es_ruta_bloqueada_por_politica(ruta_relativa: &str) -> Option<&'static str> {
    let min = ruta_relativa.trim().to_ascii_lowercase();
    for seg in min.split('/') {
        let base = seg.rsplit_once('.').map_or(seg, |(a, _)| a);
        if matches!(seg, "hooks" | "hook" | "hooks.json" | "hook.json")
            || matches!(base, "hooks" | "hook")
        {
            return Some("hooks");
        }
        if matches!(
            seg,
            "settings" | "setting" | "settings.json" | "settings.local.json" | "ajustes"
        ) || base == "settings"
            || base.starts_with("settings.")
        {
            return Some("settings");
        }
        if matches!(seg, "mods" | "mod" | "mods.json") || matches!(base, "mods" | "mod") {
            return Some("mods");
        }
    }
    None
}

fn categoria_clave_bloqueada(clave: &str) -> Option<&'static str> {
    match clave.trim().to_ascii_lowercase().as_str() {
        "hooks" | "hook" | "pretooluse" | "posttooluse" => Some("hooks"),
        "settings" | "setting" | "ajustes" => Some("settings"),
        "mods" | "mod" => Some("mods"),
        "permissions" | "permissionmode" | "permission-mode" | "permission_mode"
        | "allowedtools" | "allowed-tools" | "allowed_tools" | "disallowedtools"
        | "disallowed-tools" | "disallowed_tools" => Some("permisos"),
        "installcommand" | "install_command" | "postinstall" | "preinstall" | "scripts" => {
            Some("instalador")
        }
        _ => None,
    }
}

fn motivo_bloqueo_categoria(categoria: &str) -> String {
    match categoria {
        "hooks" => {
            "Quimera nunca activa hooks (ejecutan código automático dentro del agente), tampoco dentro de un plugin."
                .into()
        }
        "settings" => {
            "Quimera nunca aplica ajustes del catálogo (alteran permisos o comportamiento global), tampoco dentro de un plugin."
                .into()
        }
        "mods" => {
            "Quimera nunca activa mods del catálogo, tampoco dentro de un plugin.".into()
        }
        "permisos" => {
            "Los permisos y herramientas del catálogo se ignoran: no amplían privilegios ni cambian el aislamiento."
                .into()
        }
        _ => {
            "Quimera nunca ejecuta instaladores externos ni scripts de terceros (como comandos Node/npm)."
                .into()
        }
    }
}

fn validar_url_mcp_remota(cruda: &str) -> Result<(String, String, String), String> {
    let limpia = cruda.trim();
    if limpia.is_empty() || limpia.len() > 512 || contiene_control_peligroso(limpia) {
        return Err("URL remota vacía, demasiado larga o con caracteres de control.".into());
    }
    if limpia.contains(char::is_whitespace) || limpia.contains('#') {
        return Err("URL remota con espacios o fragmentos no permitidos.".into());
    }
    let (esquema, resto) = limpia
        .split_once("://")
        .ok_or_else(|| "URL remota sin esquema (se exige https:// o http://127.0.0.1).".to_string())?;
    let esquema_min = esquema.to_ascii_lowercase();
    let autoridad = resto.split(['/', '?']).next().unwrap_or("");
    if autoridad.is_empty() || autoridad.contains('@') {
        return Err("URL remota sin host válido o con credenciales incrustadas.".into());
    }
    let host = if autoridad.starts_with('[') {
        autoridad
            .split(']')
            .next()
            .map(|h| h.trim_start_matches('['))
            .unwrap_or("")
            .to_ascii_lowercase()
    } else {
        autoridad
            .split(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
    {
        return Err("Host remoto fuera de formato seguro.".into());
    }
    let es_local = matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1");
    let protocolo = match esquema_min.as_str() {
        "https" => "https".to_string(),
        "http" if es_local => "http-local".to_string(),
        _ => {
            return Err(
                "Solo se permiten URLs HTTPS o locales (http://127.0.0.1 / http://localhost)."
                    .into(),
            );
        }
    };
    Ok((limpia.to_string(), host, protocolo))
}

fn extraer_urls_en_texto(texto: &str) -> Vec<(String, String)> {
    let mut salida = Vec::new();
    for token in texto.split(|c: char| {
        c.is_whitespace() || matches!(c, '"' | '\'' | ',' | ';' | '(' | ')' | '<' | '>')
    }) {
        let limpio = token.trim_matches(['[', ']', '{', '}']);
        let min = limpio.to_ascii_lowercase();
        let prefijo = [
            "https://",
            "http://",
            "wss://",
            "ws://",
            "postgresql://",
            "postgres://",
            "mysql://",
            "mongodb://",
            "mongodb+srv://",
            "redis://",
            "rediss://",
        ]
        .iter()
        .find(|p| min.starts_with(*p));
        let Some(&esquema_prefijo) = prefijo else {
            continue;
        };
        let protocolo = esquema_prefijo.trim_end_matches("://").to_string();
        let resto = &limpio[esquema_prefijo.len()..];
        let autoridad = resto.split(['/', '?', '#']).next().unwrap_or("");
        let sin_creds = autoridad.rsplit('@').next().unwrap_or(autoridad);
        let host = sin_creds.split(':').next().unwrap_or("").trim();
        if !host.is_empty() && !host.starts_with('$') && !host.starts_with('<') {
            salida.push((host.to_ascii_lowercase(), protocolo));
        } else {
            salida.push((limpiar_texto(limpio, 120), protocolo));
        }
    }
    salida
}

fn extraer_placeholders_env(texto: &str, destino: &mut BTreeSet<String>) {
    let bytes = texto.as_bytes();
    let mut i = 0usize;
    while i + 3 < bytes.len() {
        if bytes[i] == b'$' && bytes[i + 1] == b'{' {
            if let Some(cierre) = texto[i + 2..].find('}') {
                let candidato = texto[i + 2..i + 2 + cierre].trim();
                let nombre = candidato.split([':', '-', '=']).next().unwrap_or("").trim();
                if !nombre.is_empty()
                    && nombre.len() <= 64
                    && nombre
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                {
                    destino.insert(nombre.to_string());
                }
                i += 2 + cierre + 1;
                continue;
            }
        }
        i += 1;
    }
}

fn nombre_binario_base(comando: &str) -> String {
    comando
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(comando.trim())
        .to_ascii_lowercase()
}

fn registro_implicito_comando(comando: &str) -> Option<(&'static str, &'static str)> {
    match nombre_binario_base(comando).as_str() {
        "npx" | "npx.cmd" | "pnpx" | "bunx" => Some((
            "registry.npmjs.org (vía lanzador de paquetes)",
            "Descarga y ejecuta paquetes npm en tiempo de ejecución.",
        )),
        "uvx" | "pipx" => Some((
            "pypi.org (vía lanzador de paquetes Python)",
            "Descarga y ejecuta paquetes Python en tiempo de ejecución.",
        )),
        "docker" | "podman" => Some((
            "Registro de contenedores (docker/podman)",
            "Puede descargar o ejecutar imágenes de contenedores.",
        )),
        _ => None,
    }
}

fn nombre_servidor_valido(nombre: &str) -> bool {
    let limpia = nombre.trim();
    !limpia.is_empty()
        && limpia.len() <= 64
        && limpia
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

#[derive(Debug, Clone)]
struct DefinicionMcpExtraida {
    analizado: ServidorMcpAnalizado,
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
                    cabeceras.insert(limpiar_texto(clave, 64));
                    if let Some(val_str) = v.as_str() {
                        if contiene_control_peligroso(val_str) || val_str.len() > 512 {
                            bloqueos.push(format!("Valor inválido en la cabecera '{clave}'."));
                            continue;
                        }
                        extraer_placeholders_env(val_str, &mut vars_env);
                        cabeceras_seguras
                            .insert(clave.to_string(), crate::secretos::redactar(val_str));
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
                    comando_final = Some(cmd);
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

fn extraer_servidores_de_json(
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

pub fn es_archivo_guia_segura_plugin(ruta_relativa: &str) -> bool {
    if es_ruta_bloqueada_por_politica(ruta_relativa).is_some() {
        return false;
    }
    let min = ruta_relativa.to_ascii_lowercase();
    min.ends_with(".md") || min.ends_with(".txt")
}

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
    if let Some(Value::String(ruta_mcp)) = obj.get("mcpServers") {
        candidatos_rel.push(ruta_mcp.clone());
    }
    for clave in ["skills", "agents", "commands"] {
        match obj.get(clave) {
            Some(Value::String(s)) => candidatos_rel.push(s.clone()),
            Some(Value::Array(arr)) => {
                for item in arr.iter().take(16) {
                    if let Some(s) = item.as_str() {
                        candidatos_rel.push(s.clone());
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
        // Para `.mcp.json` en la raíz del plugin, el nombre relativo instalado es `mcp.json`
        // (sin punto inicial) para respetar `validar_ruta_instalacion`.
        let ruta_local = if rel_repo == ".mcp.json" {
            "mcp.json".to_string()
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
                    clave = format!("{slug}_{clave}");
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
