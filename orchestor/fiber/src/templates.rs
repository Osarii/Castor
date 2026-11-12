use flate2::read::DeflateDecoder;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashSet};
use std::io::Read;

use crate::contracts::ContractError;

pub const TEMPLATE_MAX_BYTES: usize = 256 * 1024;
const ALLOWED_FILES: &[&str] = &["index.html", "plantilla.json"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateField {
    pub description: String,
    pub max: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub html: String,
    pub fields: BTreeMap<String, TemplateField>,
    pub license: Option<Vec<u8>>,
}

fn err(reason: &str) -> ContractError {
    ContractError::mission("MISSION_TEMPLATE_INVALID", Some(reason), None)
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
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains(':')
        && (ALLOWED_FILES.contains(&name) || name.starts_with("LICENSE"))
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
    if entries == 0 || entries > 3 || cd.checked_add(cd_size).filter(|&end| end <= eocd).is_none() {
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
        if !safe_name(name)
            || files.contains_key(name)
            || expanded > TEMPLATE_MAX_BYTES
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
        } else {
            let mut out = Vec::new();
            DeflateDecoder::new(data)
                .take((TEMPLATE_MAX_BYTES + 1) as u64)
                .read_to_end(&mut out)
                .map_err(|_| err("ZIP"))?;
            out
        };
        if raw.len() != expanded || crc32(&raw) != expected_crc {
            return Err(err("ZIP"));
        }
        total += raw.len();
        files.insert(name.to_string(), raw);
        pos = end;
    }
    let html = String::from_utf8(
        files
            .remove("index.html")
            .ok_or_else(|| err("ZIP_REQUIRED"))?,
    )
    .map_err(|_| err("UTF8"))?;
    let manifest: Value = serde_json::from_slice(
        &files
            .remove("plantilla.json")
            .ok_or_else(|| err("ZIP_REQUIRED"))?,
    )
    .map_err(|_| err("MANIFEST"))?;
    let fields = parse_fields(&manifest)?;
    let markers = markers(&html)?;
    if markers.len() != fields.len() || markers.iter().any(|field| !fields.contains_key(field)) {
        return Err(err("MARKERS"));
    }
    validate_html(&html.replace("{{", "xx"))?;
    Ok(Template {
        html,
        fields,
        license: files.into_values().next(),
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
        let max = v
            .get("max")
            .and_then(Value::as_u64)
            .filter(|v| (1..=2000).contains(v))
            .ok_or_else(|| err("MANIFEST"))? as usize;
        if !valid_field(name) {
            return Err(err("MANIFEST"));
        }
        fields.insert(
            name.clone(),
            TemplateField {
                description: v
                    .get("descripcion")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                max,
            },
        );
    }
    Ok(fields)
}
fn valid_field(name: &str) -> bool {
    let mut c = name.chars();
    matches!(c.next(), Some(x) if x.is_ascii_lowercase())
        && name.len() <= 32
        && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_')
}
fn markers(html: &str) -> Result<HashSet<String>, ContractError> {
    let mut found = HashSet::new();
    let mut rest = html;
    while let Some(start) = rest.find("{{") {
        let tail = &rest[start + 2..];
        let end = tail.find("}}").ok_or_else(|| err("MARKERS"))?;
        let name = tail[..end].trim();
        if !valid_field(name) {
            return Err(err("MARKERS"));
        }
        found.insert(name.to_string());
        rest = &tail[end + 2..];
    }
    if rest.contains("}}") {
        return Err(err("MARKERS"));
    }
    Ok(found)
}

pub fn template_prompt(template: &Template) -> String {
    let fields: Map<String, Value> = template
        .fields
        .iter()
        .map(|(name, field)| {
            (
                name.clone(),
                serde_json::json!({"descripcion": field.description, "max": field.max}),
            )
        })
        .collect();
    format!("Template fields (the only content contract): {}\nReply with one JSON object containing exactly these keys, all strings; no prose or Markdown.", Value::Object(fields))
}
pub fn render_template(template: &Template, values: &Value) -> Result<String, ContractError> {
    let obj = values.as_object().ok_or_else(|| err("VALUES"))?;
    if obj.len() != template.fields.len() || obj.keys().any(|k| !template.fields.contains_key(k)) {
        return Err(err("VALUES_KEYS"));
    }
    for (name, spec) in &template.fields {
        let text = obj
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| err("VALUES_TYPE"))?;
        if text.chars().count() > spec.max || text.chars().any(|c| c.is_control()) {
            return Err(err("VALUES_TEXT"));
        }
    }
    let mut result = template.html.clone();
    for name in template.fields.keys() {
        result = result.replace(
            &format!("{{{{{name}}}}}"),
            &escape_html(obj[name].as_str().unwrap()),
        );
    }
    if result.contains("{{") || result.contains("}}") {
        return Err(err("MARKERS"));
    }
    validate_html(&result)?;
    Ok(result)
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
            "label", "main", "nav", "p", "section", "span", "textarea", "html", "head", "body",
            "meta", "title", "style",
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

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::DeflateEncoder, Compression};
    use std::io::Write;
    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = out.len() as u32;
            let mut e = DeflateEncoder::new(Vec::new(), Compression::default());
            e.write_all(data).unwrap();
            let packed = e.finish().unwrap();
            out.extend(b"PK\x03\x04\x14\0\0\0\x08\0\0\0\0\0");
            out.extend(crc32(data).to_le_bytes());
            out.extend((packed.len() as u32).to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out.extend(name.as_bytes());
            out.extend(&packed);
            central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\x08\0\0\0\0\0");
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
}
