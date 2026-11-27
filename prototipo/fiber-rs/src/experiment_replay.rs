//! Experimentos medidos de reparación por replay (port de `server/experiment-replay.mjs`).
//! Opt-in, desactivado por defecto; nunca sustituye una verificación de producción.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contracts::sha256_hex;
use crate::safe_git::es_sha_git;

pub const MUTATION_KINDS: &[&str] = &["prepend", "replace"];
pub const MUTATION_EXPECTATIONS: &[&str] = &["castor_guide", "castor_silent", "no_consult"];
const ALLOWED_KEYS: &[&str] = &[
    "name",
    "description",
    "file",
    "kind",
    "text",
    "from",
    "to",
    "expect",
    "error",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MutacionExperimento {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub file: String,
    pub kind: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    pub expect: String,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigExperimento {
    pub replay_commit: String,
    pub mutation_path: String,
    pub mutation_sha256: String,
    pub mutation: MutacionExperimento,
}

pub fn parse_mutation(valor: &Value) -> Result<MutacionExperimento, String> {
    let obj = valor
        .as_object()
        .ok_or_else(|| "EXPERIMENT_MUTATION_INVALID".to_string())?;
    let permitidas: BTreeSet<&str> = ALLOWED_KEYS.iter().copied().collect();
    for k in obj.keys() {
        if !permitidas.contains(k.as_str()) {
            return Err(format!("EXPERIMENT_MUTATION_INVALID:{k}"));
        }
    }
    let m: MutacionExperimento =
        serde_json::from_value(valor.clone()).map_err(|_| "EXPERIMENT_MUTATION_INVALID".to_string())?;

    let nombre_ok = !m.name.is_empty()
        && m.name.len() <= 40
        && m.name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !nombre_ok {
        return Err("EXPERIMENT_MUTATION_INVALID:name".into());
    }
    let archivo_ok = (m.file.starts_with("src/") || m.file.starts_with("tests/"))
        && !m.file.contains("..")
        && m.file.len() > 4;
    if !archivo_ok {
        return Err("EXPERIMENT_MUTATION_INVALID:file".into());
    }
    if !MUTATION_KINDS.contains(&m.kind.as_str()) {
        return Err("EXPERIMENT_MUTATION_INVALID:kind".into());
    }
    if m.kind == "prepend" && m.text.as_deref().unwrap_or("").is_empty() {
        return Err("EXPERIMENT_MUTATION_INVALID:text".into());
    }
    if m.kind == "replace"
        && (m.from.as_deref().unwrap_or("").is_empty() || m.to.is_none())
    {
        return Err("EXPERIMENT_MUTATION_INVALID:from".into());
    }
    if !MUTATION_EXPECTATIONS.contains(&m.expect.as_str()) {
        return Err("EXPERIMENT_MUTATION_INVALID:expect".into());
    }
    Ok(m)
}

/// Aplica una mutación al texto del archivo; rechaza `replace` si no coincide exactamente una vez.
pub fn apply_mutation(mutation: &MutacionExperimento, text: &str) -> Result<String, String> {
    if mutation.kind == "prepend" {
        return Ok(format!("{}{}", mutation.text.as_deref().unwrap_or(""), text));
    }
    let from = mutation.from.as_deref().unwrap_or("");
    let to = mutation.to.as_deref().unwrap_or("");
    let pos = text
        .find(from)
        .ok_or_else(|| "EXPERIMENT_MUTATION_NOT_APPLICABLE".to_string())?;
    if text[pos + 1..].contains(from) {
        return Err("EXPERIMENT_MUTATION_NOT_APPLICABLE".into());
    }
    Ok(format!("{}{}{}", &text[..pos], to, &text[pos + from.len()..]))
}


#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parsea_y_aplica_mutacion_prepend_y_replace_exacto() {
        let m_rep = parse_mutation(&json!({
            "name": "export-roto",
            "file": "src/modulo.js",
            "kind": "replace",
            "from": "export function ok()",
            "to": "export function mal()",
            "expect": "castor_guide"
        }))
        .unwrap();

        assert_eq!(
            apply_mutation(&m_rep, "export function ok() { return 1; }").unwrap(),
            "export function mal() { return 1; }"
        );
        // Rechaza si aparece dos veces
        assert!(apply_mutation(&m_rep, "export function ok() export function ok()").is_err());

        let m_pre = parse_mutation(&json!({
            "name": "req-esm",
            "file": "src/modulo.js",
            "kind": "prepend",
            "text": "const x = require('fs');\n",
            "expect": "castor_guide"
        }))
        .unwrap();
        assert!(apply_mutation(&m_pre, "export const a = 1;").unwrap().starts_with("const x = require"));
    }
}
