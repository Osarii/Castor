use crate::contracts::{safe_path, sha256_hex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::platform::{path_is_executable, set_private_permissions};

#[cfg(unix)]
pub const AGY_DEFAULT_CLI_PATH: &str = "/Users/osariii/.antigravity/antigravity/bin/agy";
#[cfg(windows)]
pub const AGY_DEFAULT_CLI_PATH: &str = "agy.exe";

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ProviderError {
    #[error("{code}: {message}")]
    Provider { code: String, message: String },
}

impl ProviderError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self::Provider {
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Provider { code, .. } => code.as_str(),
        }
    }
}

// ============================================================================
// Binary Resolution & Agy Binary Pinning (`server/agy-provider.mjs`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedBinary {
    pub provider: String,
    pub available: bool,
    pub path: Option<String>,
    pub sha256: Option<String>,
}

pub fn file_sha256(file_path: &Path) -> Option<String> {
    let bytes = fs::read(file_path).ok()?;
    Some(sha256_hex(&bytes))
}

pub fn is_executable_file(file_path: &Path) -> bool {
    path_is_executable(file_path)
}

pub fn resolve_executable(
    name: &str,
    explicit_path: Option<&Path>,
    search_dirs: &[PathBuf],
) -> ResolvedBinary {
    if let Some(exp) = explicit_path {
        if is_executable_file(exp) {
            return ResolvedBinary {
                provider: name.to_string(),
                available: true,
                path: Some(exp.to_string_lossy().to_string()),
                sha256: file_sha256(exp),
            };
        }
        return ResolvedBinary {
            provider: name.to_string(),
            available: false,
            path: None,
            sha256: None,
        };
    }

    let mut dirs: Vec<PathBuf> = search_dirs.to_vec();
    if let Some(path_env) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_env));
    }
    if cfg!(unix) {
        for fallback in ["/opt/local/bin", "/usr/local/bin", "/usr/bin", "/bin"] {
            dirs.push(PathBuf::from(fallback));
        }
    }

    for dir in dirs {
        let candidate = dir.join(name);
        if is_executable_file(&candidate) {
            return ResolvedBinary {
                provider: name.to_string(),
                available: true,
                path: Some(candidate.to_string_lossy().to_string()),
                sha256: file_sha256(&candidate),
            };
        }
        #[cfg(windows)]
        if candidate.extension().is_none() {
            let path_ext =
                std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
            for extension in path_ext.split(';').filter(|value| !value.is_empty()) {
                let with_extension = dir.join(format!("{name}{extension}"));
                if is_executable_file(&with_extension) {
                    return ResolvedBinary {
                        provider: name.to_string(),
                        available: true,
                        path: Some(with_extension.to_string_lossy().to_string()),
                        sha256: file_sha256(&with_extension),
                    };
                }
            }
        }
    }

    ResolvedBinary {
        provider: name.to_string(),
        available: false,
        path: None,
        sha256: None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifiedBinary {
    pub path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedBinary {
    pub source_path: PathBuf,
    pub pinned_path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
}

pub fn verify_agy_binary(
    binary_path: &Path,
    expected_sha256: Option<&str>,
) -> Result<VerifiedBinary, ProviderError> {
    if binary_path.as_os_str().is_empty() {
        return Err(ProviderError::new(
            "AGY_BINARY_INVALID",
            "binaryPath is required",
        ));
    }
    let st = fs::metadata(binary_path).map_err(|_| {
        ProviderError::new(
            "AGY_BINARY_MISSING",
            format!("Agy binary not found at {}", binary_path.display()),
        )
    })?;
    if !st.is_file() {
        return Err(ProviderError::new(
            "AGY_BINARY_NOT_FILE",
            format!(
                "Agy binary is not a regular file: {}",
                binary_path.display()
            ),
        ));
    }
    let bytes = fs::read(binary_path).map_err(|e| {
        ProviderError::new(
            "AGY_BINARY_MISSING",
            format!("Cannot read Agy binary {}: {}", binary_path.display(), e),
        )
    })?;
    let sha256 = sha256_hex(&bytes);
    if let Some(exp) = expected_sha256 {
        if !exp.is_empty() && sha256 != exp.to_lowercase() {
            return Err(ProviderError::new(
                "AGY_BINARY_HASH_MISMATCH",
                format!(
                    "Agy binary sha256 mismatch: expected {}, got {}",
                    exp, sha256
                ),
            ));
        }
    }
    Ok(VerifiedBinary {
        path: binary_path.to_path_buf(),
        sha256,
        size_bytes: st.len(),
    })
}

/// Copy and pin the verified `agy` binary into an engine-owned private directory (`0500`)
/// and verify its SHA-256 after copying (`server/agy-provider.mjs`).
pub fn pin_agy_binary(source_path: &Path, dest_dir: &Path) -> Result<PinnedBinary, ProviderError> {
    let verified = verify_agy_binary(source_path, None)?;
    fs::create_dir_all(dest_dir).map_err(|e| {
        ProviderError::new(
            "AGY_PIN_DIR_ERROR",
            format!("Failed to create pin dir {}: {}", dest_dir.display(), e),
        )
    })?;
    let _ = set_private_permissions(dest_dir, true);

    let pid = std::process::id();
    let pinned_path = dest_dir.join(format!("agy-{}-{}", &verified.sha256[..16], pid));
    let tmp_path = PathBuf::from(format!("{}.tmp-{}", pinned_path.display(), pid));

    fs::copy(source_path, &tmp_path).map_err(|e| {
        ProviderError::new(
            "AGY_PIN_COPY_ERROR",
            format!("Failed to copy agy binary: {}", e),
        )
    })?;
    let _ = set_private_permissions(&tmp_path, false);
    fs::rename(&tmp_path, &pinned_path).map_err(|e| {
        ProviderError::new(
            "AGY_PIN_RENAME_ERROR",
            format!("Failed to rename pinned agy binary: {}", e),
        )
    })?;
    let _ = set_private_permissions(dest_dir, true);

    let recheck = verify_agy_binary(&pinned_path, Some(&verified.sha256)).map_err(|_| {
        ProviderError::new(
            "AGY_PIN_HASH_MISMATCH",
            "Pinned agy binary failed post-copy hash verification",
        )
    })?;

    Ok(PinnedBinary {
        source_path: verified.path,
        pinned_path,
        sha256: recheck.sha256,
        size_bytes: recheck.size_bytes,
    })
}

// ============================================================================
// CLI Argument Builders (Section 5 of Specification)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeReadOnlyArgsOptions {
    pub schema_json: String,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub max_budget_usd: Option<String>,
    pub prompt: String,
}

pub fn build_claude_read_only_argv(opts: &ClaudeReadOnlyArgsOptions) -> Vec<String> {
    let mut args = vec![
        "-p".to_string(),
        "--output-format".to_string(),
        "json".to_string(),
        "--json-schema".to_string(),
        opts.schema_json.clone(),
        "--permission-mode".to_string(),
        "plan".to_string(),
        "--tools".to_string(),
        "Read,Grep,Glob".to_string(),
        "--no-session-persistence".to_string(),
        "--disable-slash-commands".to_string(),
        "--setting-sources".to_string(),
        "local".to_string(),
    ];
    if let Some(m) = opts.model.as_ref().filter(|s| !s.is_empty()) {
        args.push("--model".to_string());
        args.push(m.clone());
    }
    if let Some(e) = opts.effort.as_ref().filter(|s| !s.is_empty()) {
        args.push("--effort".to_string());
        args.push(e.clone());
    }
    if let Some(b) = opts.max_budget_usd.as_ref().filter(|s| !s.is_empty()) {
        args.push("--max-budget-usd".to_string());
        args.push(b.clone());
    }
    args.push("--".to_string());
    args.push(opts.prompt.clone());
    args
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeImplementerArgsOptions {
    pub model: Option<String>,
    pub effort: Option<String>,
    pub max_budget_usd: Option<String>,
    pub prompt: String,
}

pub fn build_claude_implementer_argv(opts: &ClaudeImplementerArgsOptions) -> Vec<String> {
    let mut args = vec![
        "-p".to_string(),
        "--output-format".to_string(),
        "json".to_string(),
        "--permission-mode".to_string(),
        "acceptEdits".to_string(),
        "--allowedTools".to_string(),
        "Read,Edit,Write,Grep,Glob".to_string(),
        "--disallowedTools".to_string(),
        "Bash".to_string(),
        "--no-session-persistence".to_string(),
        "--disable-slash-commands".to_string(),
        "--setting-sources".to_string(),
        "local".to_string(),
    ];
    if let Some(m) = opts.model.as_ref().filter(|s| !s.is_empty()) {
        args.push("--model".to_string());
        args.push(m.clone());
    }
    if let Some(e) = opts.effort.as_ref().filter(|s| !s.is_empty()) {
        args.push("--effort".to_string());
        args.push(e.clone());
    }
    if let Some(b) = opts.max_budget_usd.as_ref().filter(|s| !s.is_empty()) {
        args.push("--max-budget-usd".to_string());
        args.push(b.clone());
    }
    args.push("--".to_string());
    args.push(opts.prompt.clone());
    args
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexImplementerArgsOptions {
    pub worktree_path: PathBuf,
    pub model: Option<String>,
    pub reasoning_effort: Option<String>,
    pub prompt: String,
}

pub fn build_codex_implementer_argv(opts: &CodexImplementerArgsOptions) -> Vec<String> {
    let mut args = vec![
        "exec".to_string(),
        "--cd".to_string(),
        opts.worktree_path.to_string_lossy().to_string(),
        "--sandbox".to_string(),
        "workspace-write".to_string(),
        "--ephemeral".to_string(),
        "--json".to_string(),
        "-c".to_string(),
        "features.multi_agent=false".to_string(),
        "-c".to_string(),
        "persist_extended_history=false".to_string(),
    ];
    if let Some(m) = opts.model.as_ref().filter(|s| !s.is_empty()) {
        args.push("--model".to_string());
        args.push(m.clone());
    }
    if let Some(e) = opts.reasoning_effort.as_ref().filter(|s| !s.is_empty()) {
        args.push("-c".to_string());
        args.push(format!("model_reasoning_effort=\"{}\"", e));
    }
    args.push("--".to_string());
    args.push(opts.prompt.clone());
    args
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgyArgsOptions {
    pub prompt: String,
    pub worktree_path: PathBuf,
    pub mode: Option<String>,
    pub model: Option<String>,
    pub output_format: Option<String>,
}

pub fn build_agy_argv(opts: &AgyArgsOptions) -> Result<Vec<String>, ProviderError> {
    if opts.prompt.trim().is_empty() {
        return Err(ProviderError::new(
            "AGY_INVALID_PROMPT",
            "prompt must be a non-empty string",
        ));
    }
    if opts.prompt.starts_with('-') {
        return Err(ProviderError::new(
            "AGY_PROMPT_FLAG_INJECTION",
            "prompt must not start with '-' (flag injection defense)",
        ));
    }
    if opts.worktree_path.as_os_str().is_empty() {
        return Err(ProviderError::new(
            "AGY_MISSING_WORKTREE",
            "worktreePath is required",
        ));
    }
    let mode = opts.mode.as_deref().unwrap_or("agent");
    let output_format = opts.output_format.as_deref().unwrap_or("stream-json");

    let mut args = vec![
        "chat".to_string(),
        "--print".to_string(),
        "--quiet".to_string(),
        "--mode".to_string(),
        mode.to_string(),
        "--output-format".to_string(),
        output_format.to_string(),
    ];
    if let Some(m) = opts.model.as_ref().filter(|s| !s.trim().is_empty()) {
        args.push("--model".to_string());
        args.push(m.trim().to_string());
    }
    args.push("--workspace".to_string());
    args.push(opts.worktree_path.to_string_lossy().to_string());
    args.push(opts.prompt.clone());
    Ok(args)
}

// ============================================================================
// Agy NDJSON Stream Parser (`server/agy-provider.mjs`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgyStreamSummary {
    pub session_id: Option<String>,
    pub status: Option<String>,
    pub steps_count: usize,
    pub malformed_count: usize,
    pub init: Option<Value>,
    pub result: Option<Value>,
    pub events: Vec<Value>,
    pub errors: Vec<Value>,
}

pub type AgyStateCallback = Box<dyn FnMut(Value) + Send>;

pub struct AgyStreamParser {
    buffer: String,
    events: Vec<Value>,
    errors: Vec<Value>,
    init: Option<Value>,
    result: Option<Value>,
    steps_count: usize,
    session_id: Option<String>,
    status: Option<String>,
    on_state: Option<AgyStateCallback>,
}

impl Default for AgyStreamParser {
    fn default() -> Self {
        Self::new(None)
    }
}

impl AgyStreamParser {
    pub fn new(on_state: Option<AgyStateCallback>) -> Self {
        Self {
            buffer: String::new(),
            events: Vec::new(),
            errors: Vec::new(),
            init: None,
            result: None,
            steps_count: 0,
            session_id: None,
            status: None,
            on_state,
        }
    }

    fn emit_state(&mut self, value: Value) {
        if let Some(cb) = &mut self.on_state {
            cb(value);
        }
    }

    fn consume_line(&mut self, raw_line: &str) {
        let line = raw_line.trim();
        if line.is_empty() {
            return;
        }
        let parsed: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => {
                let sample: String = line.chars().take(240).collect();
                self.errors.push(json!({
                    "kind": "malformed_json",
                    "sample": sample
                }));
                return;
            }
        };

        let Some(obj) = parsed.as_object() else {
            let sample: String = line.chars().take(240).collect();
            self.errors.push(json!({
                "kind": "non_object_event",
                "sample": sample
            }));
            return;
        };

        let event_type = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        self.events.push(parsed.clone());

        match event_type {
            "init" => {
                self.init = Some(parsed.clone());
                if let Some(sid) = obj
                    .get("session_id")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    self.session_id = Some(sid.to_string());
                }
                self.status = Some("initialized".to_string());
                let sid = self.session_id.clone();
                let ts = obj.get("timestamp").cloned().unwrap_or(Value::Null);
                self.emit_state(json!({
                    "phase": "init",
                    "session_id": sid,
                    "timestamp": ts,
                }));
            }
            "step_update" => {
                self.steps_count += 1;
                if let Some(st) = obj
                    .get("status")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    self.status = Some(st.to_string());
                } else {
                    self.status = Some("running".to_string());
                }
                let sid = self.session_id.clone();
                let st = self.status.clone();
                let sc = self.steps_count;
                let step_val = obj.get("step").cloned().unwrap_or(Value::Null);
                let ts = obj.get("timestamp").cloned().unwrap_or(Value::Null);
                self.emit_state(json!({
                    "phase": "step_update",
                    "session_id": sid,
                    "status": st,
                    "steps_count": sc,
                    "step": step_val,
                    "timestamp": ts,
                }));
            }
            "result" => {
                self.result = Some(parsed.clone());
                if let Some(st) = obj
                    .get("status")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                {
                    self.status = Some(st.to_string());
                } else {
                    self.status = Some("completed".to_string());
                }
                let sid = self.session_id.clone();
                let st = self.status.clone();
                let sc = self.steps_count;
                let dur = obj.get("duration_ms").cloned().unwrap_or(Value::Null);
                let ts = obj.get("timestamp").cloned().unwrap_or(Value::Null);
                self.emit_state(json!({
                    "phase": "result",
                    "session_id": sid,
                    "status": st,
                    "steps_count": sc,
                    "duration_ms": dur,
                    "timestamp": ts,
                }));
            }
            other => {
                self.errors.push(json!({
                    "kind": "unknown_event_type",
                    "type": if other.is_empty() { Value::Null } else { Value::String(other.to_string()) }
                }));
            }
        }
    }

    pub fn push(&mut self, chunk: &str) {
        self.buffer.push_str(chunk);
        while let Some(idx) = self.buffer.find('\n') {
            let line = self.buffer[..idx].to_string();
            self.buffer = self.buffer[idx + 1..].to_string();
            self.consume_line(&line);
        }
    }

    pub fn end(&mut self) -> AgyStreamSummary {
        if !self.buffer.trim().is_empty() {
            let remaining = std::mem::take(&mut self.buffer);
            self.consume_line(&remaining);
        } else {
            self.buffer.clear();
        }
        self.summary()
    }

    pub fn summary(&self) -> AgyStreamSummary {
        AgyStreamSummary {
            session_id: self.session_id.clone(),
            status: self.status.clone(),
            steps_count: self.steps_count,
            malformed_count: self.errors.len(),
            init: self.init.clone(),
            result: self.result.clone(),
            events: self.events.clone(),
            errors: self.errors.clone(),
        }
    }
}

// ============================================================================
// Output & Usage Parsers (`server/live-runner.mjs`)
// ============================================================================

/// Extract the final text or structured output JSON from Claude CLI `--output-format json`.
pub fn claude_final_text(stdout: &str) -> String {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
        if let Some(obj) = parsed.as_object() {
            if let Some(so) = obj.get("structured_output") {
                if so.is_object() {
                    if let Ok(s) = serde_json::to_string(so) {
                        return s;
                    }
                }
            }
            if let Some(res_str) = obj.get("result").and_then(|v| v.as_str()) {
                return res_str.to_string();
            }
            if let Some(arr) = obj.get("content").and_then(|v| v.as_array()) {
                let text: String = arr
                    .iter()
                    .filter_map(|item| item.get("text").and_then(|t| t.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n");
                if !text.is_empty() {
                    return text;
                }
            }
        }
    }

    let lines: Vec<&str> = trimmed
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    for line in lines.into_iter().rev() {
        if let Ok(item) = serde_json::from_str::<Value>(line) {
            if let Some(obj) = item.as_object() {
                if let Some(so) = obj.get("structured_output") {
                    if so.is_object() {
                        if let Ok(s) = serde_json::to_string(so) {
                            return s;
                        }
                    }
                }
                if let Some(res_str) = obj.get("result").and_then(|v| v.as_str()) {
                    return res_str.to_string();
                }
            }
        }
    }

    trimmed.to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProviderUsage {
    pub provider: String,
    pub source: String,
    pub input_tokens: Option<u64>,
    pub cached_input_tokens: Option<u64>,
    pub cache_creation_input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub total_cost_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_usage: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turns: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_duration_ms: Option<u64>,
}

fn value_as_u64(v: Option<&Value>) -> Option<u64> {
    v.and_then(|val| val.as_u64())
}

fn value_as_f64(v: Option<&Value>) -> Option<f64> {
    v.and_then(|val| val.as_f64())
}

/// Extract token and cost usage from provider JSON output (`claude`, `codex`, `agy`).
pub fn provider_usage(
    provider: &str,
    stdout: &str,
    agy_events: Option<&AgyStreamSummary>,
) -> Option<ProviderUsage> {
    let text = stdout.trim();
    if provider == "claude" {
        if text.is_empty() {
            return None;
        }
        let mut records = Vec::new();
        if let Ok(parsed) = serde_json::from_str::<Value>(text) {
            records.push(parsed);
        } else {
            for line in text.lines().rev() {
                let l = line.trim();
                if l.is_empty() {
                    continue;
                }
                if let Ok(parsed) = serde_json::from_str::<Value>(l) {
                    records.push(parsed);
                }
            }
        }
        let record = records.into_iter().find(|r| {
            r.as_object()
                .map(|o| {
                    o.get("usage").map(|u| u.is_object()).unwrap_or(false)
                        || o.get("total_cost_usd")
                            .map(|c| c.is_number())
                            .unwrap_or(false)
                })
                .unwrap_or(false)
        })?;
        let obj = record.as_object()?;
        let u = obj.get("usage").and_then(|v| v.as_object());
        let model_usage = obj.get("modelUsage").filter(|v| v.is_object()).cloned();
        return Some(ProviderUsage {
            provider: "claude".to_string(),
            source: "provider_json".to_string(),
            input_tokens: value_as_u64(u.and_then(|m| m.get("input_tokens"))),
            cached_input_tokens: value_as_u64(u.and_then(|m| m.get("cache_read_input_tokens"))),
            cache_creation_input_tokens: value_as_u64(
                u.and_then(|m| m.get("cache_creation_input_tokens")),
            ),
            output_tokens: value_as_u64(u.and_then(|m| m.get("output_tokens"))),
            total_cost_usd: value_as_f64(obj.get("total_cost_usd")),
            model_usage,
            turns: None,
            session_id: None,
            total_duration_ms: None,
        });
    }

    if provider == "codex" {
        if text.is_empty() {
            return None;
        }
        let mut input_tokens = 0u64;
        let mut cached_input_tokens = 0u64;
        let mut output_tokens = 0u64;
        let mut turns = 0u64;
        for line in text.lines() {
            let l = line.trim();
            if l.is_empty() {
                continue;
            }
            if let Ok(event) = serde_json::from_str::<Value>(l) {
                if event.get("type").and_then(|v| v.as_str()) == Some("turn.completed") {
                    if let Some(u) = event.get("usage").and_then(|v| v.as_object()) {
                        turns += 1;
                        input_tokens += value_as_u64(u.get("input_tokens")).unwrap_or(0);
                        cached_input_tokens +=
                            value_as_u64(u.get("cached_input_tokens")).unwrap_or(0);
                        output_tokens += value_as_u64(u.get("output_tokens")).unwrap_or(0);
                    }
                }
            }
        }
        if turns == 0 {
            return None;
        }
        return Some(ProviderUsage {
            provider: "codex".to_string(),
            source: "provider_json".to_string(),
            input_tokens: Some(input_tokens),
            cached_input_tokens: Some(cached_input_tokens),
            cache_creation_input_tokens: None,
            output_tokens: Some(output_tokens),
            total_cost_usd: None,
            model_usage: None,
            turns: Some(turns),
            session_id: None,
            total_duration_ms: None,
        });
    }

    if provider == "agy" {
        let mut events: Vec<Value> = agy_events.map(|s| s.events.clone()).unwrap_or_default();
        if events.is_empty() && !text.is_empty() {
            for line in text.lines() {
                if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                    events.push(v);
                }
            }
        }
        let result_ev = events
            .iter()
            .rev()
            .find(|e| e.get("type").and_then(|t| t.as_str()) == Some("result"))
            .or_else(|| agy_events.and_then(|s| s.result.as_ref()));
        let init_ev = agy_events.and_then(|s| s.init.as_ref()).or_else(|| {
            events
                .iter()
                .find(|e| e.get("type").and_then(|t| t.as_str()) == Some("init"))
        });
        let session_id = init_ev
            .and_then(|e| e.get("session_id"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .or_else(|| agy_events.and_then(|s| s.session_id.clone()));
        let total_duration_ms = result_ev.and_then(|r| value_as_u64(r.get("total_duration_ms")));

        if let Some(u) = result_ev
            .and_then(|r| r.get("usage"))
            .and_then(|v| v.as_object())
        {
            return Some(ProviderUsage {
                provider: "agy".to_string(),
                source: "provider_json".to_string(),
                input_tokens: value_as_u64(
                    u.get("input_tokens").or_else(|| u.get("prompt_tokens")),
                ),
                cached_input_tokens: value_as_u64(u.get("cached_input_tokens")),
                cache_creation_input_tokens: None,
                output_tokens: value_as_u64(
                    u.get("output_tokens")
                        .or_else(|| u.get("candidates_token_count"))
                        .or_else(|| u.get("completion_tokens")),
                ),
                total_cost_usd: value_as_f64(u.get("total_cost_usd")),
                model_usage: None,
                turns: None,
                session_id,
                total_duration_ms,
            });
        }

        return Some(ProviderUsage {
            provider: "agy".to_string(),
            source: "unavailable".to_string(),
            input_tokens: None,
            cached_input_tokens: None,
            cache_creation_input_tokens: None,
            output_tokens: None,
            total_cost_usd: None,
            model_usage: None,
            turns: None,
            session_id,
            total_duration_ms,
        });
    }

    None
}

// ============================================================================
// Diagnostic Sanitization (`server/agy-provider.mjs`)
// ============================================================================

fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

fn redact_prefix(text: &str, prefix: &str, min_tail_len: usize, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(prefix) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + prefix.len()..];
        let tail_len: usize = after
            .chars()
            .take_while(|&c| is_token_char(c))
            .map(|c| c.len_utf8())
            .sum();
        if tail_len >= min_tail_len {
            out.push_str(replacement);
            rest = &after[tail_len..];
        } else {
            out.push_str(prefix);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Truncate diagnostic text to 4000 characters and redact known secret/token patterns.
pub fn diagnostic_text(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let clipped: String = value.chars().take(4000).collect();
    let s = redact_prefix(&clipped, "sk-ant-", 8, "sk-ant-[REDACTED]");
    let s = {
        // Avoid double-replacing sk-ant-[REDACTED]
        let placeholder = "\x00SK_ANT_REDACTED\x00";
        let temp = s.replace("sk-ant-[REDACTED]", placeholder);
        let temp = redact_prefix(&temp, "sk-", 12, "sk-[REDACTED]");
        temp.replace(placeholder, "sk-ant-[REDACTED]")
    };
    let s = redact_prefix(&s, "AIza", 12, "AIza[REDACTED]");
    for gh_prefix in ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"] {
        if s.contains(gh_prefix) {
            let replaced = redact_prefix(&s, gh_prefix, 12, "gh_[REDACTED]");
            return redact_key_values(&replaced);
        }
    }
    redact_key_values(&s)
}

fn redact_key_values(input: &str) -> String {
    // Redact ya29.<token>
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("ya29.") {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 5..];
        let tail_len: usize = after
            .chars()
            .take_while(|&c| is_token_char(c) || c == '.')
            .map(|c| c.len_utf8())
            .sum();
        if tail_len >= 1 {
            out.push_str("ya29.[REDACTED]");
            rest = &after[tail_len..];
        } else {
            out.push_str("ya29.");
            rest = after;
        }
    }
    out.push_str(rest);

    // Redact Bearer <token>
    for bearer in ["Bearer ", "bearer ", "BEARER "] {
        let mut next_out = String::with_capacity(out.len());
        let mut r = out.as_str();
        while let Some(pos) = r.find(bearer) {
            next_out.push_str(&r[..pos]);
            next_out.push_str(bearer);
            let after = &r[pos + bearer.len()..];
            let tail_len: usize = after
                .chars()
                .take_while(|&c| {
                    c.is_ascii_alphanumeric()
                        || matches!(c, '.' | '_' | '~' | '+' | '/' | '-' | '=')
                })
                .map(|c| c.len_utf8())
                .sum();
            if tail_len > 0 {
                next_out.push_str("[REDACTED]");
                r = &after[tail_len..];
            } else {
                r = after;
            }
        }
        next_out.push_str(r);
        out = next_out;
    }

    out
}

// ============================================================================
// Invocation Receipt (Section 5 of Specification)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvocationReceipt {
    pub id: String,
    pub provider: String,
    pub role: String,
    pub task_id: Option<String>,
    pub attempt: u32,
    pub executable: String,
    pub binary_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_binary_path: Option<String>,
    pub args: Vec<String>,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isolated_state_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_profile_sha256: Option<String>,
    pub pid: Option<u32>,
    pub started_at: String,
    pub finished_at: String,
    pub duration_ms: u64,
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub cancelled: bool,
    pub termination: String,
    pub ok: bool,
    pub usage: Option<ProviderUsage>,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout_diagnostic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stderr_diagnostic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy_session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy_steps_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy_malformed_lines: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_files: Option<BTreeMap<String, String>>,
}

// ============================================================================
// Proposal Validation (`src/provider-bridge.mjs` & `src/providers.mjs`)
// ============================================================================

pub const PROPOSAL_SCHEMA: &str = "orchestor.proposal.v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidatedProposal {
    pub schema: String,
    pub provider_id: String,
    pub task_id: String,
    pub summary: String,
    pub files: Vec<String>,
    pub commands: Vec<Value>,
    pub raw_hash: String,
}

/// Validate an untrusted provider proposal against the task write_scope (`src/provider-bridge.mjs`).
pub fn validate_proposal(
    raw_output: &Value,
    task: &Value,
) -> Result<ValidatedProposal, ProviderError> {
    let task_obj = task.as_object().ok_or_else(|| {
        ProviderError::new(
            "BRIDGE_INVALID_TASK",
            "task must be an object with id and write_scope",
        )
    })?;
    let task_id = task_obj
        .get("id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ProviderError::new(
                "BRIDGE_INVALID_TASK",
                "task must be an object with id and write_scope",
            )
        })?;
    let write_scope_arr = task_obj
        .get("write_scope")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            ProviderError::new(
                "BRIDGE_INVALID_TASK",
                "task must be an object with id and write_scope",
            )
        })?;
    let mut normalized_scope = Vec::new();
    for s in write_scope_arr {
        let Some(p) = s.as_str() else {
            return Err(ProviderError::new(
                "BRIDGE_INVALID_SCOPE_ENTRY",
                "Invalid write_scope entry",
            ));
        };
        let norm = safe_path(s).map_err(|_| {
            ProviderError::new(
                "BRIDGE_INVALID_SCOPE_ENTRY",
                format!("Invalid write_scope entry: {}", p),
            )
        })?;
        normalized_scope.push(norm);
    }

    let (parsed, raw_string) = if let Some(s) = raw_output.as_str() {
        let v: Value = serde_json::from_str(s).map_err(|_| {
            ProviderError::new("BRIDGE_MALFORMED_JSON", "Provider output is not valid JSON")
        })?;
        (v, s.to_string())
    } else if raw_output.is_object() {
        let s = serde_json::to_string(raw_output).unwrap_or_default();
        (raw_output.clone(), s)
    } else {
        return Err(ProviderError::new(
            "BRIDGE_INVALID_OUTPUT",
            "Provider output must be a JSON string or plain object",
        ));
    };

    let obj = parsed.as_object().ok_or_else(|| {
        ProviderError::new(
            "BRIDGE_NOT_OBJECT",
            "Provider proposal must be a JSON object",
        )
    })?;

    let allowed_keys = [
        "schema",
        "provider_id",
        "task_id",
        "summary",
        "files",
        "commands",
        "patches",
        "notes",
    ];
    for key in obj.keys() {
        if !allowed_keys.contains(&key.as_str()) {
            return Err(ProviderError::new(
                "BRIDGE_UNKNOWN_FIELD",
                format!("Unknown field in provider proposal: {}", key),
            ));
        }
    }

    if obj.get("schema").and_then(|v| v.as_str()) != Some(PROPOSAL_SCHEMA) {
        return Err(ProviderError::new(
            "BRIDGE_SCHEMA_MISMATCH",
            format!("Expected schema {}", PROPOSAL_SCHEMA),
        ));
    }

    let provider_id = obj
        .get("provider_id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            ProviderError::new(
                "BRIDGE_INVALID_PROVIDER",
                "provider_id must be a non-empty string",
            )
        })?;

    if obj.get("task_id").and_then(|v| v.as_str()) != Some(task_id) {
        return Err(ProviderError::new(
            "BRIDGE_TASK_MISMATCH",
            format!("Proposal task_id does not match expected {}", task_id),
        ));
    }

    let summary = obj
        .get("summary")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ProviderError::new("BRIDGE_INVALID_SUMMARY", "summary must be a string"))?;

    let files_source = if let Some(f) = obj.get("files") {
        f.as_array().ok_or_else(|| {
            ProviderError::new("BRIDGE_INVALID_FILES", "files/patches must be an array")
        })?
    } else if let Some(p) = obj.get("patches") {
        p.as_array().ok_or_else(|| {
            ProviderError::new("BRIDGE_INVALID_FILES", "files/patches must be an array")
        })?
    } else {
        return Err(ProviderError::new(
            "BRIDGE_INVALID_FILES",
            "files/patches must be an array",
        ));
    };

    let mut normalized_files = Vec::new();
    for entry in files_source {
        let raw_path = if let Some(s) = entry.as_str() {
            s
        } else if let Some(o) = entry.as_object() {
            o.get("path")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    ProviderError::new(
                        "BRIDGE_INVALID_FILE_ENTRY",
                        "Each file entry must be a path string or { path } object",
                    )
                })?
        } else {
            return Err(ProviderError::new(
                "BRIDGE_INVALID_FILE_ENTRY",
                "Each file entry must be a path string or { path } object",
            ));
        };

        let norm = safe_path(&Value::String(raw_path.to_string())).map_err(|_| {
            ProviderError::new(
                "BRIDGE_UNSAFE_PATH",
                format!("Unsafe path in proposal: {}", raw_path),
            )
        })?;

        let in_scope = normalized_scope.iter().any(|allowed| {
            allowed == "*" || norm == *allowed || norm.starts_with(&format!("{}/", allowed))
        });
        if !in_scope {
            return Err(ProviderError::new(
                "BRIDGE_OUT_OF_SCOPE",
                format!(
                    "Proposed file {} is outside task write_scope [{}]",
                    norm,
                    normalized_scope.join(", ")
                ),
            ));
        }
        normalized_files.push(norm);
    }

    let mut normalized_commands = Vec::new();
    if let Some(cmds) = obj.get("commands") {
        let arr = cmds.as_array().ok_or_else(|| {
            ProviderError::new("BRIDGE_INVALID_COMMANDS", "commands must be an array")
        })?;
        for cmd in arr {
            let cmd_obj = cmd.as_object().ok_or_else(|| {
                ProviderError::new("BRIDGE_INVALID_COMMAND", "command entry must be an object")
            })?;
            let executable = cmd_obj
                .get("executable")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty() && !s.contains('\0'))
                .ok_or_else(|| {
                    ProviderError::new(
                        "BRIDGE_INVALID_COMMAND_EXEC",
                        "command.executable must be a safe string",
                    )
                })?;
            let args_val = cmd_obj.get("args");
            let mut clean_args = Vec::new();
            if let Some(a) = args_val {
                let a_arr = a.as_array().ok_or_else(|| {
                    ProviderError::new(
                        "BRIDGE_INVALID_COMMAND_ARGS",
                        "command.args must be an array of strings",
                    )
                })?;
                for arg in a_arr {
                    let s = arg.as_str().filter(|s| !s.contains('\0')).ok_or_else(|| {
                        ProviderError::new(
                            "BRIDGE_INVALID_COMMAND_ARGS",
                            "command.args must be an array of strings",
                        )
                    })?;
                    clean_args.push(Value::String(s.to_string()));
                }
            }
            normalized_commands.push(json!({
                "executable": executable,
                "args": clean_args
            }));
        }
    }

    Ok(ValidatedProposal {
        schema: PROPOSAL_SCHEMA.to_string(),
        provider_id: provider_id.trim().to_string(),
        task_id: task_id.to_string(),
        summary: summary.to_string(),
        files: normalized_files,
        commands: normalized_commands,
        raw_hash: sha256_hex(raw_string.as_bytes()),
    })
}

/// Default provider descriptors (`src/providers.mjs`).
pub fn default_provider_descriptors() -> BTreeMap<String, Value> {
    let mut map = BTreeMap::new();
    map.insert(
        "claude".to_string(),
        json!({
            "id": "claude",
            "displayName": "Claude Code CLI",
            "defaultExecutable": "claude",
            "capabilities": ["plan", "implement", "review", "verify"]
        }),
    );
    map.insert(
        "codex".to_string(),
        json!({
            "id": "codex",
            "displayName": "OpenAI Codex CLI",
            "defaultExecutable": "codex",
            "capabilities": ["implement", "review", "verify"]
        }),
    );
    map.insert(
        "gemini".to_string(),
        json!({
            "id": "gemini",
            "displayName": "Google Gemini CLI",
            "defaultExecutable": "gemini",
            "capabilities": ["plan", "implement", "review"]
        }),
    );
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processes::agy_child_env;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    #[cfg(unix)]
    use tempfile::TempDir;

    #[test]
    fn builds_agy_argv_for_headless_json_execution_and_rejects_flag_injection() {
        let argv = build_agy_argv(&AgyArgsOptions {
            prompt: "Implement src/a.mjs".to_string(),
            worktree_path: PathBuf::from("/tmp/wt"),
            mode: Some("agent".to_string()),
            model: Some("gemini-2.5-pro".to_string()),
            output_format: None,
        })
        .unwrap();

        assert_eq!(
            argv,
            vec![
                "chat",
                "--print",
                "--quiet",
                "--mode",
                "agent",
                "--output-format",
                "stream-json",
                "--model",
                "gemini-2.5-pro",
                "--workspace",
                "/tmp/wt",
                "Implement src/a.mjs",
            ]
        );

        let err = build_agy_argv(&AgyArgsOptions {
            prompt: "--help".to_string(),
            worktree_path: PathBuf::from("/tmp/wt"),
            mode: None,
            model: None,
            output_format: None,
        })
        .unwrap_err();
        assert_eq!(err.code(), "AGY_PROMPT_FLAG_INJECTION");
    }

    #[test]
    fn builds_claude_and_codex_exact_argv_from_section_5() {
        let claude_ro = build_claude_read_only_argv(&ClaudeReadOnlyArgsOptions {
            schema_json: "{\"type\":\"object\"}".to_string(),
            model: Some("claude-sonnet-4-6".to_string()),
            effort: Some("low".to_string()),
            max_budget_usd: Some("0.5".to_string()),
            prompt: "Plan tasks".to_string(),
        });
        assert_eq!(
            claude_ro,
            vec![
                "-p",
                "--output-format",
                "json",
                "--json-schema",
                "{\"type\":\"object\"}",
                "--permission-mode",
                "plan",
                "--tools",
                "Read,Grep,Glob",
                "--no-session-persistence",
                "--disable-slash-commands",
                "--setting-sources",
                "local",
                "--model",
                "claude-sonnet-4-6",
                "--effort",
                "low",
                "--max-budget-usd",
                "0.5",
                "--",
                "Plan tasks",
            ]
        );

        let claude_impl = build_claude_implementer_argv(&ClaudeImplementerArgsOptions {
            model: Some("claude-sonnet-4-6".to_string()),
            effort: Some("medium".to_string()),
            max_budget_usd: None,
            prompt: "Implement feature".to_string(),
        });
        assert!(claude_impl.contains(&"acceptEdits".to_string()));
        assert!(claude_impl.contains(&"Read,Edit,Write,Grep,Glob".to_string()));
        assert!(claude_impl.contains(&"Bash".to_string()));

        let codex_impl = build_codex_implementer_argv(&CodexImplementerArgsOptions {
            worktree_path: PathBuf::from("/tmp/wt-codex"),
            model: Some("gpt-5.4".to_string()),
            reasoning_effort: Some("medium".to_string()),
            prompt: "Implement task-codex".to_string(),
        });
        assert_eq!(
            codex_impl,
            vec![
                "exec",
                "--cd",
                "/tmp/wt-codex",
                "--sandbox",
                "workspace-write",
                "--ephemeral",
                "--json",
                "-c",
                "features.multi_agent=false",
                "-c",
                "persist_extended_history=false",
                "--model",
                "gpt-5.4",
                "-c",
                "model_reasoning_effort=\"medium\"",
                "--",
                "Implement task-codex",
            ]
        );
    }

    #[test]
    fn parses_agy_stream_json_events_and_records_malformed_lines() {
        let states = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let states_clone = std::sync::Arc::clone(&states);
        let mut parser = AgyStreamParser::new(Some(Box::new(move |st| {
            states_clone.lock().unwrap().push(st);
        })));

        parser.push("{\"type\":\"init\",\"session_id\":\"sess-1\",\"timestamp\":\"2026-04-12T00:00:00Z\"}\n");
        parser.push("{\"type\":\"step_update\",\"status\":\"thinking\",\"step\":1}\nnot-json\n");
        parser.push("{\"type\":\"result\",\"status\":\"success\",\"duration_ms\":120}");
        let summary = parser.end();

        assert_eq!(summary.session_id.as_deref(), Some("sess-1"));
        assert_eq!(summary.status.as_deref(), Some("success"));
        assert_eq!(summary.steps_count, 1);
        assert_eq!(summary.malformed_count, 1);
        assert_eq!(states.lock().unwrap().len(), 3);
    }

    #[cfg(unix)]
    #[test]
    fn pins_and_verifies_agy_binary_by_sha256() {
        let root = TempDir::new().unwrap();
        let src = root.path().join("fake-agy");
        let pin_dir = root.path().join("pinned");
        fs::write(&src, "#!/bin/sh\necho ok\n").unwrap();
        fs::set_permissions(&src, fs::Permissions::from_mode(0o755)).unwrap();

        let pinned = pin_agy_binary(&src, &pin_dir).unwrap();
        assert_eq!(pinned.sha256.len(), 64);
        assert!(pinned.pinned_path.starts_with(&pin_dir));

        let verified = verify_agy_binary(&pinned.pinned_path, Some(&pinned.sha256)).unwrap();
        assert_eq!(verified.sha256, pinned.sha256);

        let mismatch = verify_agy_binary(&pinned.pinned_path, Some(&"0".repeat(64))).unwrap_err();
        assert_eq!(mismatch.code(), "AGY_BINARY_HASH_MISMATCH");
    }

    #[test]
    fn filters_sensitive_environment_variables_and_redacts_diagnostic_tokens() {
        let mut base = BTreeMap::new();
        base.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
        base.insert("HOME".to_string(), "/Users/tester".to_string());
        base.insert(
            "ANTHROPIC_API_KEY".to_string(),
            "sk-ant-secret123456".to_string(),
        );
        base.insert(
            "OPENAI_API_KEY".to_string(),
            "sk-proj-secret123456789".to_string(),
        );
        base.insert(
            "GITHUB_TOKEN".to_string(),
            "ghp_1234567890abcdef".to_string(),
        );

        let env = agy_child_env(Some(&base), Path::new("/tmp/wt"));
        assert_eq!(env.get("PATH").map(|s| s.as_str()), Some("/usr/bin:/bin"));
        let expected_tmp = Path::new("/tmp/wt")
            .join(".tmp")
            .to_string_lossy()
            .to_string();
        assert_eq!(env.get("TMPDIR"), Some(&expected_tmp));
        assert!(!env.contains_key("ANTHROPIC_API_KEY"));
        assert!(!env.contains_key("OPENAI_API_KEY"));
        assert!(!env.contains_key("GITHUB_TOKEN"));

        let redacted = diagnostic_text(
            "error with sk-ant-1234567890abcdef and Bearer secret.jwt.token and ghp_1234567890abcdef",
        );
        assert!(!redacted.contains("1234567890abcdef"));
        assert!(!redacted.contains("secret.jwt.token"));
        assert!(redacted.contains("[REDACTED]"));
    }

    #[test]
    fn extracts_claude_structured_output_and_usage() {
        let raw = serde_json::to_string(&json!({
            "type": "result",
            "subtype": "success",
            "result": "",
            "structured_output": {
                "verdict": "PASS",
                "summary": "All checks passed.",
                "findings": []
            },
            "total_cost_usd": 0.08125,
            "usage": {
                "input_tokens": 310,
                "cache_read_input_tokens": 1200,
                "cache_creation_input_tokens": 450,
                "output_tokens": 95
            },
            "modelUsage": {
                "claude-sonnet-4-6": {
                    "inputTokens": 310,
                    "outputTokens": 95,
                    "costUSD": 0.08125
                }
            }
        }))
        .unwrap();

        let text = claude_final_text(&raw);
        let parsed: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed["verdict"], "PASS");

        let usage = provider_usage("claude", &raw, None).unwrap();
        assert_eq!(usage.provider, "claude");
        assert_eq!(usage.source, "provider_json");
        assert_eq!(usage.input_tokens, Some(310));
        assert_eq!(usage.cached_input_tokens, Some(1200));
        assert_eq!(usage.cache_creation_input_tokens, Some(450));
        assert_eq!(usage.output_tokens, Some(95));
        assert_eq!(usage.total_cost_usd, Some(0.08125));
    }

    #[test]
    fn sums_codex_turn_completed_token_usage_across_turns() {
        let raw = [
            json!({"type": "thread.started", "thread_id": "t-1"}).to_string(),
            json!({"type": "turn.completed", "usage": {"input_tokens": 1000, "cached_input_tokens": 400, "output_tokens": 120}}).to_string(),
            json!({"type": "turn.completed", "usage": {"input_tokens": 500, "cached_input_tokens": 250, "output_tokens": 80}}).to_string(),
        ]
        .join("\n");

        let usage = provider_usage("codex", &raw, None).unwrap();
        assert_eq!(usage.provider, "codex");
        assert_eq!(usage.source, "provider_json");
        assert_eq!(usage.input_tokens, Some(1500));
        assert_eq!(usage.cached_input_tokens, Some(650));
        assert_eq!(usage.output_tokens, Some(200));
        assert_eq!(usage.turns, Some(2));
        assert_eq!(usage.total_cost_usd, None);
    }

    #[test]
    fn marks_agy_usage_as_unavailable_when_stream_omits_token_counts() {
        let mut parser = AgyStreamParser::default();
        parser.push("{\"type\":\"init\",\"session_id\":\"s-agy\"}\n");
        parser.push("{\"type\":\"result\",\"status\":\"success\",\"total_duration_ms\":912}\n");
        let summary = parser.end();

        let usage = provider_usage("agy", "", Some(&summary)).unwrap();
        assert_eq!(usage.provider, "agy");
        assert_eq!(usage.source, "unavailable");
        assert_eq!(usage.input_tokens, None);
        assert_eq!(usage.output_tokens, None);
        assert_eq!(usage.session_id.as_deref(), Some("s-agy"));
        assert_eq!(usage.total_duration_ms, Some(912));
    }

    #[test]
    fn validates_provider_proposals_and_rejects_out_of_scope_files() {
        let task = json!({
            "id": "task-1",
            "write_scope": ["src/allowed"]
        });
        let valid_proposal = json!({
            "schema": "orchestor.proposal.v1",
            "provider_id": "claude",
            "task_id": "task-1",
            "summary": "Updated allowed file",
            "files": ["src/allowed/index.js"]
        });
        let res = validate_proposal(&valid_proposal, &task).unwrap();
        assert_eq!(res.files, vec!["src/allowed/index.js"]);

        let bad_proposal = json!({
            "schema": "orchestor.proposal.v1",
            "provider_id": "claude",
            "task_id": "task-1",
            "summary": "Touched forbidden file",
            "files": ["src/other/secret.js"]
        });
        let err = validate_proposal(&bad_proposal, &task).unwrap_err();
        assert_eq!(err.code(), "BRIDGE_OUT_OF_SCOPE");
    }
}
