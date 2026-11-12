use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use thiserror::Error;

pub const PLAN_SCHEMA: &str = "orchestor.plan/v2";
pub const STATE_SCHEMA: &str = "orchestor.state/v2";
pub const PROTECTED_PATHS: &[&str] = &[
    ".git",
    ".osari",
    ".orchestor",
    ".worktrees",
    "contracts",
    "orchestor.md",
    "agents.md",
    "claude.md",
    ".cursorrules",
    "docs/rules",
];

pub const E2E_MANIFEST_SCHEMA: &str = "orchestor.e2e-manifest/v1";
pub const MISSION_SCHEMA: &str = "orchestor.mission/v1";
pub const MISSION_IMPLEMENTERS: &[&str] = &["codex", "antigravity"];
pub const MISSION_ROOTS: &[&str] = &["src/", "tests/", "workflows/", "docs/"];
pub const CONTEXT_FILE_ROOTS: &[&str] = &["src/", "tests/", "workflows/", "docs/", "plantilla/"];
pub const MAX_CONTEXT_FILES: usize = 8;
pub const MAX_CONTEXT_TOTAL_BYTES: usize = 24 * 1024;
pub const MAX_REPAIRS: usize = 2;
pub const TIMEOUT_MIN_MS: u64 = 60_000;
pub const TIMEOUT_MAX_MS: u64 = 3_600_000;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{code}")]
pub struct ContractError {
    pub code: String,
    pub reason: Option<String>,
    pub detail: Option<Value>,
}

impl ContractError {
    pub fn plan(short_code: &str) -> Self {
        Self {
            code: format!("ORCH_M05B1_{short_code}"),
            reason: None,
            detail: None,
        }
    }

    pub fn mission(code: &str, reason: Option<&str>, detail: Option<Value>) -> Self {
        Self {
            code: code.to_string(),
            reason: reason.map(ToString::to_string),
            detail,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderBudget {
    pub timeout_ms: u64,
    pub context_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderSpec {
    pub name: String,
    pub model: String,
    pub budget: ProviderBudget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanTask {
    pub id: String,
    pub owner: String,
    pub write_scope: Vec<String>,
    pub depends_on: Vec<String>,
    pub acceptance_criteria: Vec<String>,
    pub provider: ProviderSpec,
    pub verification_commands: Vec<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub schema: String,
    pub objective: String,
    pub disposable_only: bool,
    pub tasks: Vec<PlanTask>,
}

impl Plan {
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestContract {
    pub command: String,
    pub runner: String,
    pub script: String,
    pub args: Vec<String>,
    pub child_processes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct S0Assignment {
    pub id: String,
    pub agent: String,
    pub write_scope: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct S0Limits {
    pub max_provider_invocations: usize,
    pub max_repairs: usize,
    pub timeout_per_invocation_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateS0 {
    pub path: String,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct S0Contract {
    pub assignments: Vec<S0Assignment>,
    pub project_id: String,
    pub repo: Option<String>,
    pub base_commit: String,
    pub objective: String,
    pub limits: S0Limits,
    pub test: TestContract,
    #[serde(default)]
    pub context_files: Vec<String>,
    pub template: Option<TemplateS0>,
}

pub fn sha256_hex(bytes: impl AsRef<[u8]>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes.as_ref());
    hex::encode(hasher.finalize())
}

pub fn canonical_json(value: &Value) -> String {
    match value {
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    let key_json = serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_string());
                    format!("{key_json}:{}", canonical_json(&map[k]))
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        _ => serde_json::to_string(value).unwrap_or_else(|_| "null".to_string()),
    }
}

pub fn plan_hash(plan: &Plan) -> String {
    plan_hash_value(&plan.to_value())
}

pub fn plan_hash_value(plan: &Value) -> String {
    sha256_hex(format!("orchestor.plan/v2\n{}\n", canonical_json(plan)))
}

pub fn approval_hash(plan_sha: &str, base_sha: &str) -> String {
    sha256_hex(format!("orchestor.approval/v2\n{plan_sha}\n{base_sha}\n"))
}

pub fn receipt_hash(receipt: &Value) -> String {
    sha256_hex(format!(
        "orchestor.receipt/v2\n{}\n",
        canonical_json(receipt)
    ))
}

pub fn is_git_sha(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn has_control_chars(s: &str) -> bool {
    s.bytes().any(|b| b <= 0x1f || b == 0x7f)
}

fn check_text<'a>(
    value: Option<&'a Value>,
    field: &str,
    min: usize,
    max: usize,
) -> Result<&'a str, ContractError> {
    let s = value
        .and_then(Value::as_str)
        .ok_or_else(|| ContractError::plan(field))?;
    let char_len = s.chars().count();
    if s != s.trim() || char_len < min || char_len > max || has_control_chars(s) {
        return Err(ContractError::plan(field));
    }
    Ok(s)
}

fn check_budget(value: Option<&Value>) -> Result<ProviderBudget, ContractError> {
    let obj = value
        .and_then(Value::as_object)
        .ok_or_else(|| ContractError::plan("BUDGET"))?;
    let allowed = ["timeout_ms", "context_bytes", "output_bytes"];
    if obj.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(ContractError::plan("BUDGET"));
    }
    let parse_field = |key: &str, max: u64| -> Result<u64, ContractError> {
        let v = obj
            .get(key)
            .and_then(Value::as_u64)
            .ok_or_else(|| ContractError::plan("BUDGET"))?;
        if v < 1 || v > max {
            return Err(ContractError::plan("BUDGET"));
        }
        Ok(v)
    };
    Ok(ProviderBudget {
        timeout_ms: parse_field("timeout_ms", 3_600_000)?,
        context_bytes: parse_field("context_bytes", 1_048_576)?,
        output_bytes: parse_field("output_bytes", 1_048_576)?,
    })
}

fn check_command(value: &Value) -> Result<Vec<String>, ContractError> {
    let arr = value
        .as_array()
        .ok_or_else(|| ContractError::plan("COMMAND"))?;
    if arr.is_empty() || arr.len() > 24 {
        return Err(ContractError::plan("COMMAND"));
    }
    let mut out = Vec::with_capacity(arr.len());
    for part in arr {
        let s = part
            .as_str()
            .ok_or_else(|| ContractError::plan("COMMAND"))?;
        let len = s.chars().count();
        if len == 0 || len > 500 || has_control_chars(s) {
            return Err(ContractError::plan("COMMAND"));
        }
        out.push(s.to_string());
    }
    Ok(out)
}

fn is_valid_segment(part: &str) -> bool {
    let mut chars = part.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn is_protected_secret_file(raw: &str) -> bool {
    let file_name = raw.rsplit('/').next().unwrap_or(raw).to_ascii_lowercase();
    if file_name == ".env" || file_name.starts_with(".env.") {
        return true;
    }
    if let Some((stem, ext)) = file_name.rsplit_once('.') {
        if !stem.is_empty() && matches!(ext, "pem" | "key" | "p12" | "p8") {
            return true;
        }
    }
    false
}

pub fn safe_path(value: &Value) -> Result<String, ContractError> {
    let s = check_text(Some(value), "UNSAFE_PATH", 1, 240)?;
    let without_trailing_glob = s.strip_suffix("**").unwrap_or(s);
    if s.starts_with('/')
        || s.contains('\\')
        || s.split('/').any(|p| p == "..")
        || s.contains("//")
        || without_trailing_glob
            .chars()
            .any(|c| matches!(c, '*' | '?' | '[' | ']' | '{' | '}'))
    {
        return Err(ContractError::plan("UNSAFE_PATH"));
    }
    let raw = s.strip_suffix("/**").unwrap_or(s);
    let normalized = raw.to_ascii_lowercase();
    if PROTECTED_PATHS
        .iter()
        .any(|p| normalized == *p || normalized.starts_with(&format!("{p}/")))
    {
        return Err(ContractError::plan("PROTECTED_PATH"));
    }
    if raw.is_empty() || raw.split('/').any(|part| !is_valid_segment(part)) {
        return Err(ContractError::plan("UNSAFE_PATH"));
    }
    if is_protected_secret_file(raw) {
        return Err(ContractError::plan("PROTECTED_PATH"));
    }
    Ok(s.to_string())
}

pub fn overlaps(a: &str, b: &str) -> bool {
    let left = a.strip_suffix("/**").unwrap_or(a).to_ascii_lowercase();
    let right = b.strip_suffix("/**").unwrap_or(b).to_ascii_lowercase();
    left == right
        || left.starts_with(&format!("{right}/"))
        || right.starts_with(&format!("{left}/"))
}

fn exact_object_keys<'a>(
    value: &'a Value,
    allowed: &[&str],
    not_obj_code: &str,
    fields_code: &str,
) -> Result<&'a Map<String, Value>, ContractError> {
    let obj = value
        .as_object()
        .ok_or_else(|| ContractError::plan(not_obj_code))?;
    if obj.keys().any(|k| !allowed.contains(&k.as_str()))
        || allowed.iter().any(|k| !obj.contains_key(*k))
    {
        return Err(ContractError::plan(fields_code));
    }
    Ok(obj)
}

pub fn validate_plan(input: &Value) -> Result<Plan, ContractError> {
    let allowed = ["schema", "objective", "disposable_only", "tasks"];
    let obj = exact_object_keys(input, &allowed, "PLAN_OBJECT", "PLAN_FIELDS")?;

    if obj.get("schema").and_then(Value::as_str) != Some(PLAN_SCHEMA)
        || obj.get("disposable_only").and_then(Value::as_bool) != Some(true)
    {
        return Err(ContractError::plan("PLAN_HEADER"));
    }

    let objective = check_text(obj.get("objective"), "OBJECTIVE", 12, 1200)?.to_string();
    let raw_tasks = obj
        .get("tasks")
        .and_then(Value::as_array)
        .ok_or_else(|| ContractError::plan("TASK_COUNT"))?;
    if raw_tasks.is_empty() || raw_tasks.len() > 64 {
        return Err(ContractError::plan("TASK_COUNT"));
    }

    let mut ids = HashSet::new();
    let mut scopes: Vec<String> = Vec::new();
    let mut tasks = Vec::with_capacity(raw_tasks.len());

    let task_fields = [
        "id",
        "owner",
        "write_scope",
        "depends_on",
        "acceptance_criteria",
        "provider",
        "verification_commands",
    ];

    for raw_task in raw_tasks {
        let task_obj = exact_object_keys(raw_task, &task_fields, "TASK_FIELDS", "TASK_FIELDS")?;
        let id = check_text(task_obj.get("id"), "TASK_ID", 3, 64)?.to_string();
        let valid_id = id
            .chars()
            .next()
            .map(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            .unwrap_or(false)
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !valid_id || !ids.insert(id.clone()) {
            return Err(ContractError::plan("TASK_ID"));
        }

        let owner = check_text(task_obj.get("owner"), "OWNER", 2, 128)?.to_string();

        let raw_scope = task_obj
            .get("write_scope")
            .and_then(Value::as_array)
            .ok_or_else(|| ContractError::plan("WRITE_SCOPE"))?;
        if raw_scope.is_empty() || raw_scope.len() > 16 {
            return Err(ContractError::plan("WRITE_SCOPE"));
        }
        let mut write_scope = Vec::with_capacity(raw_scope.len());
        let mut unique_scope = HashSet::new();
        for item in raw_scope {
            let path = safe_path(item)?;
            if !unique_scope.insert(path.clone()) {
                return Err(ContractError::plan("WRITE_SCOPE"));
            }
            write_scope.push(path);
        }
        for path in &write_scope {
            if scopes.iter().any(|existing| overlaps(existing, path)) {
                return Err(ContractError::plan("OWNERSHIP_OVERLAP"));
            }
            scopes.push(path.clone());
        }

        let raw_deps = task_obj
            .get("depends_on")
            .and_then(Value::as_array)
            .ok_or_else(|| ContractError::plan("DEPENDENCIES"))?;
        if raw_deps.len() > 63 {
            return Err(ContractError::plan("DEPENDENCIES"));
        }
        let mut depends_on = Vec::with_capacity(raw_deps.len());
        let mut unique_deps = HashSet::new();
        for dep in raw_deps {
            let dep_str = dep
                .as_str()
                .ok_or_else(|| ContractError::plan("DEPENDENCIES"))?;
            if dep_str == id || !unique_deps.insert(dep_str.to_string()) {
                return Err(ContractError::plan("DEPENDENCIES"));
            }
            depends_on.push(dep_str.to_string());
        }

        let raw_acc = task_obj
            .get("acceptance_criteria")
            .and_then(Value::as_array)
            .ok_or_else(|| ContractError::plan("ACCEPTANCE"))?;
        if raw_acc.is_empty() || raw_acc.len() > 16 {
            return Err(ContractError::plan("ACCEPTANCE"));
        }
        let mut acceptance_criteria = Vec::with_capacity(raw_acc.len());
        for acc in raw_acc {
            acceptance_criteria.push(check_text(Some(acc), "ACCEPTANCE", 6, 500)?.to_string());
        }

        let prov_obj = task_obj
            .get("provider")
            .and_then(Value::as_object)
            .ok_or_else(|| ContractError::plan("PROVIDER"))?;
        let prov_allowed = ["name", "model", "budget"];
        if prov_obj.keys().any(|k| !prov_allowed.contains(&k.as_str())) {
            return Err(ContractError::plan("PROVIDER"));
        }
        let prov_name = check_text(prov_obj.get("name"), "PROVIDER", 4, 16)?.to_string();
        let prov_model = check_text(prov_obj.get("model"), "MODEL", 1, 128)?.to_string();
        let prov_budget = check_budget(prov_obj.get("budget"))?;
        if prov_name != "codex" && prov_name != "claude" {
            return Err(ContractError::plan("PROVIDER"));
        }
        let provider = ProviderSpec {
            name: prov_name,
            model: prov_model,
            budget: prov_budget,
        };

        let raw_cmds = task_obj
            .get("verification_commands")
            .and_then(Value::as_array)
            .ok_or_else(|| ContractError::plan("COMMAND"))?;
        if raw_cmds.is_empty() || raw_cmds.len() > 12 {
            return Err(ContractError::plan("COMMAND"));
        }
        let mut verification_commands = Vec::with_capacity(raw_cmds.len());
        for cmd in raw_cmds {
            verification_commands.push(check_command(cmd)?);
        }

        tasks.push(PlanTask {
            id,
            owner,
            write_scope,
            depends_on,
            acceptance_criteria,
            provider,
            verification_commands,
        });
    }

    for task in &tasks {
        if task.depends_on.iter().any(|dep| !ids.contains(dep)) {
            return Err(ContractError::plan("MISSING_DEPENDENCY"));
        }
    }

    Ok(Plan {
        schema: PLAN_SCHEMA.to_string(),
        objective,
        disposable_only: true,
        tasks,
    })
}

pub fn validate_plan_struct(plan: &Plan) -> Result<Plan, ContractError> {
    validate_plan(&plan.to_value())
}

// ============================================================================
// S0 Mission & E2E Manifest Contracts (Sección 3 de Fiber)
// ============================================================================

pub fn default_test_contract() -> TestContract {
    TestContract {
        command: "npm test (node --test)".to_string(),
        runner: "node-test".to_string(),
        script: "node --test".to_string(),
        args: vec!["--test".to_string()],
        child_processes: true,
    }
}

pub fn isolated_test_contract() -> TestContract {
    TestContract {
        command: "node --test --experimental-test-isolation=none".to_string(),
        runner: "node-test".to_string(),
        script: "node --test".to_string(),
        args: vec![
            "--test".to_string(),
            "--experimental-test-isolation=none".to_string(),
        ],
        child_processes: false,
    }
}

pub fn vitest_single_test_contract() -> TestContract {
    TestContract {
        command: "vitest run".to_string(),
        runner: "vitest".to_string(),
        script: "vitest run".to_string(),
        args: vec![
            "./node_modules/vitest/vitest.mjs".to_string(),
            "run".to_string(),
        ],
        child_processes: true,
    }
}

pub fn parse_manifest_test_command(value: Option<&Value>) -> Result<TestContract, ContractError> {
    match value.and_then(Value::as_str) {
        Some("npm test (node --test)") => Ok(default_test_contract()),
        Some("node --test --experimental-test-isolation=none") => Ok(isolated_test_contract()),
        _ => Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("TEST_COMMAND"),
            Some(json!({
                "reason": "TEST_COMMAND",
                "path": "project.test_command",
                "value": value.cloned().unwrap_or(Value::Null),
                "allowed": [
                    "npm test (node --test)",
                    "node --test --experimental-test-isolation=none"
                ]
            })),
        )),
    }
}

pub fn invocation_budget(implementers: usize, max_repairs: usize) -> Result<usize, ContractError> {
    if implementers < 1 || implementers > MISSION_IMPLEMENTERS.len() {
        return Err(ContractError::mission("MISSION_IMPLEMENTERS", None, None));
    }
    Ok(1 + implementers + 1 + max_repairs * (implementers + 1))
}

pub fn valid_mission_path(path: &str) -> bool {
    let char_len = path.chars().count();
    if char_len == 0 || char_len > 200 {
        return false;
    }
    if !MISSION_ROOTS.iter().any(|root| path.starts_with(root)) || path.ends_with('/') {
        return false;
    }
    if path.chars().any(|c| {
        (c as u32) <= 0x1f
            || matches!(
                c,
                '*' | '?' | '[' | ']' | '{' | '}' | '\\' | '"' | '\'' | '`' | '$'
            )
    }) {
        return false;
    }
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.starts_with('.'))
}

pub fn valid_context_path(path: &str) -> bool {
    let char_len = path.chars().count();
    if char_len == 0 || char_len > 200 {
        return false;
    }
    if !CONTEXT_FILE_ROOTS.iter().any(|root| path.starts_with(root)) || path.ends_with('/') {
        return false;
    }
    if path.chars().any(|c| {
        (c as u32) <= 0x1f
            || matches!(
                c,
                '*' | '?' | '[' | ']' | '{' | '}' | '\\' | '"' | '\'' | '`' | '$'
            )
    }) {
        return false;
    }
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.starts_with('.'))
}

pub fn normalize_objective(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_valid_assignment_id(id: &str) -> bool {
    let len = id.len();
    if !(2..=41).contains(&len) {
        return false;
    }
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_lowercase() || first.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn require_exact_keys_mission<'a>(
    code: &str,
    value: &'a Value,
    keys: &[&str],
    path: &str,
) -> Result<&'a Map<String, Value>, ContractError> {
    let at = |p: &str, k: &str| {
        if p.is_empty() {
            k.to_string()
        } else {
            format!("{p}.{k}")
        }
    };
    let Some(obj) = value.as_object() else {
        return Err(ContractError::mission(
            code,
            Some("NOT_AN_OBJECT"),
            Some(json!({
                "reason": "NOT_AN_OBJECT",
                "path": if path.is_empty() { "$" } else { path }
            })),
        ));
    };
    let mut unexpected: Vec<String> = obj
        .keys()
        .filter(|k| !keys.contains(&k.as_str()))
        .cloned()
        .collect();
    unexpected.sort();
    let missing: Vec<String> = keys
        .iter()
        .filter(|k| !obj.contains_key(**k))
        .map(|k| (*k).to_string())
        .collect();
    if !unexpected.is_empty() {
        return Err(ContractError::mission(
            code,
            Some("UNEXPECTED_KEYS"),
            Some(json!({
                "reason": "UNEXPECTED_KEYS",
                "path": if path.is_empty() { "$" } else { path },
                "keys": unexpected.iter().map(|k| at(path, k)).collect::<Vec<_>>(),
                "missing": missing.iter().map(|k| at(path, k)).collect::<Vec<_>>(),
            })),
        ));
    }
    if !missing.is_empty() {
        return Err(ContractError::mission(
            code,
            Some("MISSING_KEYS"),
            Some(json!({
                "reason": "MISSING_KEYS",
                "path": if path.is_empty() { "$" } else { path },
                "keys": missing.iter().map(|k| at(path, k)).collect::<Vec<_>>(),
            })),
        ));
    }
    Ok(obj)
}

pub fn validate_s0_assignments(
    assignments: &Value,
    implementers: &[&str],
) -> Result<Vec<S0Assignment>, ContractError> {
    let Some(arr) = assignments.as_array() else {
        return Err(ContractError::mission(
            "MISSION_S0_INVALID",
            Some("COUNT"),
            Some(json!({ "reason": "COUNT", "path": "s0" })),
        ));
    };
    if arr.is_empty() || arr.len() > MISSION_IMPLEMENTERS.len() {
        return Err(ContractError::mission(
            "MISSION_S0_INVALID",
            Some("COUNT"),
            Some(json!({ "reason": "COUNT", "path": "s0" })),
        ));
    }

    let mut ids = HashSet::new();
    let mut agents = HashSet::new();
    let mut files = HashSet::new();
    let mut result = Vec::with_capacity(arr.len());

    for (index, entry) in arr.iter().enumerate() {
        let path = format!("s0[{index}]");
        let obj = require_exact_keys_mission(
            "MISSION_S0_INVALID",
            entry,
            &["id", "agent", "write_scope"],
            &path,
        )?;

        let id_val = obj.get("id");
        let Some(id_str) = id_val.and_then(Value::as_str) else {
            return Err(ContractError::mission(
                "MISSION_S0_INVALID",
                Some("INVALID_ID"),
                Some(json!({
                    "reason": "INVALID_ID",
                    "path": format!("{path}.id"),
                    "value": id_val.cloned().unwrap_or(Value::Null)
                })),
            ));
        };
        if !is_valid_assignment_id(id_str) || ids.contains(id_str) {
            let reason = if ids.contains(id_str) {
                "DUPLICATE_ID"
            } else {
                "INVALID_ID"
            };
            return Err(ContractError::mission(
                "MISSION_S0_INVALID",
                Some(reason),
                Some(json!({
                    "reason": reason,
                    "path": format!("{path}.id"),
                    "value": id_str
                })),
            ));
        }
        ids.insert(id_str.to_string());

        let agent_val = obj.get("agent");
        let agent_str = agent_val.and_then(Value::as_str).unwrap_or("");
        if !implementers.contains(&agent_str) || agents.contains(agent_str) {
            let reason = if agents.contains(agent_str) {
                "DUPLICATE_AGENT"
            } else {
                "INVALID_AGENT"
            };
            return Err(ContractError::mission(
                "MISSION_S0_INVALID",
                Some(reason),
                Some(json!({
                    "reason": reason,
                    "path": format!("{path}.agent"),
                    "value": agent_val.cloned().unwrap_or(Value::Null),
                    "allowed": implementers
                })),
            ));
        }
        agents.insert(agent_str.to_string());

        let Some(scope_arr) = obj.get("write_scope").and_then(Value::as_array) else {
            return Err(ContractError::mission(
                "MISSION_S0_INVALID",
                Some("COUNT"),
                Some(json!({ "reason": "COUNT", "path": format!("{path}.write_scope") })),
            ));
        };
        if scope_arr.is_empty() || scope_arr.len() > 12 {
            return Err(ContractError::mission(
                "MISSION_S0_INVALID",
                Some("COUNT"),
                Some(json!({ "reason": "COUNT", "path": format!("{path}.write_scope") })),
            ));
        }

        let mut scope_files = Vec::with_capacity(scope_arr.len());
        for (pos, file_val) in scope_arr.iter().enumerate() {
            let Some(file_str) = file_val.as_str() else {
                return Err(ContractError::mission(
                    "MISSION_S0_INVALID",
                    Some("INVALID_PATH"),
                    Some(json!({
                        "reason": "INVALID_PATH",
                        "path": format!("{path}.write_scope[{pos}]"),
                        "value": file_val
                    })),
                ));
            };
            if !valid_mission_path(file_str) {
                return Err(ContractError::mission(
                    "MISSION_S0_INVALID",
                    Some("INVALID_PATH"),
                    Some(json!({
                        "reason": "INVALID_PATH",
                        "path": format!("{path}.write_scope[{pos}]"),
                        "value": file_str
                    })),
                ));
            }
            if !files.insert(file_str.to_string()) {
                return Err(ContractError::mission(
                    "MISSION_S0_INVALID",
                    Some("OVERLAP"),
                    Some(json!({
                        "reason": "OVERLAP",
                        "path": format!("{path}.write_scope[{pos}]"),
                        "value": file_str
                    })),
                ));
            }
            scope_files.push(file_str.to_string());
        }
        scope_files.sort();
        result.push(S0Assignment {
            id: id_str.to_string(),
            agent: agent_str.to_string(),
            write_scope: scope_files,
        });
    }

    if agents.len() != implementers.len() {
        let missing: Vec<&str> = implementers
            .iter()
            .copied()
            .filter(|a| !agents.contains(*a))
            .collect();
        return Err(ContractError::mission(
            "MISSION_S0_INVALID",
            Some("IMPLEMENTER_WITHOUT_ASSIGNMENT"),
            Some(json!({
                "reason": "IMPLEMENTER_WITHOUT_ASSIGNMENT",
                "path": "s0",
                "missing": missing
            })),
        ));
    }

    Ok(result)
}

pub fn validate_context_file_paths(paths: &[String]) -> Result<Vec<String>, ContractError> {
    if paths.len() > MAX_CONTEXT_FILES {
        return Err(ContractError::mission(
            "MISSION_CONTEXT_FILES_INVALID",
            Some("COUNT"),
            Some(json!({
                "reason": "COUNT",
                "path": "context_files",
                "count": paths.len(),
                "max": MAX_CONTEXT_FILES
            })),
        ));
    }

    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(paths.len());

    for (idx, path_str) in paths.iter().enumerate() {
        if !valid_context_path(path_str) {
            return Err(ContractError::mission(
                "MISSION_CONTEXT_FILES_INVALID",
                Some("INVALID_PATH"),
                Some(json!({
                    "reason": "INVALID_PATH",
                    "path": format!("context_files[{idx}]"),
                    "value": path_str
                })),
            ));
        }
        if !seen.insert(path_str.clone()) {
            return Err(ContractError::mission(
                "MISSION_CONTEXT_FILES_INVALID",
                Some("DUPLICATE"),
                Some(json!({
                    "reason": "DUPLICATE",
                    "path": format!("context_files[{idx}]"),
                    "value": path_str
                })),
            ));
        }
        result.push(path_str.clone());
    }

    result.sort();
    Ok(result)
}

pub fn validate_context_files(val: Option<&Value>) -> Result<Vec<String>, ContractError> {
    let Some(val) = val else {
        return Ok(Vec::new());
    };
    if val.is_null() {
        return Ok(Vec::new());
    }
    let Some(arr) = val.as_array() else {
        return Err(ContractError::mission(
            "MISSION_CONTEXT_FILES_INVALID",
            Some("NOT_AN_ARRAY"),
            Some(json!({
                "reason": "NOT_AN_ARRAY",
                "path": "context_files",
                "value": val
            })),
        ));
    };

    let mut paths = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let Some(path_str) = item.as_str() else {
            return Err(ContractError::mission(
                "MISSION_CONTEXT_FILES_INVALID",
                Some("INVALID_PATH"),
                Some(json!({
                    "reason": "INVALID_PATH",
                    "path": format!("context_files[{idx}]"),
                    "value": item
                })),
            ));
        };
        paths.push(path_str.to_string());
    }

    validate_context_file_paths(&paths)
}

fn plan_accepts_objective(objective: Option<&Value>) -> bool {
    let probe = json!({
        "schema": PLAN_SCHEMA,
        "objective": objective.cloned().unwrap_or(Value::Null),
        "disposable_only": true,
        "tasks": []
    });
    matches!(
        validate_plan(&probe),
        Err(ContractError { ref code, .. }) if code == "ORCH_M05B1_TASK_COUNT"
    )
}

pub fn s0_from_manifest(
    manifest: &Value,
    implementers: &[&str],
) -> Result<S0Contract, ContractError> {
    let Some(obj) = manifest.as_object() else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("SCHEMA"),
            Some(json!({ "reason": "SCHEMA" })),
        ));
    };
    if obj.get("schema").and_then(Value::as_str) != Some(E2E_MANIFEST_SCHEMA)
        || obj.get("mode").and_then(Value::as_str) != Some("mission")
    {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("SCHEMA"),
            Some(json!({ "reason": "SCHEMA" })),
        ));
    }

    let manifest_impls: Option<Vec<&str>> = obj
        .get("implementers")
        .and_then(Value::as_array)
        .and_then(|arr| arr.iter().map(Value::as_str).collect());
    let mut sorted_manifest = manifest_impls.clone().unwrap_or_default();
    sorted_manifest.sort();
    let mut sorted_enabled = implementers.to_vec();
    sorted_enabled.sort();
    if manifest_impls.is_none() || sorted_manifest != sorted_enabled {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("IMPLEMENTERS_MISMATCH"),
            Some(json!({
                "reason": "IMPLEMENTERS_MISMATCH",
                "manifest": obj.get("implementers").cloned().unwrap_or(Value::Null),
                "enabled": implementers
            })),
        ));
    }

    let Some(project) = obj.get("project").and_then(Value::as_object) else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("PROJECT"),
            Some(json!({ "reason": "PROJECT" })),
        ));
    };
    let project_id = project.get("id").and_then(Value::as_str).unwrap_or("");
    let base_commit = project
        .get("base_commit")
        .and_then(Value::as_str)
        .unwrap_or("");
    let repo = match project.get("repo") {
        Some(Value::String(s)) if !s.trim().is_empty() => Some(s.clone()),
        Some(_) => {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_INVALID",
                Some("PROJECT"),
                Some(json!({ "reason": "PROJECT" })),
            ))
        }
        None => None,
    };
    if project_id.is_empty() || !is_git_sha(base_commit) {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("PROJECT"),
            Some(json!({ "reason": "PROJECT" })),
        ));
    }

    let assignments_val = if let Some(explicit) = obj.get("assignments") {
        explicit.clone()
    } else if implementers.len() == 1 {
        json!([{
            "id": format!("{}-implementation", implementers[0]),
            "agent": implementers[0],
            "write_scope": obj.get("authorized_files").cloned().unwrap_or(Value::Null)
        }])
    } else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("ASSIGNMENTS_REQUIRED_FOR_SEVERAL_IMPLEMENTERS"),
            Some(json!({ "reason": "ASSIGNMENTS_REQUIRED_FOR_SEVERAL_IMPLEMENTERS" })),
        ));
    };

    let s0 = validate_s0_assignments(&assignments_val, implementers)?;

    if let Some(auth_files) = obj.get("authorized_files").and_then(Value::as_array) {
        let mut auth_sorted: Vec<String> = auth_files
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        auth_sorted.sort();
        let mut s0_sorted: Vec<String> = s0
            .iter()
            .flat_map(|e| e.write_scope.iter().cloned())
            .collect();
        s0_sorted.sort();
        if auth_sorted != s0_sorted {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_INVALID",
                Some("AUTHORIZED_FILES_MISMATCH"),
                Some(json!({ "reason": "AUTHORIZED_FILES_MISMATCH" })),
            ));
        }
    }

    let obj_val = obj.get("objective");
    if !plan_accepts_objective(obj_val) {
        let length = obj_val.and_then(Value::as_str).map(|s| s.chars().count());
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("OBJECTIVE"),
            Some(json!({
                "reason": "OBJECTIVE",
                "path": "objective",
                "length": length,
                "rule": "plan contract (validatePlan): 12-1200 characters, trimmed, no control characters"
            })),
        ));
    }
    let objective = obj_val.and_then(Value::as_str).unwrap_or("").to_string();

    let Some(budget) = obj.get("budget").and_then(Value::as_object) else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("MAX_REPAIRS"),
            Some(json!({
                "reason": "MAX_REPAIRS",
                "path": "budget.max_repairs",
                "value": Value::Null,
                "max": MAX_REPAIRS
            })),
        ));
    };

    let max_repairs_val = budget.get("max_repairs");
    let Some(max_repairs_u64) = max_repairs_val.and_then(Value::as_u64) else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("MAX_REPAIRS"),
            Some(json!({
                "reason": "MAX_REPAIRS",
                "path": "budget.max_repairs",
                "value": max_repairs_val.cloned().unwrap_or(Value::Null),
                "max": MAX_REPAIRS
            })),
        ));
    };
    let max_repairs = max_repairs_u64 as usize;
    if max_repairs > MAX_REPAIRS {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("MAX_REPAIRS"),
            Some(json!({
                "reason": "MAX_REPAIRS",
                "path": "budget.max_repairs",
                "value": max_repairs,
                "max": MAX_REPAIRS
            })),
        ));
    }

    let minimum = invocation_budget(implementers.len(), 0)?;
    let maximum = invocation_budget(implementers.len(), max_repairs)?;
    let max_inv_val = budget.get("max_provider_invocations");
    let Some(max_inv_u64) = max_inv_val.and_then(Value::as_u64) else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("MAX_PROVIDER_INVOCATIONS"),
            Some(json!({
                "reason": "MAX_PROVIDER_INVOCATIONS",
                "path": "budget.max_provider_invocations",
                "value": max_inv_val.cloned().unwrap_or(Value::Null),
                "min": minimum,
                "max": maximum
            })),
        ));
    };
    let max_provider_invocations = max_inv_u64 as usize;
    if max_provider_invocations < minimum || max_provider_invocations > maximum {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("MAX_PROVIDER_INVOCATIONS"),
            Some(json!({
                "reason": "MAX_PROVIDER_INVOCATIONS",
                "path": "budget.max_provider_invocations",
                "value": max_provider_invocations,
                "min": minimum,
                "max": maximum
            })),
        ));
    }

    let timeout_val = budget.get("timeout_per_invocation_ms");
    let Some(timeout_per_invocation_ms) = timeout_val.and_then(Value::as_u64) else {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("TIMEOUT"),
            Some(json!({
                "reason": "TIMEOUT",
                "path": "budget.timeout_per_invocation_ms",
                "value": timeout_val.cloned().unwrap_or(Value::Null),
                "min": TIMEOUT_MIN_MS,
                "max": TIMEOUT_MAX_MS
            })),
        ));
    };
    if !(TIMEOUT_MIN_MS..=TIMEOUT_MAX_MS).contains(&timeout_per_invocation_ms) {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("TIMEOUT"),
            Some(json!({
                "reason": "TIMEOUT",
                "path": "budget.timeout_per_invocation_ms",
                "value": timeout_per_invocation_ms,
                "min": TIMEOUT_MIN_MS,
                "max": TIMEOUT_MAX_MS
            })),
        ));
    }

    let test = parse_manifest_test_command(project.get("test_command"))?;
    let context_files = validate_context_files(obj.get("context_files"))?;
    let template = match obj.get("template") {
        None => None,
        Some(value) => {
            let t = require_exact_keys_mission(
                "MISSION_MANIFEST_INVALID",
                value,
                &["path", "output"],
                "template",
            )?;
            let path = t
                .get("path")
                .and_then(Value::as_str)
                .filter(|p| p.starts_with("plantilla/") && valid_mission_path(&format!("docs/{p}")))
                .ok_or_else(|| {
                    ContractError::mission("MISSION_MANIFEST_INVALID", Some("TEMPLATE_PATH"), None)
                })?;
            let output = t
                .get("output")
                .and_then(Value::as_str)
                .filter(|p| valid_mission_path(p))
                .ok_or_else(|| {
                    ContractError::mission(
                        "MISSION_MANIFEST_INVALID",
                        Some("TEMPLATE_OUTPUT"),
                        None,
                    )
                })?;
            Some(TemplateS0 {
                path: path.to_string(),
                output: output.to_string(),
            })
        }
    };

    Ok(S0Contract {
        assignments: s0,
        project_id: project_id.to_string(),
        repo,
        base_commit: base_commit.to_string(),
        objective,
        limits: S0Limits {
            max_provider_invocations,
            max_repairs,
            timeout_per_invocation_ms,
        },
        test,
        context_files,
        template,
    })
}

/// Validates a manifest using its own declared `implementers` list (checking that each implementer is in `MISSION_IMPLEMENTERS`).
pub fn validate_manifest(manifest: &Value) -> Result<S0Contract, ContractError> {
    let impl_arr = manifest
        .get("implementers")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            ContractError::mission(
                "MISSION_MANIFEST_INVALID",
                Some("IMPLEMENTERS_MISMATCH"),
                Some(json!({ "reason": "IMPLEMENTERS_MISMATCH" })),
            )
        })?;
    if impl_arr.is_empty() || impl_arr.len() > MISSION_IMPLEMENTERS.len() {
        return Err(ContractError::mission(
            "MISSION_MANIFEST_INVALID",
            Some("IMPLEMENTERS_MISMATCH"),
            Some(json!({ "reason": "IMPLEMENTERS_MISMATCH" })),
        ));
    }
    let mut impls: Vec<&str> = Vec::with_capacity(impl_arr.len());
    let mut seen = HashSet::new();
    for item in impl_arr {
        let Some(name) = item.as_str() else {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_INVALID",
                Some("IMPLEMENTERS_MISMATCH"),
                Some(json!({ "reason": "IMPLEMENTERS_MISMATCH" })),
            ));
        };
        if !MISSION_IMPLEMENTERS.contains(&name) || !seen.insert(name) {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_INVALID",
                Some("IMPLEMENTERS_MISMATCH"),
                Some(json!({ "reason": "IMPLEMENTERS_MISMATCH" })),
            ));
        }
        impls.push(name);
    }
    s0_from_manifest(manifest, &impls)
}

/// Checks runtime/operator parameters against an validated S0 manifest contract (Sección 3).
pub fn check_manifest_runtime_conflicts(
    s0: &S0Contract,
    head_sha: Option<&str>,
    request_objective: Option<&str>,
    configured_max_repairs: Option<usize>,
    configured_max_invocations: Option<usize>,
    configured_timeout_ms: Option<u64>,
) -> Result<(), ContractError> {
    if let Some(r) = configured_max_repairs {
        if r != s0.limits.max_repairs {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_CONFIG_CONFLICT",
                None,
                Some(json!({
                    "field": "budget.max_repairs",
                    "config": r,
                    "manifest": s0.limits.max_repairs
                })),
            ));
        }
    }
    if let Some(inv) = configured_max_invocations {
        if inv != s0.limits.max_provider_invocations {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_CONFIG_CONFLICT",
                None,
                Some(json!({
                    "field": "budget.max_provider_invocations",
                    "config": inv,
                    "manifest": s0.limits.max_provider_invocations
                })),
            ));
        }
    }
    if let Some(timeout) = configured_timeout_ms {
        if timeout != s0.limits.timeout_per_invocation_ms {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_CONFIG_CONFLICT",
                None,
                Some(json!({
                    "field": "budget.timeout_per_invocation_ms",
                    "config": timeout,
                    "manifest": s0.limits.timeout_per_invocation_ms
                })),
            ));
        }
    }
    if let Some(head) = head_sha {
        if head != s0.base_commit {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_BASE_MISMATCH",
                None,
                None,
            ));
        }
    }
    if let Some(req_obj) = request_objective {
        let norm_req = normalize_objective(req_obj);
        let norm_manifest = normalize_objective(&s0.objective);
        if norm_req != norm_manifest {
            return Err(ContractError::mission(
                "MISSION_MANIFEST_OBJECTIVE_MISMATCH",
                None,
                Some(json!({
                    "request_sha256": sha256_hex(norm_req),
                    "manifest_sha256": sha256_hex(norm_manifest)
                })),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn sample_plan() -> Value {
        json!({
            "schema": "orchestor.plan/v2",
            "objective": "Build a generic approved disposable demonstration.",
            "disposable_only": true,
            "tasks": [
                {
                    "id": "first-task",
                    "owner": "worker-a",
                    "write_scope": ["src/first/**"],
                    "depends_on": [],
                    "acceptance_criteria": ["The bounded task has a declared acceptance condition."],
                    "provider": {
                        "name": "codex",
                        "model": "offline-test-model",
                        "budget": { "timeout_ms": 1000, "context_bytes": 4096, "output_bytes": 16384 }
                    },
                    "verification_commands": [["node", "--version"]]
                },
                {
                    "id": "second-task",
                    "owner": "worker-b",
                    "write_scope": ["src/second/**"],
                    "depends_on": ["first-task"],
                    "acceptance_criteria": ["The bounded task has a declared acceptance condition."],
                    "provider": {
                        "name": "claude",
                        "model": "offline-test-model",
                        "budget": { "timeout_ms": 1000, "context_bytes": 4096, "output_bytes": 16384 }
                    },
                    "verification_commands": [["node", "--version"]]
                }
            ]
        })
    }

    fn evidence_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../evidence-mvp-real")
    }

    #[test]
    fn canonical_hashes_ignore_object_key_order() {
        let plan = sample_plan();
        let reordered = json!({
            "tasks": plan["tasks"],
            "disposable_only": true,
            "objective": plan["objective"],
            "schema": plan["schema"]
        });
        let p1 = validate_plan(&plan).expect("valid plan");
        let p2 = validate_plan(&reordered).expect("valid reordered plan");
        assert_eq!(plan_hash(&p1), plan_hash(&p2));
        assert_eq!(plan_hash_value(&plan), plan_hash_value(&reordered));
    }

    #[test]
    fn rejects_missing_dependency_references() {
        let mut plan = sample_plan();
        plan["tasks"][0]["depends_on"] = json!(["gone"]);
        let err = validate_plan(&plan).expect_err("missing dependency should fail");
        assert_eq!(err.code, "ORCH_M05B1_MISSING_DEPENDENCY");
    }

    #[test]
    fn rejects_ownership_overlap_and_protected_or_unsafe_paths() {
        let mut plan = sample_plan();
        plan["tasks"][1]["write_scope"] = json!(["src/first/file.js"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_OWNERSHIP_OVERLAP"
        );

        plan["tasks"][1]["write_scope"] = json!([".git/config"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_PROTECTED_PATH"
        );

        plan["tasks"][1]["write_scope"] = json!(["src/../secret"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_UNSAFE_PATH"
        );
    }

    #[test]
    fn rejects_identical_ownership_scopes_regardless_of_case() {
        let mut plan = sample_plan();
        plan["tasks"][1]["write_scope"] = json!(["SRC/FIRST/**"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_OWNERSHIP_OVERLAP"
        );
    }

    #[test]
    fn rejects_nested_ownership_scopes_regardless_of_case() {
        let mut plan = sample_plan();
        plan["tasks"][1]["write_scope"] = json!(["SRC/FIRST/nested/**"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_OWNERSHIP_OVERLAP"
        );
    }

    #[test]
    fn rejects_protected_policy_files_without_case_sensitive_bypasses() {
        let mut plan = sample_plan();
        plan["tasks"][1]["write_scope"] = json!(["AGENTS.md"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_PROTECTED_PATH"
        );

        plan["tasks"][1]["write_scope"] = json!(["Docs/RuLeS/**"]);
        assert_eq!(
            validate_plan(&plan).unwrap_err().code,
            "ORCH_M05B1_PROTECTED_PATH"
        );
    }

    #[test]
    fn s0_accepts_only_exact_explicit_files_no_globs_no_overlaps_allowed_roots() {
        let codex = |files: Value| {
            json!({
                "id": "codex-implementation",
                "agent": "codex",
                "write_scope": files
            })
        };
        assert!(validate_s0_assignments(
            &json!([codex(json!([
                "src/agent-history.js",
                "tests/agent-history.test.js"
            ]))]),
            &["codex"]
        )
        .is_ok());

        let err =
            validate_s0_assignments(&json!([codex(json!(["src/**", "tests/**"]))]), &["codex"])
                .unwrap_err();
        assert_eq!(err.code, "MISSION_S0_INVALID");
        assert_eq!(err.reason.as_deref(), Some("INVALID_PATH"));

        let err =
            validate_s0_assignments(&json!([codex(json!(["src/"]))]), &["codex"]).unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("INVALID_PATH"));

        let err = validate_s0_assignments(&json!([codex(json!(["package.json"]))]), &["codex"])
            .unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("INVALID_PATH"));

        let err = validate_s0_assignments(&json!([codex(json!([]))]), &["codex"]).unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("COUNT"));

        let err = validate_s0_assignments(
            &json!([{ "id": "codex-implementation", "agent": "claude", "write_scope": ["src/a.js"] }]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("INVALID_AGENT"));

        let err = validate_s0_assignments(
            &json!([
                codex(json!(["src/a.js"])),
                { "id": "codex-implementation", "agent": "antigravity", "write_scope": ["tests/a.test.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("DUPLICATE_ID"));

        let err = validate_s0_assignments(
            &json!([
                codex(json!(["src/a.js"])),
                { "id": "agy", "agent": "antigravity", "write_scope": ["src/a.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("OVERLAP"));

        let err = validate_s0_assignments(
            &json!([codex(json!(["src/a.js"]))]),
            &["codex", "antigravity"],
        )
        .unwrap_err();
        assert_eq!(
            err.reason.as_deref(),
            Some("IMPLEMENTER_WITHOUT_ASSIGNMENT")
        );

        let err = validate_s0_assignments(
            &json!([{
                "id": "codex-implementation",
                "agent": "codex",
                "write_scope": ["src/a.js"],
                "note": "x"
            }]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("UNEXPECTED_KEYS"));

        assert!(!valid_mission_path("tests/.hidden.js"));
        assert!(valid_mission_path("src/a/b.js"));
        assert!(valid_mission_path("workflows/facturas.json"));
        assert!(valid_mission_path("docs/logica-negocio.md"));
        assert!(!valid_mission_path("workflows/../package.json"));
    }

    #[test]
    fn validates_real_e2e_manifest_006_and_rejects_broken_variants() {
        let raw_006 = std::fs::read_to_string(evidence_dir().join("E2E_MANIFEST_006.json"))
            .expect("read E2E_MANIFEST_006.json");
        let manifest_006: Value = serde_json::from_str(&raw_006).expect("parse manifest 006");

        let s0 = s0_from_manifest(&manifest_006, &["codex", "antigravity"])
            .expect("manifest 006 should be valid");
        assert_eq!(
            s0.project_id,
            "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b"
        );
        assert_eq!(s0.base_commit, "caec839121f9b42d26e71f454929ef7ea3673f12");
        assert_eq!(s0.assignments.len(), 2);
        assert_eq!(s0.assignments[0].id, "codex-events");
        assert_eq!(s0.assignments[0].agent, "codex");
        assert_eq!(
            s0.assignments[0].write_scope,
            vec![
                "src/mission-control-events.js",
                "tests/mission-control-events.test.js"
            ]
        );
        assert_eq!(s0.assignments[1].id, "antigravity-insights");
        assert_eq!(s0.assignments[1].agent, "antigravity");
        assert_eq!(
            s0.assignments[1].write_scope,
            vec!["src/run-insights.js", "tests/run-insights.test.js"]
        );
        assert_eq!(invocation_budget(2, 2).unwrap(), 10);
        assert_eq!(invocation_budget(1, 0).unwrap(), 3);
        assert_eq!(invocation_budget(1, 2).unwrap(), 7);
        assert_eq!(
            s0.limits,
            S0Limits {
                max_provider_invocations: 10,
                max_repairs: 2,
                timeout_per_invocation_ms: 900_000,
            }
        );
        assert_eq!(s0.test, default_test_contract());
        assert_eq!(validate_manifest(&manifest_006).unwrap(), s0);

        // Rejects manifest 005 (1406-char objective)
        let raw_005 = std::fs::read_to_string(evidence_dir().join("E2E_MANIFEST_005.json"))
            .expect("read E2E_MANIFEST_005.json");
        let manifest_005: Value = serde_json::from_str(&raw_005).expect("parse manifest 005");
        let err_005 =
            s0_from_manifest(&manifest_005, &["codex", "antigravity"]).expect_err("005 must fail");
        assert_eq!(err_005.code, "MISSION_MANIFEST_INVALID");
        assert_eq!(err_005.reason.as_deref(), Some("OBJECTIVE"));

        // Broken variant 1: implementers mismatch
        let err = s0_from_manifest(&manifest_006, &["codex"]).unwrap_err();
        assert_eq!(err.reason.as_deref(), Some("IMPLEMENTERS_MISMATCH"));

        // Broken variant 2: max_repairs > 2
        let mut m = manifest_006.clone();
        m["budget"]["max_repairs"] = json!(3);
        assert_eq!(
            s0_from_manifest(&m, &["codex", "antigravity"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("MAX_REPAIRS")
        );

        // Broken variant 3: max_provider_invocations out of bounds (min 4, max 10 for 2 implementers)
        let mut m = manifest_006.clone();
        m["budget"]["max_provider_invocations"] = json!(11);
        assert_eq!(
            s0_from_manifest(&m, &["codex", "antigravity"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("MAX_PROVIDER_INVOCATIONS")
        );
        m["budget"]["max_provider_invocations"] = json!(3);
        assert_eq!(
            s0_from_manifest(&m, &["codex", "antigravity"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("MAX_PROVIDER_INVOCATIONS")
        );

        // Broken variant 4: wildcard in assignment
        let mut m = manifest_006.clone();
        m["assignments"][0]["write_scope"] = json!(["src/**"]);
        let err = s0_from_manifest(&m, &["codex", "antigravity"]).unwrap_err();
        assert_eq!(err.code, "MISSION_S0_INVALID");
        assert_eq!(err.reason.as_deref(), Some("INVALID_PATH"));

        // Broken variant 5: authorized_files mismatch
        let mut m = manifest_006.clone();
        m["authorized_files"] = json!(["src/mission-control-events.js"]);
        assert_eq!(
            s0_from_manifest(&m, &["codex", "antigravity"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("AUTHORIZED_FILES_MISMATCH")
        );

        // Broken variant 6: disallowed test_command
        let mut m = manifest_006.clone();
        m["project"]["test_command"] = json!("npm test && curl example.invalid");
        assert_eq!(
            s0_from_manifest(&m, &["codex", "antigravity"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("TEST_COMMAND")
        );

        // Broken variant 7: runtime/operator conflicts (base_commit, objective, max_repairs)
        assert_eq!(
            check_manifest_runtime_conflicts(&s0, Some(&"a".repeat(40)), None, None, None, None)
                .unwrap_err()
                .code,
            "MISSION_MANIFEST_BASE_MISMATCH"
        );
        assert_eq!(
            check_manifest_runtime_conflicts(
                &s0,
                None,
                Some("Different objective"),
                None,
                None,
                None
            )
            .unwrap_err()
            .code,
            "MISSION_MANIFEST_OBJECTIVE_MISMATCH"
        );
        assert_eq!(
            check_manifest_runtime_conflicts(&s0, None, None, Some(1), None, None)
                .unwrap_err()
                .code,
            "MISSION_MANIFEST_CONFIG_CONFLICT"
        );
        assert!(check_manifest_runtime_conflicts(
            &s0,
            Some(&s0.base_commit),
            Some(&format!("  {} \n ", s0.objective)),
            Some(2),
            Some(10),
            Some(900_000)
        )
        .is_ok());
    }

    #[test]
    fn context_path_validation_and_allowed_roots() {
        assert!(valid_context_path("src/app.js"));
        assert!(valid_context_path("tests/app.test.js"));
        assert!(valid_context_path("workflows/build.json"));
        assert!(valid_context_path("docs/spec.md"));
        assert!(valid_context_path("plantilla/index.html"));
        assert!(valid_context_path("plantilla/sub/assets/style.css"));

        // Disallowed roots
        assert!(!valid_context_path("package.json"));
        assert!(!valid_context_path("node_modules/dep/index.js"));
        assert!(!valid_context_path("target/debug/app"));
        assert!(!valid_context_path("config/default.json"));
        assert!(!valid_context_path("/plantilla/index.html"));

        // Disallowed formats: trailing slash, wildcards, relative traversal, hidden
        assert!(!valid_context_path("plantilla/"));
        assert!(!valid_context_path("plantilla/*.html"));
        assert!(!valid_context_path("plantilla/test?.js"));
        assert!(!valid_context_path("plantilla/[abc].txt"));
        assert!(!valid_context_path("plantilla/{a,b}.txt"));
        assert!(!valid_context_path("plantilla/../secret.txt"));
        assert!(!valid_context_path("src/./index.js"));
        assert!(!valid_context_path("docs/.hidden.md"));
        assert!(!valid_context_path(""));
    }

    #[test]
    fn validate_context_files_handles_optional_bounds_and_duplicates() {
        // Optional: None and Null
        assert_eq!(validate_context_files(None).unwrap(), Vec::<String>::new());
        assert_eq!(
            validate_context_files(Some(&Value::Null)).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            validate_context_files(Some(&json!([]))).unwrap(),
            Vec::<String>::new()
        );

        // Valid array sorted
        let valid = json!(["plantilla/b.html", "plantilla/a.html", "docs/notes.md"]);
        assert_eq!(
            validate_context_files(Some(&valid)).unwrap(),
            vec!["docs/notes.md", "plantilla/a.html", "plantilla/b.html"]
        );

        // Not an array
        let err_type = validate_context_files(Some(&json!("plantilla/index.html"))).unwrap_err();
        assert_eq!(err_type.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err_type.reason.as_deref(), Some("NOT_AN_ARRAY"));

        // Max 8 files
        let nine_files = json!([
            "plantilla/1.html",
            "plantilla/2.html",
            "plantilla/3.html",
            "plantilla/4.html",
            "plantilla/5.html",
            "plantilla/6.html",
            "plantilla/7.html",
            "plantilla/8.html",
            "plantilla/9.html"
        ]);
        let err_count = validate_context_files(Some(&nine_files)).unwrap_err();
        assert_eq!(err_count.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err_count.reason.as_deref(), Some("COUNT"));

        // Non-string element
        let non_str = json!(["plantilla/1.html", 42]);
        let err_elem = validate_context_files(Some(&non_str)).unwrap_err();
        assert_eq!(err_elem.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err_elem.reason.as_deref(), Some("INVALID_PATH"));

        // Disallowed path
        let bad_path = json!(["plantilla/../package.json"]);
        let err_path = validate_context_files(Some(&bad_path)).unwrap_err();
        assert_eq!(err_path.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err_path.reason.as_deref(), Some("INVALID_PATH"));

        // Duplicates
        let dups = json!(["plantilla/index.html", "plantilla/index.html"]);
        let err_dup = validate_context_files(Some(&dups)).unwrap_err();
        assert_eq!(err_dup.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err_dup.reason.as_deref(), Some("DUPLICATE"));
    }

    #[test]
    fn s0_from_manifest_parses_and_validates_context_files() {
        let raw_006 = std::fs::read_to_string(evidence_dir().join("E2E_MANIFEST_006.json"))
            .expect("read E2E_MANIFEST_006.json");
        let manifest_006: Value = serde_json::from_str(&raw_006).expect("parse manifest 006");

        // Without context_files -> defaults to empty vec
        let s0 = s0_from_manifest(&manifest_006, &["codex", "antigravity"]).unwrap();
        assert_eq!(s0.context_files, Vec::<String>::new());

        // With valid context_files
        let mut m_valid = manifest_006.clone();
        m_valid["context_files"] = json!(["plantilla/index.html", "docs/architecture.md"]);
        let s0_valid = s0_from_manifest(&m_valid, &["codex", "antigravity"]).unwrap();
        assert_eq!(
            s0_valid.context_files,
            vec!["docs/architecture.md", "plantilla/index.html"]
        );

        // With invalid context_files
        let mut m_invalid = manifest_006.clone();
        m_invalid["context_files"] = json!(["package.json"]);
        let err = s0_from_manifest(&m_invalid, &["codex", "antigravity"]).unwrap_err();
        assert_eq!(err.code, "MISSION_CONTEXT_FILES_INVALID");
        assert_eq!(err.reason.as_deref(), Some("INVALID_PATH"));
    }
}
