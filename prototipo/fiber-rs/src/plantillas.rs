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
mod zip;
pub use zip::load_template_zip;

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
mod render;
pub use render::{render_template, rendered_template_files, render_template_files, validate_html};

mod catalogo;
pub use catalogo::{HuecoInfo, PlantillaInfo, archivos_destino, describir_plantilla, listar_plantillas_locales};

#[cfg(test)]
#[path = "plantillas/tests.rs"]
mod tests;
