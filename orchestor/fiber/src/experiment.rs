use crate::contracts::{is_git_sha, sha256_hex};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use thiserror::Error;

pub const MUTATION_KINDS: &[&str] = &["prepend", "replace"];
pub const MUTATION_EXPECTATIONS: &[&str] = &["castor_guide", "castor_silent", "no_consult"];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct ExperimentError {
    pub code: String,
}

impl ExperimentError {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentMutation {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExperimentConfig {
    pub replay_commit: String,
    pub mutation_path: String,
    pub mutation_sha256: String,
    pub mutation: ExperimentMutation,
}

fn valid_mutation_name(name: &str) -> bool {
    let len = name.len();
    (1..=40).contains(&len)
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_mutation_file(file: &str) -> bool {
    if file.contains("..") {
        return false;
    }
    let rest = if let Some(r) = file.strip_prefix("src/") {
        r
    } else if let Some(r) = file.strip_prefix("tests/") {
        r
    } else {
        return false;
    };
    !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '/' | '-'))
}

pub fn parse_mutation(value: &Value) -> Result<ExperimentMutation, ExperimentError> {
    let allowed = [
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
    let Some(obj) = value.as_object() else {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID"));
    };
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(ExperimentError::new(format!(
                "EXPERIMENT_MUTATION_INVALID:{key}"
            )));
        }
    }

    let name = obj.get("name").and_then(Value::as_str).unwrap_or("");
    if !valid_mutation_name(name) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:name"));
    }

    let file = obj.get("file").and_then(Value::as_str).unwrap_or("");
    if !valid_mutation_file(file) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:file"));
    }

    let kind = obj.get("kind").and_then(Value::as_str).unwrap_or("");
    if !MUTATION_KINDS.contains(&kind) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:kind"));
    }

    let text = obj.get("text").and_then(Value::as_str).map(ToString::to_string);
    if kind == "prepend" && text.as_deref().unwrap_or("").is_empty() {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:text"));
    }

    let from = obj.get("from").and_then(Value::as_str).map(ToString::to_string);
    let to = obj.get("to").and_then(Value::as_str).map(ToString::to_string);
    if kind == "replace" && (from.as_deref().unwrap_or("").is_empty() || to.is_none()) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:from"));
    }

    let expect = obj.get("expect").and_then(Value::as_str).unwrap_or("");
    if !MUTATION_EXPECTATIONS.contains(&expect) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_INVALID:expect"));
    }

    Ok(ExperimentMutation {
        name: name.to_string(),
        description: obj
            .get("description")
            .and_then(Value::as_str)
            .map(ToString::to_string),
        file: file.to_string(),
        kind: kind.to_string(),
        text,
        from,
        to,
        expect: expect.to_string(),
        error: obj
            .get("error")
            .and_then(Value::as_str)
            .map(ToString::to_string),
    })
}

pub fn apply_mutation(
    mutation: &ExperimentMutation,
    text: &str,
) -> Result<String, ExperimentError> {
    if mutation.kind == "prepend" {
        let prefix = mutation.text.as_deref().unwrap_or("");
        return Ok(format!("{prefix}{text}"));
    }
    let from = mutation.from.as_deref().unwrap_or("");
    let to = mutation.to.as_deref().unwrap_or("");
    if from.is_empty() {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_NOT_APPLICABLE"));
    }
    let Some(at) = text.find(from) else {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_NOT_APPLICABLE"));
    };
    let next_start = at
        + text[at..]
            .chars()
            .next()
            .map(|c| c.len_utf8())
            .unwrap_or(1);
    if next_start <= text.len() && text[next_start..].contains(from) {
        return Err(ExperimentError::new("EXPERIMENT_MUTATION_NOT_APPLICABLE"));
    }
    Ok(format!(
        "{}{to}{}",
        &text[..at],
        &text[at + from.len()..]
    ))
}

pub fn experiment_from_env(
    env: &HashMap<String, String>,
) -> Result<Option<ExperimentConfig>, ExperimentError> {
    let replay = env
        .get("ORCHESTOR_EXPERIMENT_REPLAY")
        .map(String::as_str)
        .unwrap_or("");
    let path = env
        .get("ORCHESTOR_EXPERIMENT_MUTATION")
        .map(String::as_str)
        .unwrap_or("");

    if replay.is_empty() && path.is_empty() {
        return Ok(None);
    }
    if !is_git_sha(replay) {
        return Err(ExperimentError::new("ORCHESTOR_EXPERIMENT_REPLAY_INVALID"));
    }
    let path_ref = Path::new(path);
    if path.is_empty() || !path_ref.is_absolute() || !path_ref.exists() {
        return Err(ExperimentError::new(
            "ORCHESTOR_EXPERIMENT_MUTATION_INVALID",
        ));
    }
    let raw = std::fs::read_to_string(path_ref)
        .map_err(|_| ExperimentError::new("ORCHESTOR_EXPERIMENT_MUTATION_INVALID"))?;
    let parsed_json: Value = serde_json::from_str(&raw)
        .map_err(|_| ExperimentError::new("EXPERIMENT_MUTATION_INVALID"))?;
    let mutation = parse_mutation(&parsed_json)?;
    Ok(Some(ExperimentConfig {
        replay_commit: replay.to_string(),
        mutation_path: path.to_string(),
        mutation_sha256: sha256_hex(&raw),
        mutation,
    }))
}

pub fn experiment_from_process_env() -> Result<Option<ExperimentConfig>, ExperimentError> {
    let env: HashMap<String, String> = std::env::vars().collect();
    experiment_from_env(&env)
}

pub fn experiment_sha256(bytes: impl AsRef<[u8]>) -> String {
    sha256_hex(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn mutations_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../experiments/mutaciones-006")
    }

    #[test]
    fn experiments_are_off_by_default_and_need_both_a_40_hex_commit_and_an_absolute_mutation_file()
    {
        assert_eq!(experiment_from_env(&HashMap::new()).unwrap(), None);

        let err = experiment_from_env(&HashMap::from([(
            "ORCHESTOR_EXPERIMENT_REPLAY".to_string(),
            "abc".to_string(),
        )]))
        .unwrap_err();
        assert!(err.code.contains("REPLAY_INVALID"));

        let err = experiment_from_env(&HashMap::from([
            ("ORCHESTOR_EXPERIMENT_REPLAY".to_string(), "a".repeat(40)),
            (
                "ORCHESTOR_EXPERIMENT_MUTATION".to_string(),
                "relative.json".to_string(),
            ),
        ]))
        .unwrap_err();
        assert!(err.code.contains("MUTATION_INVALID"));

        let dir = TempDir::new().expect("tempdir");
        let file = dir.path().join("m.json");
        let content = std::fs::read_to_string(mutations_dir().join("dependencia-faltante.json"))
            .expect("read mutation");
        std::fs::write(&file, &content).expect("write temp mutation");

        let cfg = experiment_from_env(&HashMap::from([
            ("ORCHESTOR_EXPERIMENT_REPLAY".to_string(), "a".repeat(40)),
            (
                "ORCHESTOR_EXPERIMENT_MUTATION".to_string(),
                file.to_string_lossy().to_string(),
            ),
        ]))
        .expect("valid experiment")
        .expect("some config");

        assert_eq!(cfg.mutation.name, "dependencia-faltante");
        assert_eq!(cfg.mutation_sha256.len(), 64);
        assert!(cfg
            .mutation_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn mutations_are_closed_and_apply_exactly_once() {
        assert!(parse_mutation(&json!({
            "name": "x",
            "file": "../etc/passwd",
            "kind": "prepend",
            "text": "a",
            "expect": "no_consult"
        }))
        .unwrap_err()
        .code
        .contains("file"));

        assert!(parse_mutation(&json!({
            "name": "x",
            "file": "src/a.js",
            "kind": "delete",
            "expect": "no_consult"
        }))
        .unwrap_err()
        .code
        .contains("kind"));

        assert!(parse_mutation(&json!({
            "name": "x",
            "file": "src/a.js",
            "kind": "prepend",
            "text": "a",
            "expect": "maybe"
        }))
        .unwrap_err()
        .code
        .contains("expect"));

        assert!(parse_mutation(&json!({
            "name": "x",
            "file": "src/a.js",
            "kind": "prepend",
            "text": "a",
            "expect": "no_consult",
            "extra": 1
        }))
        .unwrap_err()
        .code
        .contains("extra"));

        let replace = parse_mutation(&json!({
            "name": "x",
            "file": "src/a.js",
            "kind": "replace",
            "from": "a + b",
            "to": "a - b",
            "expect": "no_consult"
        }))
        .expect("valid replace mutation");

        assert_eq!(
            apply_mutation(&replace, "return a + b;").unwrap(),
            "return a - b;"
        );
        assert!(apply_mutation(&replace, "a + b; a + b")
            .unwrap_err()
            .code
            .contains("NOT_APPLICABLE"));
        assert!(apply_mutation(&replace, "nothing")
            .unwrap_err()
            .code
            .contains("NOT_APPLICABLE"));

        let prepend = parse_mutation(&json!({
            "name": "y",
            "file": "src/a.js",
            "kind": "prepend",
            "text": "x;\n",
            "expect": "castor_guide"
        }))
        .expect("valid prepend mutation");
        assert_eq!(apply_mutation(&prepend, "y;").unwrap(), "x;\ny;");
    }

    #[test]
    fn the_five_mission_006_mutations_are_valid() {
        let dir = mutations_dir();
        let mut pairs: Vec<(String, String)> = std::fs::read_dir(&dir)
            .expect("readdir")
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    == Some("json")
            })
            .map(|e| {
                let raw = std::fs::read_to_string(e.path()).expect("read json");
                let val: Value = serde_json::from_str(&raw).expect("parse json");
                let m = parse_mutation(&val).expect("valid mutation");
                (m.name, m.expect)
            })
            .collect();
        pairs.sort();
        assert_eq!(
            pairs,
            vec![
                (
                    "api-node-inexistente".to_string(),
                    "castor_silent".to_string()
                ),
                (
                    "dependencia-faltante".to_string(),
                    "castor_guide".to_string()
                ),
                (
                    "export-inexistente".to_string(),
                    "castor_silent".to_string()
                ),
                ("logica-exit".to_string(), "no_consult".to_string()),
                ("require-en-esm".to_string(), "castor_guide".to_string()),
            ]
        );
    }
}
