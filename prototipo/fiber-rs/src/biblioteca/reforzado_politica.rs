//! Reglas de política, validaciones de URLs/entorno y utilidades puras para L5.
use std::collections::BTreeSet;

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
    "_JAVA_OPTIONS",
    "JDK_JAVA_OPTIONS",
    "ELECTRON_RUN_AS_NODE",
    "REQUESTS_CA_BUNDLE",
    "CURL_CA_BUNDLE",
    "UV_INDEX_URL",
    "UV_EXTRA_INDEX_URL",
    "PIP_INDEX_URL",
    "PIP_EXTRA_INDEX_URL",
    "PIP_CONFIG_FILE",
    "DENO_DIR",
    "DENO_CERT",
    "GOPATH",
    "GOBIN",
    "CGO_CFLAGS",
    "CGO_LDFLAGS",
    "DOTNET_STARTUP_HOOKS",
    "PHP_INI_SCAN_DIR",
];

const CABECERAS_MCP_PROHIBIDAS: &[&str] = &[
    "host",
    "content-length",
    "transfer-encoding",
    "connection",
    "upgrade",
    "te",
    "trailer",
    "proxy-authorization",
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

pub(super) const INTERPRETES_SHELL: &[&str] = &[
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

pub(super) fn limpiar_texto(crudo: &str, max_chars: usize) -> String {
    let sin_secretos = crate::secretos::redactar(crudo.trim());
    sin_secretos.chars().take(max_chars).collect()
}

pub(super) fn contiene_control_peligroso(s: &str) -> bool {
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

pub fn es_archivo_guia_segura_plugin(ruta_relativa: &str) -> bool {
    if es_ruta_bloqueada_por_politica(ruta_relativa).is_some() {
        return false;
    }
    let min = ruta_relativa.to_ascii_lowercase();
    min.ends_with(".md") || min.ends_with(".txt")
}

pub(super) fn categoria_clave_bloqueada(clave: &str) -> Option<&'static str> {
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

pub(super) fn motivo_bloqueo_categoria(categoria: &str) -> String {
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

pub(super) fn es_cabecera_mcp_prohibida(clave: &str) -> bool {
    CABECERAS_MCP_PROHIBIDAS.contains(&clave.trim().to_ascii_lowercase().as_str())
}

pub(super) fn validar_url_mcp_remota(cruda: &str) -> Result<(String, String, String), String> {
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
    let (host, puerto_opt) = if let Some(sin_ini) = autoridad.strip_prefix('[') {
        let Some((ipv6, cola)) = sin_ini.split_once(']') else {
            return Err("Host IPv6 mal formado en la URL remota.".into());
        };
        let puerto = if cola.is_empty() {
            None
        } else if let Some(p) = cola.strip_prefix(':') {
            Some(p)
        } else {
            return Err("Puerto mal formado en la URL remota.".into());
        };
        (ipv6.to_ascii_lowercase(), puerto)
    } else if let Some((h, p)) = autoridad.split_once(':') {
        (h.to_ascii_lowercase(), Some(p))
    } else {
        (autoridad.to_ascii_lowercase(), None)
    };
    if let Some(p) = puerto_opt {
        let Ok(num) = p.parse::<u16>() else {
            return Err("Puerto inválido en la URL remota.".into());
        };
        if num == 0 {
            return Err("Puerto inválido en la URL remota.".into());
        }
    }
    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
    {
        return Err("Host remoto fuera de formato seguro.".into());
    }
    let ultimo = host.rsplit('.').next().unwrap_or("");
    let termina_en_numero = ultimo.bytes().all(|b| b.is_ascii_digit())
        || ultimo.strip_prefix("0x").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_hexdigit()));
    if termina_en_numero && host.parse::<std::net::Ipv4Addr>()
        .map_or(true, |ip| ip.to_string() != host) {
        return Err("Usa una dirección IPv4 decimal completa, sin ceros iniciales ni otras bases.".into());
    }
    let ip = host.parse::<std::net::IpAddr>().ok();
    let ipv4 = match ip {
        Some(std::net::IpAddr::V4(ip)) => Some(ip),
        Some(std::net::IpAddr::V6(ip)) => ip.to_ipv4_mapped(),
        None => None,
    };
    if ip.is_some_and(|ip| ip.is_unspecified())
        || ipv4.is_some_and(|ip| ip.is_unspecified() || ip.is_link_local()) {
        return Err("Dirección de metadatos o comodín bloqueada por seguridad.".into());
    }
    if matches!(
        host.as_str(),
        "0.0.0.0" | "::" | "169.254.169.254" | "metadata.google.internal" | "::ffff:169.254.169.254"
    ) || host.starts_with("169.254.")
    {
        return Err("Dirección de metadatos o comodín bloqueada por seguridad.".into());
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

pub(super) fn extraer_urls_en_texto(texto: &str) -> Vec<(String, String)> {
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

pub(super) fn extraer_placeholders_env(texto: &str, destino: &mut BTreeSet<String>) {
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

pub(super) fn nombre_binario_base(comando: &str) -> String {
    comando
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(comando.trim())
        .to_ascii_lowercase()
}

pub(super) fn registro_implicito_comando(comando: &str) -> Option<(&'static str, &'static str)> {
    match nombre_binario_base(comando).as_str() {
        "npx" | "npx.cmd" | "pnpx" | "bunx" | "npm" | "npm.cmd" | "pnpm" | "yarn" => Some((
            "registry.npmjs.org (vía lanzador de paquetes)",
            "Descarga y ejecuta paquetes npm en tiempo de ejecución.",
        )),
        "uvx" | "pipx" | "uv" | "pip" | "pip3" => Some((
            "pypi.org (vía lanzador de paquetes Python)",
            "Descarga y ejecuta paquetes Python en tiempo de ejecución.",
        )),
        "deno" => Some((
            "jsr.io / deno.land (vía lanzador Deno)",
            "Puede descargar y ejecutar módulos remotos en tiempo de ejecución.",
        )),
        "docker" | "podman" => Some((
            "Registro de contenedores (docker/podman)",
            "Puede descargar o ejecutar imágenes de contenedores.",
        )),
        "curl" | "wget" => Some((
            "Red externa (cliente HTTP directo)",
            "Realiza descargas o peticiones directas por red.",
        )),
        _ => None,
    }
}

pub(super) fn nombre_servidor_valido(nombre: &str) -> bool {
    let limpia = nombre.trim();
    !limpia.is_empty()
        && limpia.len() <= 64
        && limpia
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
