//! Validación estricta de trending-data.json y companies.json (aitmpl.com).
use super::esquema::{
    campo_texto_opcional, campo_u64_opcional, nombre_github_valido, texto_recortado,
    validar_ruta_relativa, DatosEmpresas, DatosTendencias, EmpresaCatalogo, EntradaEnSubida,
    EntradaTendencia, TipoElemento, VERSION_CATALOGO,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const CLAVES_TRENDING: [&str; 12] = [
    "skills", "agents", "commands", "mcps", "settings", "hooks", "templates", "mods", "loops",
    "plugins", "sandbox", "all",
];

pub fn validar_slug_empresa(slug: &str) -> Result<String, String> {
    let limpio = slug.trim().to_ascii_lowercase();
    if limpio.is_empty() || limpio.len() > 80 || limpio == "." || limpio == ".." {
        return Err("BIBLIOTECA_FORMATO: slug de empresa inválido".into());
    }
    let bytes = limpio.as_bytes();
    if !bytes[0].is_ascii_alphanumeric()
        || !bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err("BIBLIOTECA_FORMATO: slug de empresa con caracteres no permitidos".into());
    }
    Ok(limpio)
}

fn es_host_privado_o_local(host_min: &str) -> bool {
    if matches!(
        host_min,
        "localhost" | "0.0.0.0" | "::" | "::1" | "metadata.google.internal"
    ) || host_min.ends_with(".localhost")
        || host_min.ends_with(".local")
        || host_min.starts_with("127.")
        || host_min.starts_with("10.")
        || host_min.starts_with("169.254.")
        || host_min.starts_with("192.168.")
    {
        return true;
    }
    if let Some(resto) = host_min.strip_prefix("172.") {
        if let Some(oct) = resto.split('.').next().and_then(|s| s.parse::<u8>().ok()) {
            if (16..=31).contains(&oct) {
                return true;
            }
        }
    }
    false
}

pub fn validar_url_web_segura(url: &str) -> Result<String, String> {
    let limpia = url.trim();
    if limpia.is_empty()
        || limpia.len() > 240
        || limpia.chars().any(|c| c.is_whitespace() || c.is_control())
        || limpia.contains('#')
    {
        return Err("BIBLIOTECA_FORMATO: URL web de empresa inválida".into());
    }
    let resto = limpia
        .strip_prefix("https://")
        .or_else(|| limpia.strip_prefix("http://"))
        .ok_or("BIBLIOTECA_FORMATO: la URL web de empresa debe usar https:// o http://")?;
    let autoridad = resto.split(['/', '?']).next().unwrap_or("");
    if autoridad.is_empty() || autoridad.contains('@') || autoridad.starts_with('[') {
        return Err("BIBLIOTECA_FORMATO: dominio web de empresa inválido".into());
    }
    let (host, puerto) = match autoridad.split_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (autoridad, None),
    };
    if let Some(p) = puerto {
        let Ok(num) = p.parse::<u16>() else {
            return Err("BIBLIOTECA_FORMATO: puerto web de empresa inválido".into());
        };
        if num == 0 {
            return Err("BIBLIOTECA_FORMATO: puerto web de empresa inválido".into());
        }
    }
    let host_min = host.to_ascii_lowercase();
    if host_min.is_empty()
        || host_min.starts_with('.')
        || host_min.ends_with('.')
        || host_min.contains("..")
        || !host_min.contains('.')
        || !host_min
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
        || es_host_privado_o_local(&host_min)
    {
        return Err("BIBLIOTECA_FORMATO: dominio web de empresa inválido".into());
    }
    Ok(limpia.to_string())
}

pub fn validar_github_empresa(valor: &str) -> Result<String, String> {
    let limpia = valor.trim();
    if limpia.is_empty()
        || limpia.len() > 240
        || limpia.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("BIBLIOTECA_FORMATO: perfil de GitHub inválido".into());
    }
    let sin_prefijo = limpia
        .strip_prefix("https://github.com/")
        .or_else(|| limpia.strip_prefix("http://github.com/"))
        .or_else(|| limpia.strip_prefix("github.com/"))
        .unwrap_or(limpia)
        .trim_end_matches('/')
        .trim_end_matches(".git");
    if sin_prefijo.contains("://") || sin_prefijo.contains('@') {
        return Err("BIBLIOTECA_FORMATO: perfil de GitHub fuera de github.com".into());
    }
    let partes: Vec<&str> = sin_prefijo.split('/').collect();
    let autor_ok = |a: &str| {
        !a.is_empty()
            && a.len() <= 39
            && a.as_bytes()[0].is_ascii_alphanumeric()
            && a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    };
    match partes.as_slice() {
        [org] if autor_ok(org) => Ok(limpia.to_string()),
        [org, repo] if nombre_github_valido(org, repo) => Ok(limpia.to_string()),
        _ => Err("BIBLIOTECA_FORMATO: perfil o repositorio de GitHub inválido".into()),
    }
}

pub fn github_url_empresa(valor: Option<&str>) -> Option<String> {
    let limpia = validar_github_empresa(valor?).ok()?;
    let sin_prefijo = limpia
        .strip_prefix("https://github.com/")
        .or_else(|| limpia.strip_prefix("http://github.com/"))
        .or_else(|| limpia.strip_prefix("github.com/"))
        .unwrap_or(&limpia)
        .trim_end_matches('/')
        .trim_end_matches(".git");
    Some(format!("https://github.com/{sin_prefijo}"))
}

fn parsear_componentes_empresa(valor: Option<&Value>) -> Result<(Vec<String>, Option<u64>), String> {
    let Some(v) = valor else {
        return Ok((vec![], None));
    };
    match v {
        Value::Null => Ok((vec![], None)),
        Value::Number(n) => {
            let total = n
                .as_u64()
                .ok_or("BIBLIOTECA_FORMATO: 'components' debe ser entero positivo")?;
            Ok((vec![], Some(total)))
        }
        Value::Array(arr) => {
            let mut vistas = BTreeSet::new();
            let mut salida = Vec::with_capacity(arr.len().min(500));
            for item in arr.iter().take(500) {
                let ref_norm = match item {
                    Value::String(s) => validar_ruta_relativa(s)?,
                    Value::Object(o) => {
                        if let Some(id) = campo_texto_opcional(o, "id", 240)? {
                            validar_ruta_relativa(&id)?
                        } else if let Some(path) = campo_texto_opcional(o, "path", 240)? {
                            let ruta = validar_ruta_relativa(&path)?;
                            if let Some(t) = campo_texto_opcional(o, "type", 40)? {
                                let tipo = TipoElemento::desde_clave(&t)
                                    .ok_or("BIBLIOTECA_FORMATO: tipo inválido en 'components' de empresa")?;
                                format!("{}/{ruta}", tipo.clave())
                            } else {
                                ruta
                            }
                        } else {
                            return Err("BIBLIOTECA_FORMATO: componente de empresa sin id ni path".into());
                        }
                    }
                    _ => return Err("BIBLIOTECA_FORMATO: entrada inválida en 'components' de empresa".into()),
                };
                if vistas.insert(ref_norm.clone()) {
                    salida.push(ref_norm);
                }
            }
            Ok((salida, None))
        }
        Value::Object(map) => {
            let mut vistas = BTreeSet::new();
            let mut salida = Vec::new();
            let mut suma_conteo = 0u64;
            let mut hubo_conteo = false;
            for (k, val) in map {
                let tipo = TipoElemento::desde_clave(k)
                    .ok_or("BIBLIOTECA_FORMATO: sección desconocida en 'components' de empresa")?;
                match val {
                    Value::Array(arr) => {
                        for item in arr.iter().take(200) {
                            let s = item
                                .as_str()
                                .ok_or("BIBLIOTECA_FORMATO: referencia de componente inválida")?;
                            let ruta = validar_ruta_relativa(s)?;
                            let id = if ruta.starts_with(&format!("{}/", tipo.clave())) {
                                ruta
                            } else {
                                format!("{}/{ruta}", tipo.clave())
                            };
                            if vistas.insert(id.clone()) && salida.len() < 500 {
                                salida.push(id);
                            }
                        }
                    }
                    Value::Number(n) => {
                        let c = n
                            .as_u64()
                            .ok_or("BIBLIOTECA_FORMATO: conteo de componente inválido")?;
                        suma_conteo = suma_conteo.saturating_add(c);
                        hubo_conteo = true;
                    }
                    _ => return Err("BIBLIOTECA_FORMATO: valor inesperado en 'components' de empresa".into()),
                }
            }
            Ok((salida, hubo_conteo.then_some(suma_conteo)))
        }
        _ => Err("BIBLIOTECA_FORMATO: 'components' de empresa tiene formato inválido".into()),
    }
}

fn ruta_tendencia(m: &serde_json::Map<String, Value>) -> Result<String, String> {
    if let Some(path) = campo_texto_opcional(m, "path", 240)? {
        return validar_ruta_relativa(&path);
    }
    // La fuente publica categoría y nombre, sin path; no se usan como URL de descarga.
    let categoria = campo_texto_opcional(m, "category", 80)?
        .ok_or("BIBLIOTECA_FORMATO: tendencia sin path ni categoría")?;
    let nombre = campo_texto_opcional(m, "name", 160)?
        .ok_or("BIBLIOTECA_FORMATO: tendencia sin nombre")?;
    validar_ruta_relativa(&format!("{categoria}/{nombre}"))
}

pub fn parsear_tendencias(bytes: &[u8]) -> Result<DatosTendencias, String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_FORMATO: trending-data.json no es un JSON válido".to_string())?;
    let obj = raiz
        .as_object()
        .ok_or("BIBLIOTECA_FORMATO: trending-data.json debe ser un objeto")?;
    let last_updated = campo_texto_opcional(obj, "lastUpdated", 64)?;
    let trending_obj = obj
        .get("trending")
        .and_then(Value::as_object)
        .ok_or("BIBLIOTECA_FORMATO: falta objeto 'trending'")?;
    let mut trending = BTreeMap::new();
    let mut encontro_seccion = false;
    for clave in CLAVES_TRENDING {
        let Some(val) = trending_obj.get(clave) else {
            continue;
        };
        if val.is_null() {
            continue;
        }
        let arr = val
            .as_array()
            .ok_or_else(|| format!("BIBLIOTECA_FORMATO: trending.{clave} debe ser lista"))?;
        encontro_seccion = true;
        let mut entradas = Vec::with_capacity(arr.len().min(500));
        for item in arr.iter().take(500) {
            let m = item
                .as_object()
                .ok_or("BIBLIOTECA_FORMATO: entrada de tendencia inválida")?;
            let name = campo_texto_opcional(m, "name", 160)?
                .ok_or("BIBLIOTECA_FORMATO: falta name en tendencia")?;
            let path = ruta_tendencia(m)?;
            let id = campo_texto_opcional(m, "id", 160)?;
            let tipo = match campo_texto_opcional(m, "type", 40)? {
                Some(rt) => Some(
                    TipoElemento::desde_clave(&rt)
                        .ok_or_else(|| format!("BIBLIOTECA_FORMATO: tipo desconocido '{rt}' en tendencia"))?
                        .clave()
                        .to_string(),
                ),
                None if clave != "all" => {
                    TipoElemento::desde_clave(clave).map(|t| t.clave().to_string())
                }
                None => id
                    .as_deref()
                    .and_then(|raw| raw.split_once('/').or_else(|| raw.split_once('-')))
                    .and_then(|(prefijo, _)| TipoElemento::desde_clave(prefijo))
                    .map(|t| t.clave().to_string()),
            };
            entradas.push(EntradaTendencia {
                id,
                tipo,
                name,
                category: campo_texto_opcional(m, "category", 80)?.unwrap_or_else(|| "general".into()),
                path,
                downloads_today: campo_u64_opcional(m, "downloadsToday")?,
                downloads_week: campo_u64_opcional(m, "downloadsWeek")?,
                downloads_month: campo_u64_opcional(m, "downloadsMonth")?,
                downloads_total: campo_u64_opcional(m, "downloadsTotal")?,
                installers_week: campo_u64_opcional(m, "installersWeek")?,
                installers_prev_week: campo_u64_opcional(m, "installersPrevWeek")?,
            });
        }
        trending.insert(clave.to_string(), entradas);
    }
    let mut rising = Vec::new();
    if let Some(val) = obj.get("rising") {
        if !val.is_null() {
            let arr = val
                .as_array()
                .ok_or("BIBLIOTECA_FORMATO: 'rising' debe ser lista")?;
            for item in arr.iter().take(200) {
                let m = item
                    .as_object()
                    .ok_or("BIBLIOTECA_FORMATO: entrada de rising inválida")?;
                let raw_tipo = campo_texto_opcional(m, "type", 40)?
                    .ok_or("BIBLIOTECA_FORMATO: falta type en rising")?;
                let tipo = TipoElemento::desde_clave(&raw_tipo)
                    .ok_or_else(|| format!("BIBLIOTECA_FORMATO: tipo desconocido '{raw_tipo}' en rising"))?
                    .clave()
                    .to_string();
                let name = campo_texto_opcional(m, "name", 160)?
                    .ok_or("BIBLIOTECA_FORMATO: falta name en rising")?;
                let path = ruta_tendencia(m)?;
                rising.push(EntradaEnSubida {
                    tipo,
                    name,
                    category: campo_texto_opcional(m, "category", 80)?.unwrap_or_else(|| "general".into()),
                    path,
                    installers_week: campo_u64_opcional(m, "installersWeek")?,
                    installers_prev_week: campo_u64_opcional(m, "installersPrevWeek")?,
                    downloads_total: campo_u64_opcional(m, "downloadsTotal")?,
                });
            }
        }
    }
    if !encontro_seccion && rising.is_empty() {
        return Err("BIBLIOTECA_FORMATO: trending-data.json no contiene secciones reconocidas".into());
    }
    Ok(DatosTendencias {
        version: VERSION_CATALOGO,
        last_updated,
        trending,
        rising,
    })
}

pub fn parsear_empresas(bytes: &[u8]) -> Result<DatosEmpresas, String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_FORMATO: companies.json no es un JSON válido".to_string())?;
    let arr = raiz
        .as_object()
        .and_then(|o| o.get("companies"))
        .and_then(Value::as_array)
        .ok_or("BIBLIOTECA_FORMATO: falta lista 'companies'")?;
    let mut companies = Vec::with_capacity(arr.len().min(200));
    let mut slugs_vistos = BTreeSet::new();
    for item in arr.iter().take(200) {
        let m = item
            .as_object()
            .ok_or("BIBLIOTECA_FORMATO: entrada de empresa inválida")?;
        let raw_slug = campo_texto_opcional(m, "slug", 80)?
            .ok_or("BIBLIOTECA_FORMATO: falta slug de empresa")?;
        let slug = validar_slug_empresa(&raw_slug)?;
        if !slugs_vistos.insert(slug.clone()) {
            continue;
        }
        let name = campo_texto_opcional(m, "name", 120)?
            .ok_or("BIBLIOTECA_FORMATO: falta name de empresa")?;
        let (official, componentes_oficiales) = match m.get("official") {
            None | Some(Value::Null) => (false, None),
            Some(Value::Bool(b)) => (*b, None),
            Some(Value::Number(n)) => {
                let cantidad = n.as_u64().ok_or("BIBLIOTECA_FORMATO: conteo 'official' inválido")?;
                (cantidad > 0, Some(cantidad))
            }
            Some(_) => return Err("BIBLIOTECA_FORMATO: 'official' debe ser booleano o conteo".into()),
        };
        let website = match campo_texto_opcional(m, "website", 240)? {
            Some(w) => Some(validar_url_web_segura(&w)?),
            None => None,
        };
        let github = match campo_texto_opcional(m, "github", 240)? {
            Some(g) => Some(validar_github_empresa(&g)?),
            None => None,
        };
        let (components, total_componentes) = parsear_componentes_empresa(m.get("components"))?;
        let componentes_comunidad = match (componentes_oficiales, total_componentes) {
            (Some(oficiales), Some(total)) => Some(total.checked_sub(oficiales)
                .ok_or("BIBLIOTECA_FORMATO: hay más oficiales que componentes")?),
            _ => None,
        };
        let mut counts = BTreeMap::new();
        match m.get("counts") {
            None | Some(Value::Null) => {}
            Some(Value::Object(c)) => {
                for (k, v) in c {
                    let n = v
                        .as_u64()
                        .ok_or("BIBLIOTECA_FORMATO: conteo de empresa inválido")?;
                    let clave = texto_recortado(k, 40);
                    if !clave.is_empty() {
                        counts.insert(clave, n);
                    }
                }
            }
            Some(_) => return Err("BIBLIOTECA_FORMATO: 'counts' debe ser un objeto".into()),
        }
        companies.push(EmpresaCatalogo {
            slug,
            name,
            description: campo_texto_opcional(m, "description", 1_000)?.unwrap_or_default(),
            website,
            github,
            components,
            total_componentes,
            official,
            componentes_oficiales,
            componentes_comunidad,
            installs: campo_u64_opcional(m, "installs")?,
            counts,
            last_added: campo_texto_opcional(m, "lastAdded", 64)?,
        });
    }
    Ok(DatosEmpresas {
        version: VERSION_CATALOGO,
        companies,
    })
}
