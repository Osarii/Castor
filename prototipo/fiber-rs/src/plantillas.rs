use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::io::Read;

type ContractError = String;

fn inflate_raw(data: &[u8], expanded: usize) -> Result<Vec<u8>, ContractError> {
    let decoder = flate2::read::DeflateDecoder::new(data);
    let mut out = Vec::with_capacity(expanded);
    decoder
        .take((expanded + 1) as u64)
        .read_to_end(&mut out)
        .map_err(|_| err("ZIP"))?;
    if out.len() != expanded {
        return Err(err("ZIP"));
    }
    Ok(out)
}

pub const TEMPLATE_MAX_BYTES: usize = 16 * 1024 * 1024;
const TEMPLATE_MAX_FILES: usize = 800;
const TEMPLATE_MAX_COMPRESSION_RATIO: usize = 1_000;
const RESPONSE_MAX_BYTES: usize = 6 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateField {
    pub description: String,
    pub max: usize,
    pub item: Option<BTreeMap<String, TemplateField>>,
    pub max_items: usize,
    pub fuente: Option<String>,
    pub opcional: bool,
    pub ejemplo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub html: String,
    pub fields: BTreeMap<String, TemplateField>,
    pub license: Option<Vec<u8>>,
    pub files: BTreeMap<String, Vec<u8>>,
    pub salida: Option<String>,
    pub permite_externos: HashSet<String>,
    pub repo: bool,
    pub campos_en: HashSet<String>,
    pub descripcion: String,
}

fn err(reason: &str) -> ContractError {
    format!("MISSION_TEMPLATE_INVALID: {reason}")
}

fn u16_at(bytes: &[u8], at: usize) -> Result<usize, ContractError> {
    let value: [u8; 2] = bytes
        .get(at..at + 2)
        .ok_or_else(|| err("ZIP"))?
        .try_into()
        .map_err(|_| err("ZIP"))?;
    Ok(u16::from_le_bytes(value) as usize)
}
fn u32_at(bytes: &[u8], at: usize) -> Result<usize, ContractError> {
    let value: [u8; 4] = bytes
        .get(at..at + 4)
        .ok_or_else(|| err("ZIP"))?
        .try_into()
        .map_err(|_| err("ZIP"))?;
    Ok(u32::from_le_bytes(value) as usize)
}
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        let mut x = (crc ^ byte as u32) & 0xff;
        for _ in 0..8 {
            x = if x & 1 != 0 {
                0xedb8_8320 ^ (x >> 1)
            } else {
                x >> 1
            };
        }
        crc = (crc >> 8) ^ x;
    }
    !crc
}
fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains(['\\', '\0'])
        && !name.starts_with('/')
        && !name
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        && !name.contains(':')
}

fn legacy_name(name: &str) -> bool {
    name == "plantilla.json"
        || name.starts_with("LICENSE")
        || matches!(
            name.rsplit('.').next(),
            Some(
                "html"
                    | "css"
                    | "js"
                    | "json"
                    | "svg"
                    | "md"
                    | "png"
                    | "jpg"
                    | "jpeg"
                    | "woff2"
                    | "ico"
            )
        )
}

fn ignored_name(name: &str) -> bool {
    name.split('/').any(|part| part == "node_modules")
        || matches!(
            name.rsplit('/').next(),
            Some("package-lock.json" | "pnpm-lock.yaml" | "yarn.lock" | "bun.lockb")
        )
}

/// Reads a deliberately small ZIP without extracting it to disk.
pub fn load_template_zip(zip: &[u8]) -> Result<Template, ContractError> {
    if zip.len() < 22 || zip.len() > TEMPLATE_MAX_BYTES {
        return Err(err("ZIP_SIZE"));
    }
    let eocd = (0..=zip.len() - 22)
        .rev()
        .find(|&i| zip.get(i..i + 4) == Some(b"PK\x05\x06".as_slice()))
        .ok_or_else(|| err("ZIP"))?;
    let entries = u16_at(zip, eocd + 10)?;
    let cd_size = u32_at(zip, eocd + 12)?;
    let cd = u32_at(zip, eocd + 16)?;
    if entries == 0
        || entries > TEMPLATE_MAX_FILES
        || cd.checked_add(cd_size).filter(|&end| end <= eocd).is_none()
    {
        return Err(err("ZIP"));
    }
    let mut pos = cd;
    let mut files = BTreeMap::new();
    let mut total = 0usize;
    for _ in 0..entries {
        if zip.get(pos..pos + 4) != Some(b"PK\x01\x02".as_slice()) {
            return Err(err("ZIP"));
        }
        let flags = u16_at(zip, pos + 8)?;
        let method = u16_at(zip, pos + 10)?;
        let expected_crc = u32_at(zip, pos + 16)? as u32;
        let compressed = u32_at(zip, pos + 20)?;
        let expanded = u32_at(zip, pos + 24)?;
        let name_len = u16_at(zip, pos + 28)?;
        let extra_len = u16_at(zip, pos + 30)?;
        let comment_len = u16_at(zip, pos + 32)?;
        let external = u32_at(zip, pos + 38)?;
        let local = u32_at(zip, pos + 42)?;
        let end = pos
            .checked_add(46 + name_len + extra_len + comment_len)
            .filter(|&v| v <= eocd)
            .ok_or_else(|| err("ZIP"))?;
        if flags & 1 != 0 || flags & 0x40 != 0 || method > 8 || (external >> 16) & 0xf000 == 0xa000
        {
            return Err(err("ZIP_UNSAFE"));
        }
        let name = std::str::from_utf8(&zip[pos + 46..pos + 46 + name_len])
            .map_err(|_| err("ZIP_NAME"))?;
        if expanded > TEMPLATE_MAX_BYTES
            || (method == 8
                && (compressed == 0
                    || expanded > compressed.saturating_mul(TEMPLATE_MAX_COMPRESSION_RATIO)))
        {
            return Err(err("ZIP_UNSAFE"));
        }
        if ignored_name(name) {
            pos = end;
            continue;
        }
        if !safe_name(name)
            || files.contains_key(name)
            || total
                .checked_add(expanded)
                .filter(|&v| v <= TEMPLATE_MAX_BYTES)
                .is_none()
        {
            return Err(err("ZIP_UNSAFE"));
        }
        if zip.get(local..local + 4) != Some(b"PK\x03\x04".as_slice()) {
            return Err(err("ZIP"));
        }
        let local_name = u16_at(zip, local + 26)?;
        let local_extra = u16_at(zip, local + 28)?;
        let start = local
            .checked_add(30 + local_name + local_extra)
            .ok_or_else(|| err("ZIP"))?;
        let data = zip
            .get(start..start.checked_add(compressed).ok_or_else(|| err("ZIP"))?)
            .ok_or_else(|| err("ZIP"))?;
        let raw = if method == 0 {
            if compressed != expanded {
                return Err(err("ZIP"));
            }
            data.to_vec()
        } else if method == 8 {
            inflate_raw(data, expanded)?
        } else {
            return Err(err("ZIP_UNSUPPORTED"));
        };
        if raw.len() != expanded || crc32(&raw) != expected_crc {
            return Err(err("ZIP"));
        }
        total += raw.len();
        files.insert(name.to_string(), raw);
        pos = end;
    }
    let manifest_bytes = files
        .remove("plantilla.json")
        .ok_or_else(|| err("ZIP_REQUIRED"))?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes).map_err(|_| err("MANIFEST"))?;
    let fields = parse_fields(&manifest)?;
    let repo = manifest
        .get("modo")
        .map_or(Ok(false), |v| match v.as_str() {
            Some("repo") => Ok(true),
            Some(_) => Err(err("MANIFEST")),
            None => Err(err("MANIFEST")),
        })?;
    let campos_en: HashSet<String> = if repo {
        manifest
            .get("campos_en")
            .and_then(Value::as_array)
            .ok_or_else(|| err("MANIFEST"))?
            .iter()
            .map(|v| {
                v.as_str()
                    .filter(|p| safe_name(p))
                    .map(str::to_string)
                    .ok_or_else(|| err("MANIFEST"))
            })
            .collect::<Result<_, _>>()?
    } else {
        HashSet::new()
    };
    if !repo && files.keys().any(|name| !legacy_name(name))
        || repo && campos_en.iter().any(|name| !files.contains_key(name))
    {
        return Err(err("MANIFEST"));
    }
    let salida = manifest
        .get("salida")
        .and_then(Value::as_str)
        .map(str::to_string);
    if let Some(salida) = &salida {
        if !safe_output_dir(salida) {
            return Err(err("MANIFEST"));
        }
    }
    let permite_externos = manifest
        .get("permite_externos")
        .map_or(Ok(HashSet::new()), |v| {
            v.as_array()
                .ok_or_else(|| err("MANIFEST"))
                .and_then(|items| {
                    items
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_string)
                                .ok_or_else(|| err("MANIFEST"))
                        })
                        .collect()
                })
        })?;
    let html = files
        .get("index.html")
        .map(|raw| String::from_utf8(raw.clone()).map_err(|_| err("UTF8")))
        .transpose()?
        .unwrap_or_default();
    if !repo && salida.is_none() && html.is_empty() {
        return Err(err("ZIP_REQUIRED"));
    }
    let mut all_text = String::new();
    for (name, raw) in &files {
        if (!repo && is_text(name)) || (repo && campos_en.contains(name)) {
            let text = std::str::from_utf8(raw).map_err(|_| err("UTF8"))?;
            validate_markers(text, name, &fields)?;
            if !repo {
                validate_output(text, name, &permite_externos)?;
            }
            all_text.push_str(text);
        }
    }
    if fields
        .iter()
        .any(|(field, spec)| spec.item.is_none() && !all_text.contains(&format!("{{{{{field}}}}}")))
    {
        return Err(err("MARKERS"));
    }
    let license = files
        .iter()
        .find(|(name, _)| name.starts_with("LICENSE"))
        .map(|(_, data)| data.clone());
    Ok(Template {
        html,
        fields,
        license,
        files,
        salida,
        permite_externos,
        repo,
        campos_en,
        descripcion: manifest
            .get("descripcion")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(300)
            .collect(),
    })
}

fn parse_fields(manifest: &Value) -> Result<BTreeMap<String, TemplateField>, ContractError> {
    let obj = manifest.as_object().ok_or_else(|| err("MANIFEST"))?;
    if obj.get("version").and_then(Value::as_u64) != Some(1) {
        return Err(err("MANIFEST"));
    }
    let values = obj
        .get("campos")
        .and_then(Value::as_object)
        .ok_or_else(|| err("MANIFEST"))?;
    if values.is_empty() || values.len() > 40 {
        return Err(err("MANIFEST"));
    }
    let mut fields = BTreeMap::new();
    for (name, value) in values {
        let v = value.as_object().ok_or_else(|| err("MANIFEST"))?;
        if v.get("fuente").is_some_and(|source| !source.is_string())
            || v.get("opcional")
                .is_some_and(|optional| !optional.is_boolean())
            || v.get("ejemplo").is_some_and(|example| !example.is_string())
        {
            return Err(err("MANIFEST"));
        }
        if !valid_field(name) {
            return Err(err("MANIFEST"));
        }
        if v.get("tipo").and_then(Value::as_str) == Some("lista") {
            let max_items = v
                .get("max_items")
                .and_then(Value::as_u64)
                .filter(|n| (1..=20).contains(n))
                .ok_or_else(|| err("MANIFEST"))? as usize;
            let item = v
                .get("item")
                .and_then(Value::as_object)
                .ok_or_else(|| err("MANIFEST"))?;
            if item.is_empty() || item.len() > 40 {
                return Err(err("MANIFEST"));
            }
            let mut sub = BTreeMap::new();
            for (sub_name, sub_value) in item {
                if !valid_field(sub_name) {
                    return Err(err("MANIFEST"));
                }
                let entry = sub_value.as_object().ok_or_else(|| err("MANIFEST"))?;
                let max = entry
                    .get("max")
                    .and_then(Value::as_u64)
                    .filter(|n| (1..=2000).contains(n))
                    .map(|n| n.min(80) as usize)
                    .unwrap_or(80);
                sub.insert(
                    sub_name.clone(),
                    TemplateField {
                        description: entry
                            .get("descripcion")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        max,
                        item: None,
                        max_items: 0,
                        fuente: entry
                            .get("fuente")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        opcional: entry
                            .get("opcional")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        ejemplo: entry
                            .get("ejemplo")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                    },
                );
            }
            fields.insert(
                name.clone(),
                TemplateField {
                    description: v
                        .get("descripcion")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    max: 0,
                    item: Some(sub),
                    max_items,
                    fuente: None,
                    opcional: false,
                    ejemplo: None,
                },
            );
            continue;
        }
        let max = v
            .get("max")
            .and_then(Value::as_u64)
            .filter(|v| (1..=2000).contains(v))
            .map(|v| v as usize)
            .or_else(|| {
                v.get("fuente")
                    .and_then(Value::as_str)
                    .filter(|s| s.starts_with("proyecto."))
                    .map(|_| 2000)
            })
            .ok_or_else(|| err("MANIFEST"))?;
        fields.insert(
            name.clone(),
            TemplateField {
                description: v
                    .get("descripcion")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                max,
                item: None,
                max_items: 0,
                fuente: v.get("fuente").and_then(Value::as_str).map(str::to_string),
                opcional: v.get("opcional").and_then(Value::as_bool).unwrap_or(false),
                ejemplo: v.get("ejemplo").and_then(Value::as_str).map(str::to_string),
            },
        );
    }
    for field in fields.values().flat_map(|field| {
        std::iter::once(field).chain(field.item.iter().flat_map(|item| item.values()))
    }) {
        if field.fuente.as_deref().is_some_and(|source| {
            source != "redactar"
                && !source
                    .strip_prefix("proyecto.")
                    .is_some_and(|path| !path.is_empty() && path.split('.').all(valid_field))
        }) {
            return Err(err("SOURCE"));
        }
    }
    Ok(fields)
}
fn valid_field(name: &str) -> bool {
    let mut c = name.chars();
    matches!(c.next(), Some(x) if x.is_ascii_lowercase())
        && name.len() <= 32
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_' || x == '.')
}
fn is_text(name: &str) -> bool {
    matches!(
        name.rsplit('.').next(),
        Some("html" | "css" | "js" | "json" | "svg" | "md")
    )
}
fn is_code_string_file(name: &str) -> bool {
    matches!(
        name.rsplit('.').next(),
        Some("ts" | "tsx" | "js" | "mjs" | "cjs" | "jsx" | "json" | "jsonc")
    )
}
fn safe_output_dir(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains(['\\', ':'])
        && !path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
}
fn validate_markers(
    text: &str,
    name: &str,
    fields: &BTreeMap<String, TemplateField>,
) -> Result<(), ContractError> {
    let mut found = HashSet::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        if rest[start..].starts_with("{{@abre}}") {
            rest = &rest[start + "{{@abre}}".len()..];
            continue;
        }
        if rest[start..].starts_with("{{@cierra}}") {
            rest = &rest[start + "{{@cierra}}".len()..];
            continue;
        }
        if rest[start..].starts_with("{{@sep}}") {
            rest = &rest[start + "{{@sep}}".len()..];
            continue;
        }
        let tail = &rest[start + 2..];
        let end = tail.find("}}").ok_or_else(|| err("MARKERS"))?;
        let name = tail[..end].trim();
        let list = name.strip_prefix('#').or_else(|| name.strip_prefix('/'));
        let known = fields.contains_key(name)
            || fields.values().any(|field| {
                field
                    .item
                    .as_ref()
                    .is_some_and(|item| item.contains_key(name))
            });
        if list.map_or(!valid_field(name) || !known, |n| {
            !valid_field(n) || fields.get(n).and_then(|f| f.item.as_ref()).is_none()
        }) {
            return Err(err("MARKERS"));
        }
        if !name.starts_with(['#', '/']) && fields.contains_key(name) {
            found.insert(name.to_string());
        }
        rest = &tail[end + 2..];
    }
    if rest.contains("}}") {
        return Err(err("MARKERS"));
    }
    if name.ends_with(".css") && !found.is_empty() {
        return Err(err("MARKERS_CONTEXT"));
    }
    Ok(())
}

fn validate_output(
    text: &str,
    name: &str,
    permitted: &HashSet<String>,
) -> Result<(), ContractError> {
    let lower = text.to_ascii_lowercase();
    for needle in [
        "src=\"http",
        "src='http",
        "href=\"http",
        "href='http",
        "url(http",
    ] {
        if lower.contains(needle) && !permitted.iter().any(|value| text.contains(value)) {
            return Err(err("EXTERNALS"));
        }
    }
    if lower.contains("{{") || lower.contains("}}") {
        return Ok(());
    }
    if name.ends_with(".html") {
        validate_html(text)?;
    }
    Ok(())
}

pub fn template_prompt(template: &Template) -> String {
    let fields: Map<String, Value> = template
        .fields
        .iter().filter(|(_, field)| field.fuente.as_deref().is_none_or(|source| source == "redactar"))
        .map(|(name, field)| {
            (
                name.clone(),
                if let Some(item) = &field.item { serde_json::json!({"tipo":"lista", "max_items":field.max_items, "item": item.iter().map(|(n, f)| (n.clone(), serde_json::json!({"descripcion":f.description,"max":f.max}))).collect::<Map<_, _>>()}) } else { serde_json::json!({"descripcion": field.description, "max": field.max, "ejemplo":field.ejemplo}) },
            )
        })
        .collect();
    format!("Template fields (the only content contract): {}\nReply with one JSON object containing exactly these keys; strings or declared lists only; no prose or Markdown.", Value::Object(fields))
}

pub fn resolver_valores(
    template: &Template,
    datos: &Value,
    redactados: &Value,
) -> Result<Value, ContractError> {
    let creados = redactados.as_object().ok_or_else(|| err("VALUES"))?;
    let esperados: Vec<_> = template
        .fields
        .iter()
        .filter(|(_, f)| f.fuente.as_deref().is_none_or(|s| s == "redactar"))
        .map(|(n, _)| n.as_str())
        .collect();
    if creados.len() != esperados.len()
        || creados.keys().any(|key| !esperados.contains(&key.as_str()))
    {
        return Err(err("VALUES_KEYS"));
    }
    let mut values = creados.clone();
    let mut faltantes = Vec::new();
    for (name, field) in &template.fields {
        let Some(source) = field
            .fuente
            .as_deref()
            .and_then(|s| s.strip_prefix("proyecto."))
        else {
            continue;
        };
        let value = datos
            .get(source)
            .or_else(|| {
                source
                    .split('.')
                    .try_fold(datos, |node, part| node.get(part))
            })
            .and_then(Value::as_str);
        match value {
            Some(text) if !text.is_empty() => {
                values.insert(name.clone(), Value::String(text.into()));
            }
            _ if field.opcional => {
                values.insert(name.clone(), Value::String(String::new()));
            }
            _ => faltantes.push(format!("dato faltante: proyecto.{source}")),
        }
    }
    if !faltantes.is_empty() {
        return Err(faltantes.join("\n"));
    }
    let result = Value::Object(values);
    render_template_files(template, &result)?;
    Ok(result)
}

pub fn cargar_plantilla_local(
    dir: &std::path::Path,
    nombre: &str,
) -> Result<Template, ContractError> {
    if nombre.is_empty()
        || nombre.contains("..")
        || !nombre
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(err("NAME"));
    }
    let zip = std::fs::read(dir.join(format!("{nombre}.zip")))
        .map_err(|e| format!("MISSION_TEMPLATE_READ: {e}"))?;
    load_template_zip(&zip)
}
pub fn render_template(template: &Template, values: &Value) -> Result<String, ContractError> {
    let mut files = render_template_files(template, values)?;
    if template.repo {
        return Ok(String::new());
    }
    files
        .remove("index.html")
        .ok_or_else(|| err("ZIP_REQUIRED"))
}
pub fn rendered_template_files(
    template: &Template,
    values: &Value,
) -> Result<BTreeMap<String, Vec<u8>>, ContractError> {
    let rendered = render_template_files(template, values)?;
    let mut files = template.files.clone();
    for (path, text) in rendered {
        files.insert(path, text.into_bytes());
    }
    Ok(files
        .into_iter()
        .filter(|(path, _)| path != "plantilla.json")
        .collect())
}
pub fn render_template_files(
    template: &Template,
    values: &Value,
) -> Result<BTreeMap<String, String>, ContractError> {
    if serde_json::to_vec(values).map_or(true, |v| v.len() > RESPONSE_MAX_BYTES) {
        return Err(err("VALUES_SIZE"));
    }
    let obj = values.as_object().ok_or_else(|| err("VALUES"))?;
    if obj.len() != template.fields.len() || obj.keys().any(|k| !template.fields.contains_key(k)) {
        return Err(err("VALUES_KEYS"));
    }
    for (name, spec) in &template.fields {
        if let Some(item) = &spec.item {
            let values = obj
                .get(name)
                .and_then(Value::as_array)
                .ok_or_else(|| err("VALUES_TYPE"))?;
            if values.len() > spec.max_items {
                return Err(err("VALUES_LIST"));
            }
            for value in values {
                let map = value.as_object().ok_or_else(|| err("VALUES_LIST"))?;
                if map.len() != item.len() || map.keys().any(|k| !item.contains_key(k)) {
                    return Err(err("VALUES_KEYS"));
                }
                for (key, f) in item {
                    let text = map
                        .get(key)
                        .and_then(Value::as_str)
                        .ok_or_else(|| err("VALUES_TYPE"))?;
                    if text.chars().count() > f.max || text.chars().any(char::is_control) {
                        return Err(err("VALUES_TEXT"));
                    }
                }
            }
        } else {
            let text = obj
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(|| err("VALUES_TYPE"))?;
            if text.chars().count() > spec.max
                || text.chars().any(char::is_control)
                || text.contains("{{")
            {
                return Err(err("VALUES_TEXT"));
            }
        }
    }
    let mut rendered = BTreeMap::new();
    for (path, raw) in &template.files {
        if (!template.repo && !is_text(path))
            || (template.repo && !template.campos_en.contains(path))
        {
            continue;
        }
        let mut result = String::from_utf8(raw.clone()).map_err(|_| err("UTF8"))?;
        for (name, field) in &template.fields {
            if let Some(item) = &field.item {
                if result.contains(&format!("{{{{#{name}}}}}")) {
                    result = render_list(
                        &result,
                        name,
                        item,
                        obj.get(name).and_then(Value::as_array).unwrap(),
                        path,
                    )?;
                }
            } else if result.contains(&format!("{{{{{name}}}}}")) {
                result = replace_scalar(path, &result, name, obj[name].as_str().unwrap())?;
            }
        }
        result = result
            .replace("{{@abre}}", "{{")
            .replace("{{@cierra}}", "}}");
        if !template.repo {
            validate_output(&result, path, &template.permite_externos)?;
        }
        rendered.insert(path.clone(), result);
    }
    Ok(rendered)
}
fn render_list(
    source: &str,
    name: &str,
    fields: &BTreeMap<String, TemplateField>,
    values: &[Value],
    path: &str,
) -> Result<String, ContractError> {
    let open = format!("{{{{#{name}}}}}");
    let close = format!("{{{{/{}}}}}", name);
    let start = source.find(&open).ok_or_else(|| err("MARKERS"))?;
    let end = source[start + open.len()..]
        .find(&close)
        .map(|p| start + open.len() + p)
        .ok_or_else(|| err("MARKERS"))?;
    let body = &source[start + open.len()..end];
    // `{{@sep}}` splits the body: the text after it is emitted only between items.
    let (item_body, separator) = body.split_once("{{@sep}}").unwrap_or((body, ""));
    let mut joined = String::new();
    for (index, value) in values.iter().enumerate() {
        let mut row = item_body.to_string();
        for key in fields.keys() {
            row = replace_scalar(path, &row, key, value[key].as_str().unwrap())?;
        }
        joined.push_str(&row);
        if index + 1 < values.len() {
            joined.push_str(separator);
        }
    }
    Ok(format!(
        "{}{}{}",
        &source[..start],
        joined,
        &source[end + close.len()..]
    ))
}
fn escape_code_string(
    quote: Option<u8>,
    after: Option<u8>,
    text: &str,
) -> Result<String, ContractError> {
    if quote != after || !matches!(quote, Some(b'\"' | b'\'' | b'`')) {
        return Err(err("MARKERS_CONTEXT"));
    }
    Ok(match quote.unwrap() {
        b'\"' => {
            let json = serde_json::to_string(text).unwrap();
            json[1..json.len() - 1].replace("</script", "<\\/script")
        }
        b'\'' => text
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace("</script", "<\\/script"),
        b'`' => text
            .replace('\\', "\\\\")
            .replace('`', "\\`")
            .replace("${", "\\${"),
        _ => unreachable!(),
    })
}
fn replace_scalar(
    path: &str,
    source: &str,
    name: &str,
    text: &str,
) -> Result<String, ContractError> {
    let marker = format!("{{{{{name}}}}}");
    let mut out = String::new();
    let mut rest = source;
    while let Some(at) = rest.find(&marker) {
        out.push_str(&rest[..at]);
        let escaped = if is_code_string_file(path) {
            escape_code_string(
                out.as_bytes().last().copied(),
                rest.get(at + marker.len()..)
                    .and_then(|tail| tail.as_bytes().first())
                    .copied(),
                text,
            )?
        } else if path.ends_with(".html") || path.ends_with(".svg") {
            escape_html(text)
        } else {
            return Err(err("MARKERS_CONTEXT"));
        };
        out.push_str(&escaped);
        rest = &rest[at + marker.len()..];
    }
    out.push_str(rest);
    Ok(out)
}
fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Rust port of validarHtmlLibre: rejects executable HTML/CSS and unapproved tags/attributes.
pub fn validate_html(html: &str) -> Result<(), ContractError> {
    let lower = html.to_ascii_lowercase();
    for forbidden in [
        "<script",
        "<iframe",
        "<object",
        "<embed",
        "<svg",
        "<link",
        "javascript:",
        "vbscript:",
        "@import",
        "url(",
        "expression(",
        "-moz-binding",
        "behavior:",
    ] {
        if lower.contains(forbidden) {
            return Err(err("HTML_LOCK"));
        }
    }
    if lower.contains("<style")
        && (lower.contains("\\")
            || lower.contains('<')
                && lower.matches("<style").count() != lower.matches("</style").count())
    {
        return Err(err("HTML_LOCK"));
    }
    for tag in lower.split('<').skip(1) {
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c == '>' || c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        if name.starts_with('!') || name.is_empty() {
            continue;
        }
        if ![
            "a", "article", "button", "div", "footer", "form", "h1", "h2", "h3", "header", "input",
            "ul", "ol", "li", "img", "br", "label", "main", "nav", "p", "section", "span",
            "textarea", "html", "head", "body", "meta", "title", "style",
        ]
        .contains(&name)
        {
            return Err(err("HTML_LOCK"));
        }
        if tag.contains(" on") || tag.contains("onload") {
            return Err(err("HTML_LOCK"));
        }
    }
    Ok(())
}

/// Hueco de una plantilla tal como lo ve la interfaz: qué es, de dónde sale su valor y qué dato del proyecto necesita.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HuecoInfo {
    pub nombre: String,
    pub descripcion: String,
    /// `"proyecto"` (se rellena directo con un dato) o `"redactar"` (lo escribe el agente).
    pub origen: String,
    /// Ruta del dato del proyecto (p. ej. `empresa.nombre`) cuando el origen es `proyecto`.
    pub dato: Option<String>,
    pub opcional: bool,
}

/// Resumen de una plantilla para listarla sin renderizarla.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PlantillaInfo {
    pub nombre: String,
    pub descripcion: String,
    pub huecos: Vec<HuecoInfo>,
    /// Archivos que escribirá la plantilla en el repositorio (con el prefijo `salida`).
    pub archivos: Vec<String>,
    pub licencia: bool,
}

/// Describe los huecos de una plantilla (todos, directos y creativos) y los archivos que generará.
pub fn describir_plantilla(nombre: &str, template: &Template) -> PlantillaInfo {
    let huecos = template
        .fields
        .iter()
        .map(|(n, f)| {
            let dato = f
                .fuente
                .as_deref()
                .and_then(|s| s.strip_prefix("proyecto."))
                .map(str::to_string);
            HuecoInfo {
                nombre: n.clone(),
                descripcion: f.description.clone(),
                origen: if dato.is_some() { "proyecto" } else { "redactar" }.into(),
                dato,
                opcional: f.opcional,
            }
        })
        .collect();
    PlantillaInfo {
        nombre: nombre.into(),
        descripcion: template.descripcion.clone(),
        huecos,
        archivos: archivos_destino(template),
        licencia: template.license.is_some(),
    }
}

/// Rutas que la misión escribirá en el repositorio (prefijo `salida` incluido, sin `plantilla.json`).
pub fn archivos_destino(template: &Template) -> Vec<String> {
    template
        .files
        .keys()
        .filter(|p| p.as_str() != "plantilla.json")
        .map(|p| match &template.salida {
            Some(prefix) => format!("{prefix}/{p}"),
            None => p.clone(),
        })
        .collect()
}

/// Lista las plantillas `.zip` de una carpeta con sus huecos. Las que no cargan se omiten con su motivo en `errores`.
pub fn listar_plantillas_locales(
    dir: &std::path::Path,
) -> (Vec<PlantillaInfo>, Vec<(String, ContractError)>) {
    let mut ok = Vec::new();
    let mut errores = Vec::new();
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return (ok, errores);
    };
    let mut nombres: Vec<String> = entradas
        .flatten()
        .filter_map(|e| {
            let ruta = e.path();
            if ruta.extension()? != "zip" {
                return None;
            }
            Some(ruta.file_stem()?.to_str()?.to_string())
        })
        .collect();
    nombres.sort();
    for nombre in nombres {
        match cargar_plantilla_local(dir, &nombre) {
            Ok(t) => ok.push(describir_plantilla(&nombre, &t)),
            Err(e) => errores.push((nombre, e)),
        }
    }
    (ok, errores)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = out.len() as u32;
            let packed = data;
            out.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
            out.extend(crc32(data).to_le_bytes());
            out.extend((packed.len() as u32).to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out.extend(name.as_bytes());
            out.extend_from_slice(packed);
            central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
            central.extend(crc32(data).to_le_bytes());
            central.extend((packed.len() as u32).to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0; 8]);
            central.extend(0u32.to_le_bytes());
            central.extend(offset.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let cd = out.len() as u32;
        out.extend(&central);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(cd.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }
    fn template() -> Template {
        load_template_zip(&zip(&[
            (
                "index.html",
                b"<!doctype html><html><body><p>{{titulo}}</p></body></html>",
            ),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"descripcion":"title","max":5}}}"#,
            ),
        ]))
        .unwrap()
    }
    #[test]
    fn renders_and_escapes() {
        assert!(
            render_template(&template(), &serde_json::json!({"titulo":"<x>"}))
                .unwrap()
                .contains("&lt;x&gt;")
        );
    }
    #[test]
    fn rejects_bad_values_and_markers() {
        for v in [
            serde_json::json!({}),
            serde_json::json!({"titulo":"123456"}),
            serde_json::json!({"titulo":"ok","other":"x"}),
        ] {
            assert!(render_template(&template(), &v).is_err());
        }
        assert!(load_template_zip(&zip(&[
            ("index.html", b"<p>{{missing}}</p>"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":5}}}"#
            )
        ]))
        .is_err());
    }
    #[test]
    fn rejects_zip_slip_and_bomb() {
        assert!(
            load_template_zip(&zip(&[("../index.html", b"x"), ("plantilla.json", b"{}")])).is_err()
        );
        assert!(load_template_zip(&zip(&[
            ("index.html", &vec![b'x'; TEMPLATE_MAX_BYTES]),
            ("plantilla.json", b"{}")
        ]))
        .is_err());
    }
    #[test]
    fn accepts_800_template_files() {
        let mut names = Vec::new();
        let mut entries = vec![
            ("index.html", b"<p>{{titulo}}</p>".as_slice()),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":80}}}"#.as_slice(),
            ),
        ];
        for n in 0..798 {
            names.push(format!("assets/{n}.css"));
        }
        for name in &names {
            entries.push((name, b""));
        }
        assert_eq!(entries.len(), TEMPLATE_MAX_FILES);
        assert!(load_template_zip(&zip(&entries)).is_ok());
    }
    #[test]
    fn preserves_binary_files_and_omits_locks() {
        let image = [0, 0xff, 0x89, b'P', b'N', b'G'];
        let template = load_template_zip(&zip(&[
            ("index.html", b"<p>{{titulo}}</p>"),
            ("assets/logo.png", &image),
            ("node_modules/pkg/index.js", b"ignored"),
            ("package-lock.json", b"ignored"),
            ("pnpm-lock.yaml", b"ignored"),
            ("yarn.lock", b"ignored"),
            ("bun.lockb", b"ignored"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":80}}}"#,
            ),
        ]))
        .unwrap();
        let files =
            rendered_template_files(&template, &serde_json::json!({"titulo":"ok"})).unwrap();
        assert_eq!(files["assets/logo.png"], image);
        assert!(!files.keys().any(|name| ignored_name(name)));
    }
    #[test]
    fn renders_multi_file_lists_and_json() {
        let template = load_template_zip(&zip(&[
            ("site/index.html", b"<ul>{{#items}}<li>{{nombre}}</li>{{/items}}</ul>"),
            ("site/config.json", b"{\"title\":\"{{titulo}}\"}"),
            ("site/logo.svg", b"<svg/>"),
            ("plantilla.json", br#"{"version":1,"salida":"src/app","campos":{"titulo":{"max":80},"items":{"tipo":"lista","max_items":2,"item":{"nombre":{"max":80}}}}}"#),
        ])).unwrap();
        let files = rendered_template_files(
            &template,
            &serde_json::json!({"titulo":"</script> \"", "items":[{"nombre":"<uno>"}]}),
        )
        .unwrap();
        assert_eq!(template.salida.as_deref(), Some("src/app"));
        assert!(String::from_utf8_lossy(&files["site/index.html"]).contains("&lt;uno&gt;"));
        assert!(String::from_utf8_lossy(&files["site/config.json"]).contains("<\\/script>"));
    }
    #[test]
    fn rejects_list_keys_and_remote_resources() {
        let template = load_template_zip(&zip(&[
            ("index.html", b"{{#items}}<p>{{nombre}}</p>{{/items}}"),
            ("plantilla.json", br#"{"version":1,"campos":{"items":{"tipo":"lista","max_items":1,"item":{"nombre":{"max":80}}}}}"#),
        ])).unwrap();
        assert!(render_template(
            &template,
            &serde_json::json!({"items":[{"nombre":"a","extra":"b"}]})
        )
        .is_err());
        assert!(load_template_zip(&zip(&[
            (
                "index.html",
                b"<script src=\"https://bad\"></script><p>{{x}}</p>"
            ),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"x":{"max":80}}}"#
            )
        ]))
        .is_err());
    }
    #[test]
    fn repo_keeps_opaque_bytes_and_escapes_each_code_marker() {
        let opaque = b"export const view = <div style={{a:1}}>{{not_a_marker}}</div>;";
        let binary_ts = [0xff, b'{', b'{'];
        let template = load_template_zip(&zip(&[
            ("src/view.tsx", opaque),
            ("src/raw.ts", &binary_ts),
            (".gitignore", b".next\n"),
            ("src/config.ts", b"const a = '{{titulo}}'; const b = `{{titulo}}`;"),
            ("LICENSE", b"MIT"),
            ("plantilla.json", br#"{"version":1,"modo":"repo","campos_en":["src/config.ts"],"campos":{"titulo":{"max":80}}}"#),
        ])).unwrap();
        let files =
            rendered_template_files(&template, &serde_json::json!({"titulo":"a'\\${x}"})).unwrap();
        assert_eq!(files["src/view.tsx"], opaque);
        assert_eq!(files["src/raw.ts"], binary_ts);
        assert_eq!(files[".gitignore"], b".next\n");
        let config = String::from_utf8(files["src/config.ts"].clone()).unwrap();
        assert!(config.contains("a\\'\\\\"));
        assert!(config.contains("\\${x}"));
    }
    #[test]
    fn repo_rejects_missing_campos_en_file() {
        assert!(load_template_zip(&zip(&[
            ("LICENSE", b"MIT"),
            ("plantilla.json", br#"{"version":1,"modo":"repo","campos_en":["missing.ts"],"campos":{"x":{"max":2}}}"#),
        ])).is_err());
    }
    #[test]
    fn repo_renders_literal_brace_markers_without_rescanning_values() {
        let template = load_template_zip(&zip(&[
            (
                "src/messages/es.json",
                b"{count, plural, one {# a} other {# b{{@cierra}}",
            ),
            ("src/config.json", b"{\"texto\":\"{{texto}}\"}"),
            ("LICENSE", b"MIT"),
            (
                "plantilla.json",
                br#"{"version":1,"modo":"repo","campos_en":["src/messages/es.json","src/config.json"],"campos":{"texto":{"max":80}}}"#,
            ),
        ]))
        .unwrap();
        assert!(rendered_template_files(&template, &serde_json::json!({"texto":"{{x}}"})).is_err());
    }

    #[test]
    fn list_separator_is_emitted_only_between_items() {
        let template = load_template_zip(&zip(&[
            ("LICENSE", b"MIT"),
            (
                "seed.json",
                b"[\n{{#items}}  \"{{nombre}}\"{{@sep}},\n{{/items}}\n]",
            ),
            (
                "plantilla.json",
                br#"{"version":1,"modo":"repo","campos_en":["seed.json"],"campos":{"items":{"tipo":"lista","max_items":3,"item":{"nombre":{"max":9}}}}}"#,
            ),
        ]))
        .unwrap();
        let out = rendered_template_files(
            &template,
            &serde_json::json!({"items":[{"nombre":"a"},{"nombre":"b"},{"nombre":"c"}]}),
        )
        .unwrap();
        let text = String::from_utf8(out["seed.json"].clone()).unwrap();
        assert_eq!(text, "[\n  \"a\",\n  \"b\",\n  \"c\"\n]");
        assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
    }

    #[test]
    fn resuelve_directos_y_valida_redaccion() {
        let template = load_template_zip(&zip(&[
            ("index.html", b"<h1>{{empresa.nombre}}</h1><p>{{hero.titulo}}</p><span>{{contacto.telefono}}</span>"),
            ("plantilla.json", br#"{"version":1,"campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre","max":80},"contacto.telefono":{"fuente":"proyecto.contacto.telefono","max":80},"hero.titulo":{"fuente":"redactar","descripcion":"Titular","max":12}}}"#),
        ])).unwrap();
        let datos =
            serde_json::json!({"empresa":{"nombre":"<Acme>"},"contacto":{"telefono":"123"}});
        let values = resolver_valores(
            &template,
            &datos,
            &serde_json::json!({"hero.titulo":"Hola"}),
        )
        .unwrap();
        assert!(render_template(&template, &values)
            .unwrap()
            .contains("&lt;Acme&gt;"));
        assert!(!template_prompt(&template).contains("empresa.nombre"));
        for bad in [
            serde_json::json!({}),
            serde_json::json!({"hero.titulo":"x","extra":"y"}),
            serde_json::json!({"hero.titulo":"1234567890123"}),
            serde_json::json!({"hero.titulo":"{{x}}"}),
        ] {
            assert!(resolver_valores(&template, &datos, &bad).is_err());
        }
        let error = resolver_valores(
            &template,
            &serde_json::json!({}),
            &serde_json::json!({"hero.titulo":"Hola"}),
        )
        .unwrap_err();
        assert!(
            error.contains("proyecto.empresa.nombre")
                && error.contains("proyecto.contacto.telefono")
        );
    }

    #[test]
    fn rechaza_nombre_con_parent_dir() {
        assert!(cargar_plantilla_local(std::path::Path::new("/tmp"), "../crm").is_err());
    }

    fn crm_basico() -> Template {
        let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plantillas");
        cargar_plantilla_local(&ruta, "crm-basico").expect("crm-basico.zip carga")
    }

    #[test]
    fn crm_basico_real_se_rellena_solo_con_datos_del_proyecto() {
        let t = crm_basico();
        assert!(t.license.is_some());
        let info = describir_plantilla("crm-basico", &t);
        assert!(info.huecos.iter().all(|h| h.origen == "proyecto"));
        assert!(info.archivos.contains(&"src/crm/index.html".to_string()));
        assert!(info.archivos.iter().all(|a| a.starts_with("src/crm/")));
        let datos = serde_json::json!({
            "empresa": {"nombre": "Taller <Díaz> & Hijos", "rubro": "Mecánica"},
            "contacto": {"nombre": "Marta Díaz"}
        });
        let valores = resolver_valores(&t, &datos, &serde_json::json!({})).unwrap();
        let salida = rendered_template_files(&t, &valores).unwrap();
        let html = String::from_utf8(salida["index.html"].clone()).unwrap();
        assert!(html.contains("Taller &lt;Díaz&gt; &amp; Hijos"));
        assert!(!html.contains("{{"));
        let js = String::from_utf8(salida["datos.js"].clone()).unwrap();
        assert!(js.contains("rubro: \"Mecánica\"") && js.contains("diasSeguimiento: \"\""));
        assert!(salida.contains_key("LICENSE") && salida.contains_key("app.js"));
    }

    #[test]
    fn crm_basico_lista_todos_los_datos_faltantes() {
        let t = crm_basico();
        let e = resolver_valores(&t, &serde_json::json!({"empresa": {"nombre": "A"}}), &serde_json::json!({}))
            .unwrap_err();
        assert!(e.contains("proyecto.empresa.rubro") && e.contains("proyecto.contacto.nombre"), "{e}");
        assert!(!e.contains("correo"));
    }

    #[test]
    fn lista_plantillas_de_una_carpeta() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plantillas");
        let (ok, errores) = listar_plantillas_locales(&dir);
        assert!(errores.is_empty(), "{errores:?}");
        assert!(ok.iter().any(|p| p.nombre == "crm-basico" && !p.descripcion.is_empty()));
        assert!(listar_plantillas_locales(&dir.join("no-existe")).0.is_empty());
    }
}
