use crate::contracts::{
    default_test_contract, isolated_test_contract, sha256_hex, vitest_single_test_contract,
    ContractError, S0Assignment, TestContract, MISSION_SCHEMA,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

pub const AUDIT_VERDICTS: &[&str] = &["PASS", "REPAIR", "BLOCK"];

pub fn single_test_contract(script: &str) -> Option<TestContract> {
    if script == default_test_contract().script {
        Some(default_test_contract())
    } else if script == vitest_single_test_contract().script {
        Some(vitest_single_test_contract())
    } else {
        None
    }
}

pub fn isolatable_test_contract(contract: Option<&TestContract>) -> bool {
    let Some(c) = contract else {
        return false;
    };
    let allowed = [
        default_test_contract(),
        isolated_test_contract(),
        vitest_single_test_contract(),
    ];
    allowed.iter().any(|entry| {
        entry.runner == c.runner
            && entry.command == c.command
            && entry.args == c.args
            && entry.child_processes == c.child_processes
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CandidateFileEntry {
    pub path: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
}

pub fn manifest_sha256(files: &[CandidateFileEntry]) -> String {
    let joined = files
        .iter()
        .map(|f| format!("{}\0{}", f.path, f.sha256))
        .collect::<Vec<_>>()
        .join("\n");
    sha256_hex(joined.as_bytes())
}

// ============================================================================
// Strict JSON Extraction (`server/mission-orchestration.mjs`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedJson {
    pub value: Value,
    pub shape: String,
}

fn invalid_json(reason: &str, extra: Option<Value>) -> ContractError {
    let mut map = Map::new();
    map.insert("reason".to_string(), Value::String(reason.to_string()));
    if let Some(Value::Object(ext)) = extra {
        for (k, v) in ext {
            map.insert(k, v);
        }
    }
    ContractError::mission(
        "MISSION_JSON_INVALID",
        Some(reason),
        Some(Value::Object(map)),
    )
}

fn parse_object(text: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(text).ok()?;
    if v.is_object() {
        Some(v)
    } else {
        None
    }
}

fn in_value_position(body: &str, start: usize) -> bool {
    let prefix = body[..start].trim_end();
    if prefix.ends_with('[') || prefix.ends_with('{') || prefix.ends_with(',') {
        return true;
    }
    if let Some(before_colon) = prefix.strip_suffix(':') {
        if before_colon.trim_end().ends_with('"') {
            return true;
        }
    }
    false
}

fn contains_json_object(text: &str) -> bool {
    let mut start_opt = text.find('{');
    while let Some(start) = start_opt {
        let mut depth = 0i32;
        for (offset, ch) in text[start..].char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    let candidate = &text[start..=start + offset];
                    if let Some(v) = parse_object(candidate) {
                        if !v.as_object().unwrap().is_empty() {
                            return true;
                        }
                    }
                    break;
                }
            }
        }
        start_opt = text[start + 1..].find('{').map(|i| start + 1 + i);
    }
    false
}

fn find_json_fences(body: &str) -> Vec<(usize, usize, String)> {
    // Matches /```json[ \t]*\n([\s\S]*?)\n```/g
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(rel) = body[pos..].find("```json") {
        let start = pos + rel;
        let after_tag = start + 7;
        let Some(nl_rel) = body[after_tag..].find('\n') else {
            break;
        };
        let header_ws = &body[after_tag..after_tag + nl_rel];
        if !header_ws.chars().all(|c| c == ' ' || c == '\t') {
            pos = after_tag;
            continue;
        }
        let content_start = after_tag + nl_rel + 1;
        if let Some(close_rel) = body[content_start..].find("\n```") {
            let content_end = content_start + close_rel;
            let full_end = content_end + 4;
            out.push((
                start,
                full_end,
                body[content_start..content_end].to_string(),
            ));
            pos = full_end;
        } else {
            break;
        }
    }
    out
}

pub fn extract_json_object_with_shape(text: &str) -> Result<ExtractedJson, ContractError> {
    if text.trim().is_empty() {
        return Err(invalid_json("EMPTY", None));
    }
    if text.len() > 200_000 {
        return Err(invalid_json(
            "TOO_LARGE",
            Some(json!({ "length": text.len() })),
        ));
    }
    let body = text.replace("\r\n", "\n").replace('\r', "\n");
    let body = body.trim();

    // Un objeto JSON completo y válido cuyo texto contiene ``` dentro de sus strings
    // (p. ej. instrucciones con bloques de código) es una respuesta cruda, no un bloque con fences.
    if body.starts_with('{') {
        if let Some(whole) = parse_object(body) {
            return Ok(ExtractedJson {
                value: whole,
                shape: "json".to_string(),
            });
        }
    }

    let fences = find_json_fences(body);
    if fences.len() > 1 {
        return Err(invalid_json(
            "MULTIPLE_FENCED_BLOCKS",
            Some(json!({ "blocks": fences.len() })),
        ));
    }
    if fences.len() == 1 {
        let (f_start, f_end, inner) = &fences[0];
        let preamble = &body[..*f_start];
        let after = &body[*f_end..];
        if !after.trim().is_empty() {
            return Err(invalid_json(
                "TRAILING_TEXT",
                Some(json!({ "after_length": after.trim().len() })),
            ));
        }
        if contains_json_object(preamble) {
            return Err(invalid_json("AMBIGUOUS_OBJECTS", None));
        }
        let Some(value) = parse_object(inner) else {
            let reason = if inner.trim_start().starts_with('[') {
                "NOT_AN_OBJECT"
            } else {
                "INCOMPLETE_JSON"
            };
            return Err(invalid_json(reason, None));
        };
        return Ok(ExtractedJson {
            value,
            shape: "fenced_json".to_string(),
        });
    }

    if body.contains("```") {
        return Err(invalid_json("UNCLOSED_FENCE", None));
    }
    if body.starts_with('[') {
        let reason = if parse_object(&format!("{{\"v\":{body}}}")).is_some() {
            "NOT_AN_OBJECT"
        } else {
            "INCOMPLETE_JSON"
        };
        return Err(invalid_json(reason, None));
    }
    if !body.contains('{') {
        return Err(invalid_json("NO_JSON", None));
    }
    if let Some(whole) = parse_object(body) {
        return Ok(ExtractedJson {
            value: whole,
            shape: "json".to_string(),
        });
    }
    if !body.ends_with('}') {
        if let Some(last) = body.rfind('}') {
            let mut start_opt = body.find('{');
            while let Some(start) = start_opt {
                if start >= last {
                    break;
                }
                if !in_value_position(body, start) && parse_object(&body[start..=last]).is_some() {
                    return Err(invalid_json(
                        "TRAILING_TEXT",
                        Some(json!({ "after_length": body.len() - last - 1 })),
                    ));
                }
                start_opt = body[start + 1..].find('{').map(|i| start + 1 + i);
            }
        }
        return Err(invalid_json("INCOMPLETE_JSON", None));
    }

    let mut start_opt = body.find('{');
    while let Some(start) = start_opt {
        if let Some(value) = parse_object(&body[start..]) {
            if in_value_position(body, start) {
                return Err(invalid_json("INCOMPLETE_JSON", None));
            }
            if contains_json_object(&body[..start]) {
                return Err(invalid_json("AMBIGUOUS_OBJECTS", None));
            }
            return Ok(ExtractedJson {
                value,
                shape: if start == 0 {
                    "json".to_string()
                } else {
                    "preamble_json".to_string()
                },
            });
        }
        start_opt = body[start + 1..].find('{').map(|i| start + 1 + i);
    }

    Err(invalid_json("INCOMPLETE_JSON", None))
}

pub fn extract_json_object(text: &str) -> Result<Value, ContractError> {
    Ok(extract_json_object_with_shape(text)?.value)
}

// ============================================================================
// Exact-Key & String Helpers (`server/mission-orchestration.mjs`)
// ============================================================================

fn require_exact_keys<'a>(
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

fn require_string<'a>(
    code: &str,
    value: Option<&'a Value>,
    path: &str,
    limit: usize,
) -> Result<&'a str, ContractError> {
    let Some(s) = value.and_then(Value::as_str) else {
        return Err(ContractError::mission(
            code,
            Some("WRONG_TYPE"),
            Some(json!({
                "reason": "WRONG_TYPE",
                "path": path,
                "expected": "string"
            })),
        ));
    };
    if s.trim().is_empty() {
        return Err(ContractError::mission(
            code,
            Some("EMPTY"),
            Some(json!({
                "reason": "EMPTY",
                "path": path
            })),
        ));
    }
    let len = s.chars().count();
    if len > limit {
        return Err(ContractError::mission(
            code,
            Some("TOO_LONG"),
            Some(json!({
                "reason": "TOO_LONG",
                "path": path,
                "limit": limit,
                "length": len
            })),
        ));
    }
    Ok(s)
}

// ============================================================================
// Supervisor & Auditor Schemas, Prompts & Parsers (`server/mission-orchestration.mjs`)
// ============================================================================

pub fn supervisor_schema(s0: &[S0Assignment]) -> Result<Value, ContractError> {
    if s0.is_empty() {
        return Err(ContractError::mission("MISSION_S0_REQUIRED", None, None));
    }
    let ids: Vec<String> = s0.iter().map(|e| e.id.clone()).collect();
    Ok(json!({
        "type": "object",
        "properties": {
            "assignments": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "assignment_id": { "type": "string", "enum": ids },
                        "instructions": { "type": "string" }
                    },
                    "required": ["assignment_id", "instructions"],
                    "additionalProperties": false
                }
            },
            "integration_notes": { "type": "string" }
        },
        "required": ["assignments", "integration_notes"],
        "additionalProperties": false
    }))
}

pub fn audit_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "verdict": { "type": "string", "enum": AUDIT_VERDICTS },
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "file": { "type": "string" },
                        "problem": { "type": "string" },
                        "fix": { "type": "string" }
                    },
                    "required": ["file", "problem", "fix"],
                    "additionalProperties": false
                }
            }
        },
        "required": ["verdict", "findings"],
        "additionalProperties": false
    })
}

pub fn supervisor_example(s0: &[S0Assignment]) -> Value {
    let assignments: Vec<Value> = s0
        .iter()
        .map(|entry| {
            json!({
                "assignment_id": entry.id,
                "instructions": "Technical instructions for this assignment, limited to its files, naming the exports other files rely on."
            })
        })
        .collect();
    json!({
        "assignments": assignments,
        "integration_notes": "Any explanation, rationale or note about the plan."
    })
}

pub fn acceptance_instruction(acceptance: &str) -> Result<String, ContractError> {
    let contract = if acceptance == default_test_contract().command {
        default_test_contract()
    } else if acceptance == isolated_test_contract().command {
        isolated_test_contract()
    } else {
        return Err(ContractError::mission(
            "MISSION_ACCEPTANCE_REQUIRED",
            None,
            Some(json!({ "value": acceptance })),
        ));
    };
    Ok(format!(
        "Acceptance (S0 contract \"{}\", fixed): ORCHESTOR itself runs `node {}` on the integrated candidate, directly with the Node binary and never through npm, in its isolated test sandbox. Agents must not run tests, npm, package.json scripts or any other command; write tests as node:test files only.",
        contract.command,
        contract.args.join(" ")
    ))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextFileContent {
    pub path: String,
    pub sha256: String,
    pub content: String,
}

pub fn format_context_files_block(files: &[ContextFileContent]) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    let mut parts = vec!["Read-only reference material from repository base commit:".to_string()];
    for f in files {
        parts.push(format!(
            "--- BEGIN READ-ONLY FILE: {} (sha256: {}) ---\n{}\n--- END READ-ONLY FILE: {} ---",
            f.path, f.sha256, f.content, f.path
        ));
    }
    Some(parts.join("\n\n"))
}

#[derive(Debug, Clone)]
pub struct SupervisorPromptOptions<'a> {
    pub objective: &'a str,
    pub assignments: &'a [S0Assignment],
    pub files: &'a [String],
    pub acceptance: &'a str,
    pub provider: &'a str,
    pub context_files: &'a [ContextFileContent],
}

pub fn supervisor_prompt(opts: &SupervisorPromptOptions<'_>) -> Result<String, ContractError> {
    let accepted = acceptance_instruction(opts.acceptance)?;
    let pre_auth: Vec<Value> = opts
        .assignments
        .iter()
        .map(|entry| {
            json!({
                "assignment_id": entry.id,
                "agent": entry.agent,
                "files": entry.write_scope
            })
        })
        .collect();
    let files_slice: Vec<&String> = opts.files.iter().take(200).collect();
    let ids_list = opts
        .assignments
        .iter()
        .map(|e| serde_json::to_string(&e.id).unwrap_or_default())
        .collect::<Vec<_>>()
        .join(", ");

    let mut lines = vec![
        format!(
            "You are {} Supervisor for ORCHESTOR. Write the technical instructions of one small programming mission; do not edit anything.",
            opts.provider
        ),
        "The operator has already fixed (S0) which agent works on which files. You cannot choose agents, split or add files, or change permissions: you only write instructions for the pre-authorized assignments below.".to_string(),
        format!("Objective: {}", opts.objective),
        format!(
            "Pre-authorized assignments (fixed by ORCHESTOR): {}",
            serde_json::to_string(&pre_auth).unwrap_or_default()
        ),
        format!(
            "Existing repository files: {}.",
            serde_json::to_string(&files_slice).unwrap_or_default()
        ),
        "For each assignment, give self-contained technical instructions limited to its files, naming the exports or behaviour other files rely on.".to_string(),
    ];

    if opts.provider == "Gravity Orquesta" {
        lines.push(
            "For each assignment, keep instructions to 2–4 concise sentences. Keep integration_notes empty."
                .to_string(),
        );
    }

    if let Some(block) = format_context_files_block(opts.context_files) {
        lines.push(block);
    }

    lines.extend([
        accepted,
        "Output contract (strict: ORCHESTOR rejects the reply if any key is missing or any other key appears, at any level):".to_string(),
        format!(
            "- top level: exactly the keys \"assignments\" (array with exactly one entry per pre-authorized assignment, {} in total) and \"integration_notes\" (string, at most 4000 characters);",
            opts.assignments.len()
        ),
        format!(
            "- each entry: exactly the keys \"assignment_id\" (one of: {ids_list}, each used once) and \"instructions\" (string, at most 6000 characters);"
        ),
        "- no other property anywhere (no agent, write_scope, files, notes, ids or metadata fields): write every explanation inside \"integration_notes\".".to_string(),
        format!(
            "Minimal valid example (shape only): {}",
            serde_json::to_string(&supervisor_example(opts.assignments)).unwrap_or_default()
        ),
        "Reply with the JSON object only: no prose before or after it and no Markdown fence.".to_string(),
    ]);

    Ok(lines.join("\n"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedAssignment {
    pub id: String,
    pub agent: String,
    pub write_scope: Vec<String>,
    pub instructions: String,
}

pub type SupervisorTask = PlannedAssignment;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SupervisorRawPlan {
    pub tasks: Vec<Value>,
    #[serde(default)]
    pub integration_notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedSupervisorPlan {
    pub schema: String,
    pub assignments: Vec<PlannedAssignment>,
    pub integration_notes: String,
    pub plan_sha256: String,
    #[serde(default)]
    pub tasks_by_agent: BTreeMap<String, PlannedAssignment>,
    #[serde(default)]
    pub plan: Option<crate::contracts::Plan>,
    #[serde(default)]
    pub raw: Option<SupervisorRawPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModelMap {
    pub codex: String,
    pub antigravity: String,
    pub timeout_ms: u64,
}

pub fn parse_supervisor_plan(
    text: &str,
    s0: &[S0Assignment],
) -> Result<ParsedSupervisorPlan, ContractError> {
    if s0.is_empty() {
        return Err(ContractError::mission("MISSION_S0_REQUIRED", None, None));
    }
    let value = extract_json_object(text)?;
    let obj = require_exact_keys(
        "SUPERVISOR_PLAN_INVALID",
        &value,
        &["assignments", "integration_notes"],
        "",
    )?;

    let Some(assignments_arr) = obj.get("assignments").and_then(Value::as_array) else {
        return Err(ContractError::mission(
            "SUPERVISOR_PLAN_INVALID",
            Some("NOT_AN_ARRAY"),
            Some(json!({ "reason": "NOT_AN_ARRAY", "path": "assignments" })),
        ));
    };
    if assignments_arr.len() > 12 {
        return Err(ContractError::mission(
            "SUPERVISOR_PLAN_INVALID",
            Some("TOO_LONG"),
            Some(json!({
                "reason": "TOO_LONG",
                "path": "assignments",
                "limit": 12,
                "length": assignments_arr.len()
            })),
        ));
    }

    let Some(notes_str) = obj.get("integration_notes").and_then(Value::as_str) else {
        return Err(ContractError::mission(
            "SUPERVISOR_PLAN_INVALID",
            Some("WRONG_TYPE"),
            Some(json!({
                "reason": "WRONG_TYPE",
                "path": "integration_notes",
                "expected": "string"
            })),
        ));
    };
    let notes_len = notes_str.chars().count();
    if notes_len > 4000 {
        return Err(ContractError::mission(
            "SUPERVISOR_PLAN_INVALID",
            Some("TOO_LONG"),
            Some(json!({
                "reason": "TOO_LONG",
                "path": "integration_notes",
                "limit": 4000,
                "length": notes_len
            })),
        ));
    }

    let allowed_ids: Vec<String> = s0.iter().map(|e| e.id.clone()).collect();
    let by_id: HashSet<&str> = s0.iter().map(|e| e.id.as_str()).collect();
    let mut instructions: BTreeMap<String, String> = BTreeMap::new();

    for (index, entry) in assignments_arr.iter().enumerate() {
        let path = format!("assignments[{index}]");
        let entry_obj = require_exact_keys(
            "SUPERVISOR_PLAN_INVALID",
            entry,
            &["assignment_id", "instructions"],
            &path,
        )?;
        let aid_val = entry_obj.get("assignment_id");
        let aid_str = aid_val.and_then(Value::as_str).unwrap_or("");
        if !by_id.contains(aid_str) {
            return Err(ContractError::mission(
                "SUPERVISOR_PLAN_ASSIGNMENT",
                Some("UNKNOWN_ID"),
                Some(json!({
                    "reason": "UNKNOWN_ID",
                    "path": format!("{path}.assignment_id"),
                    "value": aid_val.cloned().unwrap_or(Value::Null),
                    "allowed": allowed_ids
                })),
            ));
        }
        if instructions.contains_key(aid_str) {
            return Err(ContractError::mission(
                "SUPERVISOR_PLAN_ASSIGNMENT",
                Some("DUPLICATE_ID"),
                Some(json!({
                    "reason": "DUPLICATE_ID",
                    "path": format!("{path}.assignment_id"),
                    "value": aid_str
                })),
            ));
        }
        let instr = require_string(
            "SUPERVISOR_PLAN_INSTRUCTIONS",
            entry_obj.get("instructions"),
            &format!("{path}.instructions"),
            6000,
        )?;
        instructions.insert(aid_str.to_string(), instr.trim().to_string());
    }

    let missing: Vec<String> = s0
        .iter()
        .filter(|e| !instructions.contains_key(&e.id))
        .map(|e| e.id.clone())
        .collect();
    if !missing.is_empty() {
        return Err(ContractError::mission(
            "SUPERVISOR_PLAN_ASSIGNMENT",
            Some("MISSING_ID"),
            Some(json!({
                "reason": "MISSING_ID",
                "path": "assignments",
                "keys": missing
            })),
        ));
    }

    let planned: Vec<PlannedAssignment> = s0
        .iter()
        .map(|entry| PlannedAssignment {
            id: entry.id.clone(),
            agent: entry.agent.clone(),
            write_scope: entry.write_scope.clone(),
            instructions: instructions.get(&entry.id).cloned().unwrap_or_default(),
        })
        .collect();

    let mut tasks_by_agent = BTreeMap::new();
    for p in &planned {
        tasks_by_agent.insert(p.agent.clone(), p.clone());
    }

    let plan_sha256 = sha256_hex(
        serde_json::to_string(&planned)
            .unwrap_or_default()
            .as_bytes(),
    );

    Ok(ParsedSupervisorPlan {
        schema: MISSION_SCHEMA.to_string(),
        assignments: planned,
        integration_notes: notes_str.trim().to_string(),
        plan_sha256,
        tasks_by_agent,
        plan: None,
        raw: None,
    })
}

pub fn implementer_prompt(
    objective: &str,
    assignment: &PlannedAssignment,
    worktree: &str,
    acceptance: &str,
    context_files: &[ContextFileContent],
) -> Result<String, ContractError> {
    let accepted = acceptance_instruction(acceptance)?;
    let mut lines = vec![
        format!(
            "You are the {} implementer of an ORCHESTOR mission, working in the isolated Git worktree {}.",
            assignment.agent, worktree
        ),
        format!("Mission objective: {objective}"),
        format!(
            "Your instructions from the Supervisor: {}",
            assignment.instructions
        ),
        format!(
            "You may create or modify ONLY these files: {}. Do not touch any other path, do not delete files, do not commit, do not install packages.",
            assignment.write_scope.join(", ")
        ),
        "Rely only on the interfaces named in your instructions.".to_string(),
    ];
    if let Some(block) = format_context_files_block(context_files) {
        lines.push(block);
    }
    lines.push(accepted);
    Ok(lines.join("\n"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AuditFinding {
    pub file: String,
    #[serde(default)]
    pub problem: String,
    #[serde(default)]
    pub fix: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TestReportSummary {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub command: String,
    pub exit_code: Option<i32>,
    pub total: Option<u64>,
    pub passed: Option<u64>,
    pub failed: Option<u64>,
    pub output: String,
}

pub type AuditTestSummary = TestReportSummary;

pub fn repair_prompt(
    objective: &str,
    assignment: &PlannedAssignment,
    findings: &[AuditFinding],
    test_report: Option<&TestReportSummary>,
    acceptance: &str,
    castor_guide: &str,
    context_files: &[ContextFileContent],
) -> Result<String, ContractError> {
    let accepted = acceptance_instruction(acceptance)?;
    let exit_str = test_report
        .and_then(|t| t.exit_code)
        .map(|c| c.to_string())
        .unwrap_or_else(|| "n/a".to_string());
    let passed_str = test_report
        .and_then(|t| t.passed)
        .map(|c| c.to_string())
        .unwrap_or_else(|| "n/a".to_string());
    let total_str = test_report
        .and_then(|t| t.total)
        .map(|c| c.to_string())
        .unwrap_or_else(|| "n/a".to_string());

    let mut lines = vec![
        format!("Repair your part of the ORCHESTOR mission. Objective: {objective}"),
        format!(
            "You may modify ONLY: {}. Do not commit.",
            assignment.write_scope.join(", ")
        ),
        format!(
            "Independent audit findings for your files: {}",
            serde_json::to_string(findings).unwrap_or_default()
        ),
        format!(
            "Deterministic test result of the integrated candidate: exit {exit_str}, {passed_str}/{total_str} passed."
        ),
    ];

    if let Some(tr) = test_report {
        if !tr.output.is_empty() {
            let tail: String = tr
                .output
                .chars()
                .rev()
                .take(3000)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            lines.push(format!("Test output tail:\n{tail}"));
        }
    }
    if !castor_guide.is_empty() {
        lines.push(castor_guide.to_string());
    }
    if let Some(block) = format_context_files_block(context_files) {
        lines.push(block);
    }
    lines.push(accepted);
    Ok(lines.join("\n"))
}

#[derive(Debug, Clone)]
pub struct AuditorPromptCandidate<'a> {
    pub candidate_sha: &'a str,
    pub base_sha: &'a str,
    pub files: &'a [CandidateFileEntry],
    pub scope_ok: bool,
    pub scope_violations: &'a [Value],
    pub diff: &'a str,
    pub diff_sha256: &'a str,
}

pub fn auditor_prompt(
    objective: &str,
    plan: &ParsedSupervisorPlan,
    candidate: &AuditorPromptCandidate<'_>,
    tests: &TestReportSummary,
    provider: &str,
) -> String {
    let approved: Vec<Value> = plan
        .assignments
        .iter()
        .map(|a| {
            json!({
                "agent": a.agent,
                "write_scope": a.write_scope
            })
        })
        .collect();
    let scope_desc = if candidate.scope_ok {
        "clean".to_string()
    } else {
        format!(
            "violations {}",
            serde_json::to_string(candidate.scope_violations).unwrap_or_default()
        )
    };
    let diff_clip: String = candidate.diff.chars().take(40_000).collect();

    [
        format!("You are {provider} Auditor for ORCHESTOR, in a fresh session with read-only tools. You did not write this code. Do not edit anything."),
        format!("Mission objective: {objective}"),
        format!(
            "Approved assignments (contract): {}",
            serde_json::to_string(&approved).unwrap_or_default()
        ),
        format!(
            "Candidate commit {} on base {}; file SHA-256: {}",
            candidate.candidate_sha,
            candidate.base_sha,
            serde_json::to_string(candidate.files).unwrap_or_default()
        ),
        format!(
            "Engine scope audit: {scope_desc}. Deterministic tests: exit {:?}, {:?}/{:?} passed.",
            tests.exit_code, tests.passed, tests.total
        ),
        format!("Diff (sha256 {}):\n{diff_clip}", candidate.diff_sha256),
        "Check that the change implements the objective, respects the contract scopes, and that the tests are meaningful.".to_string(),
        "Output contract (strict: ORCHESTOR rejects the audit if any key is missing or any other key appears, at any level):".to_string(),
        "- top level: exactly the keys \"verdict\" (one of \"PASS\", \"REPAIR\", \"BLOCK\") and \"findings\" (array of at most 50 findings);".to_string(),
        "- each finding: exactly the keys \"file\" (a file of the contract), \"problem\" (string) and \"fix\" (string);".to_string(),
        "- PASS requires an empty findings array; REPAIR requires at least one finding naming a contract file; BLOCK means the work cannot be accepted safely;".to_string(),
        "- no other property anywhere (no summary, score, notes or metadata fields).".to_string(),
        "Minimal valid examples (shape only): {\"verdict\":\"PASS\",\"findings\":[]} and {\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/module.js\",\"problem\":\"What is wrong.\",\"fix\":\"What to change.\"}]}".to_string(),
        "Reply with the JSON object only: no prose before or after it and no Markdown fence.".to_string(),
    ]
    .join("\n")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AuditVerdict {
    pub verdict: String,
    #[serde(default)]
    pub summary: String,
    pub findings: Vec<AuditFinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_reason: Option<String>,
}

pub fn parse_audit_verdict(text: &str) -> Result<AuditVerdict, ContractError> {
    let value = extract_json_object(text)?;
    let obj = require_exact_keys("AUDIT_JSON_INVALID", &value, &["verdict", "findings"], "")?;

    let verdict_val = obj.get("verdict");
    let verdict_str = verdict_val.and_then(Value::as_str).unwrap_or("");
    if !AUDIT_VERDICTS.contains(&verdict_str) {
        return Err(ContractError::mission(
            "AUDIT_JSON_INVALID",
            Some("INVALID_VALUE"),
            Some(json!({
                "reason": "INVALID_VALUE",
                "path": "verdict",
                "value": verdict_val.cloned().unwrap_or(Value::Null),
                "allowed": AUDIT_VERDICTS
            })),
        ));
    }

    let Some(findings_arr) = obj.get("findings").and_then(Value::as_array) else {
        return Err(ContractError::mission(
            "AUDIT_JSON_INVALID",
            Some("NOT_AN_ARRAY"),
            Some(json!({ "reason": "NOT_AN_ARRAY", "path": "findings" })),
        ));
    };
    if findings_arr.len() > 50 {
        return Err(ContractError::mission(
            "AUDIT_JSON_INVALID",
            Some("TOO_LONG"),
            Some(json!({
                "reason": "TOO_LONG",
                "path": "findings",
                "limit": 50,
                "length": findings_arr.len()
            })),
        ));
    }

    let mut findings = Vec::with_capacity(findings_arr.len());
    for (index, entry) in findings_arr.iter().enumerate() {
        let path = format!("findings[{index}]");
        let f_obj = require_exact_keys(
            "AUDIT_JSON_INVALID",
            entry,
            &["file", "problem", "fix"],
            &path,
        )?;
        for key in ["file", "problem", "fix"] {
            if !f_obj.get(key).map(Value::is_string).unwrap_or(false) {
                return Err(ContractError::mission(
                    "AUDIT_JSON_INVALID",
                    Some("WRONG_TYPE"),
                    Some(json!({
                        "reason": "WRONG_TYPE",
                        "path": format!("{path}.{key}"),
                        "expected": "string"
                    })),
                ));
            }
        }
        let file: String = f_obj["file"].as_str().unwrap().chars().take(200).collect();
        let problem: String = f_obj["problem"]
            .as_str()
            .unwrap()
            .chars()
            .take(2000)
            .collect();
        let fix: String = f_obj["fix"].as_str().unwrap().chars().take(2000).collect();
        findings.push(AuditFinding {
            file,
            problem,
            fix,
            agent: None,
            severity: None,
            message: None,
        });
    }

    if verdict_str == "PASS" && !findings.is_empty() {
        return Err(ContractError::mission(
            "AUDIT_PASS_WITH_FINDINGS",
            Some("PASS_WITH_FINDINGS"),
            Some(json!({ "reason": "PASS_WITH_FINDINGS", "path": "findings" })),
        ));
    }
    if verdict_str == "REPAIR" && findings.is_empty() {
        return Err(ContractError::mission(
            "AUDIT_REPAIR_WITHOUT_FINDINGS",
            Some("REPAIR_WITHOUT_FINDINGS"),
            Some(json!({ "reason": "REPAIR_WITHOUT_FINDINGS", "path": "findings" })),
        ));
    }

    Ok(AuditVerdict {
        verdict: verdict_str.to_string(),
        summary: String::new(),
        findings,
        engine_reason: None,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairRouting {
    pub routes: BTreeMap<String, Vec<AuditFinding>>,
    pub by_agent: BTreeMap<String, Vec<AuditFinding>>,
    pub unroutable: Vec<AuditFinding>,
}

pub fn route_repairs(findings: &[AuditFinding], assignments: &[S0Assignment]) -> RepairRouting {
    let mut owner_by_file = BTreeMap::new();
    for a in assignments {
        for path in &a.write_scope {
            owner_by_file.insert(path.as_str(), a.agent.clone());
        }
    }

    let mut routes: BTreeMap<String, Vec<AuditFinding>> = BTreeMap::new();
    let mut by_agent: BTreeMap<String, Vec<AuditFinding>> = BTreeMap::new();
    let mut unroutable = Vec::new();
    for finding in findings {
        if let Some(agent) = owner_by_file.get(finding.file.as_str()) {
            routes
                .entry(agent.clone())
                .or_default()
                .push(finding.clone());
            by_agent
                .entry(agent.clone())
                .or_default()
                .push(finding.clone());
        } else {
            unroutable.push(finding.clone());
        }
    }
    RepairRouting {
        routes,
        by_agent,
        unroutable,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MissionVerdictInput<'a> {
    pub tests: Option<&'a TestReportSummary>,
    pub candidate_present: bool,
    pub candidate_scope_ok: bool,
    pub audit: Option<&'a AuditVerdict>,
    pub immutable: bool,

    pub cancelled: bool,
    pub candidate_built: bool,
    pub candidate_immutable: bool,
    pub scope_ok: bool,
    pub tests_ran: bool,
    pub tests_passed: bool,
    pub audit_verdict: Option<String>,
    pub unroutable_count: usize,
    pub non_empty_diff: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionVerdictOutcome {
    pub status: String,
    pub reason: String,
}

pub fn mission_verdict(input: &MissionVerdictInput<'_>) -> MissionVerdictOutcome {
    if input.cancelled {
        return MissionVerdictOutcome {
            status: "FAILED".to_string(),
            reason: "CANCELLED".to_string(),
        };
    }
    let candidate_ok = (input.candidate_present || input.candidate_built)
        && (input.immutable || input.candidate_immutable);
    if !candidate_ok {
        return MissionVerdictOutcome {
            status: "BLOCKED".to_string(),
            reason: "CANDIDATE_NOT_IMMUTABLE".to_string(),
        };
    }
    let scope_ok = input.candidate_scope_ok || input.scope_ok;
    if !scope_ok {
        return MissionVerdictOutcome {
            status: "BLOCKED".to_string(),
            reason: "SCOPE_VIOLATION".to_string(),
        };
    }
    if input.unroutable_count > 0 {
        return MissionVerdictOutcome {
            status: "BLOCKED".to_string(),
            reason: "UNROUTABLE_FINDINGS".to_string(),
        };
    }
    let verdict_str = input
        .audit
        .map(|a| a.verdict.as_str())
        .or(input.audit_verdict.as_deref());
    let Some(v) = verdict_str else {
        return MissionVerdictOutcome {
            status: "BLOCKED".to_string(),
            reason: "AUDIT_UNAVAILABLE".to_string(),
        };
    };
    if v == "BLOCK" {
        return MissionVerdictOutcome {
            status: "BLOCKED".to_string(),
            reason: "AUDIT_BLOCK".to_string(),
        };
    }
    if v != "PASS" {
        return MissionVerdictOutcome {
            status: "FAILED".to_string(),
            reason: "AUDIT_NOT_PASSED".to_string(),
        };
    }
    let tests_ok = if let Some(t) = input.tests {
        t.exit_code == Some(0) && t.total.unwrap_or(0) > 0 && t.failed.unwrap_or(1) == 0
    } else {
        input.tests_passed
    };
    if !tests_ok {
        return MissionVerdictOutcome {
            status: "FAILED".to_string(),
            reason: "TESTS_FAILED".to_string(),
        };
    }
    MissionVerdictOutcome {
        status: "VERIFIED".to_string(),
        reason: "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{
        default_test_contract, parse_manifest_test_command, s0_from_manifest, validate_manifest,
        validate_s0_assignments, MISSION_IMPLEMENTERS,
    };
    use crate::providers::{claude_final_text, diagnostic_text};
    use std::path::PathBuf;

    fn sample_s0() -> Vec<S0Assignment> {
        validate_s0_assignments(
            &json!([
                { "id": "codex-core", "agent": "codex", "write_scope": ["src/a.js"] },
                { "id": "agy-tests", "agent": "antigravity", "write_scope": ["tests/a.test.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap()
    }

    fn real_s0_run2_run3() -> Vec<S0Assignment> {
        validate_s0_assignments(
            &json!([
                { "id": "codex-sum", "agent": "codex", "write_scope": ["src/sum.js"] },
                { "id": "agy-sum-tests", "agent": "antigravity", "write_scope": ["tests/sum.test.js"] }
            ]),
            MISSION_IMPLEMENTERS,
        )
        .unwrap()
    }

    fn repo_root_evidence_dir(sub: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(sub)
    }

    #[test]
    fn extract_json_object_accepts_pure_json_and_whitespace() {
        let pure =
            extract_json_object_with_shape("{\"verdict\":\"PASS\",\"findings\":[]}").unwrap();
        assert_eq!(pure.shape, "json");
        assert_eq!(pure.value["verdict"], "PASS");

        let padded =
            extract_json_object_with_shape("  \n\t{\"verdict\":\"PASS\",\"findings\":[]}\r\n  ")
                .unwrap();
        assert_eq!(padded.shape, "json");
        assert_eq!(padded.value["verdict"], "PASS");
    }

    #[test]
    fn extract_json_object_accepts_single_json_fence_and_preamble_before_fence() {
        let fenced =
            extract_json_object_with_shape("```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```")
                .unwrap();
        assert_eq!(fenced.shape, "fenced_json");
        assert_eq!(fenced.value["verdict"], "PASS");

        let with_preamble = extract_json_object_with_shape(
            "Here is the strict JSON plan:\n```json \t\n{\"verdict\":\"PASS\",\"findings\":[]}\n```",
        )
        .unwrap();
        assert_eq!(with_preamble.shape, "fenced_json");
        assert_eq!(with_preamble.value["verdict"], "PASS");
    }

    #[test]
    fn extract_json_object_accepts_preamble_with_prose_braces_and_empty_containers() {
        let prose_braces = extract_json_object_with_shape(
            "I checked { at, phase, state, summary } and {2,1,1} plus {} and [].\n{\"verdict\":\"PASS\",\"findings\":[]}",
        )
        .unwrap();
        assert_eq!(prose_braces.shape, "preamble_json");
        assert_eq!(prose_braces.value["verdict"], "PASS");

        // Regression from run 9c0af7c9 where prose mentioned `{a,b}` before JSON
        let run_9c0 = extract_json_object_with_shape(
            "Summary: exports sum(a, b) with JSDoc {number} annotations and empty fallback {}.\n{\"assignments\":[{\"assignment_id\":\"codex-core\",\"instructions\":\"Do x.\"}],\"integration_notes\":\"ok\"}",
        )
        .unwrap();
        assert_eq!(run_9c0.shape, "preamble_json");
        assert_eq!(run_9c0.value["integration_notes"], "ok");
    }

    #[test]
    fn extract_json_object_rejects_empty_and_too_large_and_no_json() {
        for empty in ["", "   \n\t  "] {
            let err = extract_json_object_with_shape(empty).unwrap_err();
            assert_eq!(err.code, "MISSION_JSON_INVALID");
            assert_eq!(err.reason.as_deref(), Some("EMPTY"));
        }

        let huge = format!("{{\"a\":\"{}\"}}", "x".repeat(200_005));
        let err = extract_json_object_with_shape(&huge).unwrap_err();
        assert_eq!(err.code, "MISSION_JSON_INVALID");
        assert_eq!(err.reason.as_deref(), Some("TOO_LARGE"));

        let no_json = extract_json_object_with_shape("No braces here at all.").unwrap_err();
        assert_eq!(no_json.code, "MISSION_JSON_INVALID");
        assert_eq!(no_json.reason.as_deref(), Some("NO_JSON"));
    }

    #[test]
    fn extract_json_object_rejects_incomplete_json_including_inner_value_object() {
        for bad in [
            "{\"verdict\":\"PASS\"",
            "{\"assignments\": [{\"assignment_id\":\"a\"}",
            "{\"assignments\": {\"agent\":\"codex\"}",
            "```json\n{\"verdict\":\"PASS\"\n```",
            "[1, 2",
        ] {
            let err = extract_json_object_with_shape(bad).unwrap_err();
            assert_eq!(err.code, "MISSION_JSON_INVALID", "input: {bad}");
            assert_eq!(
                err.reason.as_deref(),
                Some("INCOMPLETE_JSON"),
                "input: {bad}"
            );
        }
    }

    #[test]
    fn extract_json_object_rejects_trailing_text_after_raw_or_fenced_json() {
        let raw_trailing = extract_json_object_with_shape(
            "{\"verdict\":\"PASS\",\"findings\":[]}\nHope this helps!",
        )
        .unwrap_err();
        assert_eq!(raw_trailing.code, "MISSION_JSON_INVALID");
        assert_eq!(raw_trailing.reason.as_deref(), Some("TRAILING_TEXT"));

        let fenced_trailing = extract_json_object_with_shape(
            "```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```\nDone.",
        )
        .unwrap_err();
        assert_eq!(fenced_trailing.code, "MISSION_JSON_INVALID");
        assert_eq!(fenced_trailing.reason.as_deref(), Some("TRAILING_TEXT"));
    }

    #[test]
    fn extract_json_object_accepts_raw_json_with_fences_inside_strings() {
        let raw = "{\"assignments\":[{\"assignment_id\":\"a\",\"instructions\":\"usa\\n```js\\nconst x = 1;\\n```\\nfin\"}],\"integration_notes\":\"ok\"}";
        let ok = extract_json_object_with_shape(raw).unwrap();
        assert_eq!(ok.shape, "json");
        assert!(ok.value["assignments"][0]["instructions"]
            .as_str()
            .unwrap()
            .contains("```js"));
    }

    #[test]
    fn extract_json_object_rejects_multiple_fences_and_unclosed_fences() {
        let multi =
            extract_json_object_with_shape("```json\n{\"a\":1}\n```\n\n```json\n{\"b\":2}\n```")
                .unwrap_err();
        assert_eq!(multi.code, "MISSION_JSON_INVALID");
        assert_eq!(multi.reason.as_deref(), Some("MULTIPLE_FENCED_BLOCKS"));

        let unclosed =
            extract_json_object_with_shape("```json\n{\"verdict\":\"PASS\",\"findings\":[]}")
                .unwrap_err();
        assert_eq!(unclosed.code, "MISSION_JSON_INVALID");
        assert_eq!(unclosed.reason.as_deref(), Some("UNCLOSED_FENCE"));

        let non_json_fence =
            extract_json_object_with_shape("```\n{\"verdict\":\"PASS\",\"findings\":[]}\n```")
                .unwrap_err();
        assert_eq!(non_json_fence.code, "MISSION_JSON_INVALID");
        assert_eq!(non_json_fence.reason.as_deref(), Some("UNCLOSED_FENCE"));
    }

    #[test]
    fn extract_json_object_rejects_ambiguous_objects_and_non_object_arrays() {
        for ambig in [
            "{\"a\":1}\n{\"verdict\":\"PASS\",\"findings\":[]}",
            "Example: {\"example\":true}\n```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```",
            "Draft {\"draft\":1} then final:\n{\"verdict\":\"PASS\",\"findings\":[]}",
        ] {
            let err = extract_json_object_with_shape(ambig).unwrap_err();
            assert_eq!(err.code, "MISSION_JSON_INVALID", "input: {ambig}");
            assert_eq!(
                err.reason.as_deref(),
                Some("AMBIGUOUS_OBJECTS"),
                "input: {ambig}"
            );
        }

        for arr in ["[1, 2, 3]", "```json\n[{\"a\":1}]\n```"] {
            let err = extract_json_object_with_shape(arr).unwrap_err();
            assert_eq!(err.code, "MISSION_JSON_INVALID", "input: {arr}");
            assert_eq!(err.reason.as_deref(), Some("NOT_AN_OBJECT"), "input: {arr}");
        }
    }

    #[test]
    fn supervisor_plan_builds_in_s0_order_regardless_of_reply_order_and_hashes_deterministically() {
        let s0 = sample_s0();
        let forward = serde_json::to_string(&json!({
            "assignments": [
                { "assignment_id": "codex-core", "instructions": "  Export add(a, b) from src/a.js.  " },
                { "assignment_id": "agy-tests", "instructions": "  Test add(2, 3) === 5.  " }
            ],
            "integration_notes": "  Clean split.  "
        }))
        .unwrap();
        let reverse = serde_json::to_string(&json!({
            "assignments": [
                { "assignment_id": "agy-tests", "instructions": "Test add(2, 3) === 5." },
                { "assignment_id": "codex-core", "instructions": "Export add(a, b) from src/a.js." }
            ],
            "integration_notes": "Different notes do not change plan_sha256."
        }))
        .unwrap();

        let p1 = parse_supervisor_plan(&forward, &s0).unwrap();
        let p2 = parse_supervisor_plan(&reverse, &s0).unwrap();
        assert_eq!(p1.assignments.len(), 2);
        assert_eq!(p1.assignments[0].id, "codex-core");
        assert_eq!(p1.assignments[1].id, "agy-tests");
        assert_eq!(p1.assignments, p2.assignments);
        assert_eq!(p1.plan_sha256, p2.plan_sha256);
        assert_eq!(p1.integration_notes, "Clean split.");
        assert_eq!(p1.tasks_by_agent["codex"].write_scope, vec!["src/a.js"]);
        assert_eq!(
            p1.tasks_by_agent["antigravity"].write_scope,
            vec!["tests/a.test.js"]
        );
    }

    #[test]
    fn supervisor_plan_rejects_empty_s0_unknown_id_duplicate_id_and_missing_id() {
        let empty_err = parse_supervisor_plan("{}", &[]).unwrap_err();
        assert_eq!(empty_err.code, "MISSION_S0_REQUIRED");

        let s0 = sample_s0();

        let unknown_str = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "invented-id", "instructions": "Do x." },
                    { "assignment_id": "agy-tests", "instructions": "Do y." }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(unknown_str.code, "SUPERVISOR_PLAN_ASSIGNMENT");
        assert_eq!(unknown_str.reason.as_deref(), Some("UNKNOWN_ID"));

        let unknown_num = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": 123, "instructions": "Do x." },
                    { "assignment_id": "agy-tests", "instructions": "Do y." }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(unknown_num.code, "SUPERVISOR_PLAN_ASSIGNMENT");
        assert_eq!(unknown_num.reason.as_deref(), Some("UNKNOWN_ID"));

        let dup = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "Do x." },
                    { "assignment_id": "codex-core", "instructions": "Do x again." }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(dup.code, "SUPERVISOR_PLAN_ASSIGNMENT");
        assert_eq!(dup.reason.as_deref(), Some("DUPLICATE_ID"));

        let missing = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "Only one." }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(missing.code, "SUPERVISOR_PLAN_ASSIGNMENT");
        assert_eq!(missing.reason.as_deref(), Some("MISSING_ID"));
        assert_eq!(
            missing.detail.as_ref().unwrap()["keys"],
            json!(["agy-tests"])
        );
    }

    #[test]
    fn supervisor_plan_rejects_unexpected_keys_and_missing_keys_at_root_and_assignment() {
        let s0 = sample_s0();

        for extra_root in [
            json!({
                "assignments": [],
                "integration_notes": "",
                "approved": true
            }),
            json!({
                "assignments": [],
                "integration_notes": "",
                "version": 1
            }),
        ] {
            let err = parse_supervisor_plan(&serde_json::to_string(&extra_root).unwrap(), &s0)
                .unwrap_err();
            assert_eq!(err.code, "SUPERVISOR_PLAN_INVALID");
            assert_eq!(err.reason.as_deref(), Some("UNEXPECTED_KEYS"));
            assert_eq!(err.detail.as_ref().unwrap()["path"], "$");
        }

        for extra_item in [
            json!({
                "assignment_id": "codex-core",
                "instructions": "x",
                "write_scope": ["src/b.js"]
            }),
            json!({
                "assignment_id": "codex-core",
                "instructions": "x",
                "agent": "codex"
            }),
            json!({
                "assignment_id": "codex-core",
                "instructions": "x",
                "owner": "codex"
            }),
        ] {
            let err = parse_supervisor_plan(
                &serde_json::to_string(&json!({
                    "assignments": [extra_item],
                    "integration_notes": ""
                }))
                .unwrap(),
                &s0,
            )
            .unwrap_err();
            assert_eq!(err.code, "SUPERVISOR_PLAN_INVALID");
            assert_eq!(err.reason.as_deref(), Some("UNEXPECTED_KEYS"));
            assert_eq!(err.detail.as_ref().unwrap()["path"], "assignments[0]");
        }

        let missing_root = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": []
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(missing_root.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(missing_root.reason.as_deref(), Some("MISSING_KEYS"));
        assert_eq!(
            missing_root.detail.as_ref().unwrap()["keys"],
            json!(["integration_notes"])
        );

        let missing_item = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core" }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(missing_item.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(missing_item.reason.as_deref(), Some("MISSING_KEYS"));
        assert_eq!(
            missing_item.detail.as_ref().unwrap()["keys"],
            json!(["assignments[0].instructions"])
        );
    }

    #[test]
    fn supervisor_plan_rejects_wrong_types_empty_instructions_and_length_limits() {
        let s0 = sample_s0();

        let not_arr = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": {},
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(not_arr.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(not_arr.reason.as_deref(), Some("NOT_AN_ARRAY"));

        let too_many = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": (0..13).map(|_| json!({ "assignment_id": "codex-core", "instructions": "x" })).collect::<Vec<_>>(),
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(too_many.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(too_many.reason.as_deref(), Some("TOO_LONG"));
        assert_eq!(too_many.detail.as_ref().unwrap()["path"], "assignments");

        let notes_wrong_type = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [],
                "integration_notes": 42
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(notes_wrong_type.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(notes_wrong_type.reason.as_deref(), Some("WRONG_TYPE"));

        let notes_too_long = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [],
                "integration_notes": "n".repeat(4001)
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(notes_too_long.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(notes_too_long.reason.as_deref(), Some("TOO_LONG"));
        assert_eq!(
            notes_too_long.detail.as_ref().unwrap()["path"],
            "integration_notes"
        );

        let instr_wrong_type = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": ["not", "a", "string"] },
                    { "assignment_id": "agy-tests", "instructions": "ok" }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(instr_wrong_type.code, "SUPERVISOR_PLAN_INSTRUCTIONS");
        assert_eq!(instr_wrong_type.reason.as_deref(), Some("WRONG_TYPE"));

        let instr_empty = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "   \t\n  " },
                    { "assignment_id": "agy-tests", "instructions": "ok" }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(instr_empty.code, "SUPERVISOR_PLAN_INSTRUCTIONS");
        assert_eq!(instr_empty.reason.as_deref(), Some("EMPTY"));

        let instr_too_long = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "i".repeat(6001) },
                    { "assignment_id": "agy-tests", "instructions": "ok" }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(instr_too_long.code, "SUPERVISOR_PLAN_INSTRUCTIONS");
        assert_eq!(instr_too_long.reason.as_deref(), Some("TOO_LONG"));
    }

    #[test]
    fn supervisor_plan_rejects_run2_7d958fb2_and_run3_3e29320a_and_accepts_run_845c7770() {
        let s0 = real_s0_run2_run3();

        // Run 2 (7d958fb2) failed with extra keys (`agent`, `files`) inside `assignments[0]`
        let run2_reply = serde_json::to_string(&json!({
            "assignments": [
                {
                    "assignment_id": "codex-sum",
                    "agent": "codex",
                    "files": ["src/sum.js"],
                    "instructions": "Implement sum(a, b)."
                },
                {
                    "assignment_id": "agy-sum-tests",
                    "agent": "antigravity",
                    "files": ["tests/sum.test.js"],
                    "instructions": "Write node:test suite."
                }
            ],
            "integration_notes": "Run 2 reply with forbidden keys."
        }))
        .unwrap();
        let err2 = parse_supervisor_plan(&run2_reply, &s0).unwrap_err();
        assert_eq!(err2.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(err2.reason.as_deref(), Some("UNEXPECTED_KEYS"));
        assert_eq!(
            err2.detail.as_ref().unwrap()["keys"],
            json!(["assignments[0].agent", "assignments[0].files"])
        );

        // Run 3 (3e29320a) failed because it used `tasks` instead of `assignments`
        let run3_reply = serde_json::to_string(&json!({
            "tasks": [
                { "id": "codex-sum", "instructions": "Implement sum(a, b)." },
                { "id": "agy-sum-tests", "instructions": "Write tests." }
            ],
            "integration_notes": "Run 3 reply with wrong root key."
        }))
        .unwrap();
        let err3 = parse_supervisor_plan(&run3_reply, &s0).unwrap_err();
        assert_eq!(err3.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(err3.reason.as_deref(), Some("UNEXPECTED_KEYS"));
        assert_eq!(err3.detail.as_ref().unwrap()["keys"], json!(["tasks"]));
        assert_eq!(
            err3.detail.as_ref().unwrap()["missing"],
            json!(["assignments"])
        );

        // Run 845c7770 real evidence against E2E_MANIFEST_003.json
        let m3_path = repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_003.json");
        let run_path =
            repo_root_evidence_dir("evidence").join("845c7770-5096-4e6f-8a97-d216c75afc3b.json");
        if m3_path.exists() && run_path.exists() {
            let m3_val: Value =
                serde_json::from_str(&std::fs::read_to_string(&m3_path).unwrap()).unwrap();
            let m3 = validate_manifest(&m3_val).unwrap();
            let run_val: Value =
                serde_json::from_str(&std::fs::read_to_string(&run_path).unwrap()).unwrap();
            if let Some(plan_obj) = run_val.pointer("/mission/plan") {
                let reconstructed = json!({
                    "assignments": plan_obj["assignments"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|a| json!({
                            "assignment_id": a["id"],
                            "instructions": a["instructions"]
                        }))
                        .collect::<Vec<_>>(),
                    "integration_notes": plan_obj["integration_notes"]
                });
                let parsed = parse_supervisor_plan(
                    &serde_json::to_string(&reconstructed).unwrap(),
                    &m3.assignments,
                )
                .unwrap();
                assert_eq!(parsed.assignments.len(), m3.assignments.len());
                assert_eq!(
                    parsed.plan_sha256,
                    plan_obj["plan_sha256"].as_str().unwrap()
                );
            }
        }
    }

    #[test]
    fn audit_verdict_accepts_pass_repair_block_and_truncates_long_fields() {
        let pass = parse_audit_verdict("{\"verdict\":\"PASS\",\"findings\":[]}").unwrap();
        assert_eq!(pass.verdict, "PASS");
        assert!(pass.findings.is_empty());

        let block_empty = parse_audit_verdict("{\"verdict\":\"BLOCK\",\"findings\":[]}").unwrap();
        assert_eq!(block_empty.verdict, "BLOCK");
        assert!(block_empty.findings.is_empty());

        let long_file = "f".repeat(250);
        let long_prob = "p".repeat(2500);
        let long_fix = "x".repeat(2500);
        let repair = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "REPAIR",
                "findings": [
                    { "file": long_file, "problem": long_prob, "fix": long_fix }
                ]
            }))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(repair.verdict, "REPAIR");
        assert_eq!(repair.findings.len(), 1);
        assert_eq!(repair.findings[0].file.chars().count(), 200);
        assert_eq!(repair.findings[0].problem.chars().count(), 2000);
        assert_eq!(repair.findings[0].fix.chars().count(), 2000);
    }

    #[test]
    fn audit_verdict_rejects_contradictory_pass_or_repair_and_invalid_values() {
        let pass_with_findings = parse_audit_verdict(
            "{\"verdict\":\"PASS\",\"findings\":[{\"file\":\"src/a.js\",\"problem\":\"p\",\"fix\":\"f\"}]}",
        )
        .unwrap_err();
        assert_eq!(pass_with_findings.code, "AUDIT_PASS_WITH_FINDINGS");
        assert_eq!(
            pass_with_findings.reason.as_deref(),
            Some("PASS_WITH_FINDINGS")
        );

        let repair_empty =
            parse_audit_verdict("{\"verdict\":\"REPAIR\",\"findings\":[]}").unwrap_err();
        assert_eq!(repair_empty.code, "AUDIT_REPAIR_WITHOUT_FINDINGS");
        assert_eq!(
            repair_empty.reason.as_deref(),
            Some("REPAIR_WITHOUT_FINDINGS")
        );

        for bad_verdict in ["APPROVED", "APPROVE", "MAYBE", "pass", ""] {
            let err = parse_audit_verdict(
                &serde_json::to_string(&json!({
                    "verdict": bad_verdict,
                    "findings": []
                }))
                .unwrap(),
            )
            .unwrap_err();
            assert_eq!(err.code, "AUDIT_JSON_INVALID");
            assert_eq!(err.reason.as_deref(), Some("INVALID_VALUE"));
        }
    }

    #[test]
    fn audit_verdict_rejects_extra_keys_missing_keys_wrong_types_and_more_than_50_findings() {
        let extra_root = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "PASS",
                "findings": [],
                "summary": "All good"
            }))
            .unwrap(),
        )
        .unwrap_err();
        assert_eq!(extra_root.code, "AUDIT_JSON_INVALID");
        assert_eq!(extra_root.reason.as_deref(), Some("UNEXPECTED_KEYS"));
        assert_eq!(extra_root.detail.as_ref().unwrap()["path"], "$");

        let extra_finding = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "REPAIR",
                "findings": [
                    { "file": "src/a.js", "problem": "p", "fix": "f", "severity": "high" }
                ]
            }))
            .unwrap(),
        )
        .unwrap_err();
        assert_eq!(extra_finding.code, "AUDIT_JSON_INVALID");
        assert_eq!(extra_finding.reason.as_deref(), Some("UNEXPECTED_KEYS"));
        assert_eq!(
            extra_finding.detail.as_ref().unwrap()["path"],
            "findings[0]"
        );

        let missing_finding_key = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "REPAIR",
                "findings": [
                    { "file": "src/a.js", "problem": "p" }
                ]
            }))
            .unwrap(),
        )
        .unwrap_err();
        assert_eq!(missing_finding_key.code, "AUDIT_JSON_INVALID");
        assert_eq!(missing_finding_key.reason.as_deref(), Some("MISSING_KEYS"));

        let not_arr = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "PASS",
                "findings": {}
            }))
            .unwrap(),
        )
        .unwrap_err();
        assert_eq!(not_arr.code, "AUDIT_JSON_INVALID");
        assert_eq!(not_arr.reason.as_deref(), Some("NOT_AN_ARRAY"));

        let too_many = parse_audit_verdict(
            &serde_json::to_string(&json!({
                "verdict": "REPAIR",
                "findings": (0..51).map(|_| json!({ "file": "src/a.js", "problem": "p", "fix": "f" })).collect::<Vec<_>>()
            }))
            .unwrap(),
        )
        .unwrap_err();
        assert_eq!(too_many.code, "AUDIT_JSON_INVALID");
        assert_eq!(too_many.reason.as_deref(), Some("TOO_LONG"));

        for bad_finding in [
            json!({ "file": 123, "problem": "p", "fix": "f" }),
            json!({ "file": "src/a.js", "problem": false, "fix": "f" }),
            json!({ "file": "src/a.js", "problem": "p", "fix": null }),
        ] {
            let err = parse_audit_verdict(
                &serde_json::to_string(&json!({
                    "verdict": "REPAIR",
                    "findings": [bad_finding]
                }))
                .unwrap(),
            )
            .unwrap_err();
            assert_eq!(err.code, "AUDIT_JSON_INVALID");
            assert_eq!(err.reason.as_deref(), Some("WRONG_TYPE"));
        }
    }

    #[test]
    fn route_repairs_maps_findings_by_exact_s0_file_owner_and_collects_unroutable() {
        let s0 = sample_s0();
        let findings = vec![
            AuditFinding {
                file: "src/a.js".to_string(),
                problem: "Bug in a.js".to_string(),
                fix: "Fix a.js".to_string(),
                ..Default::default()
            },
            AuditFinding {
                file: "tests/a.test.js".to_string(),
                problem: "Missing assertion".to_string(),
                fix: "Add assertion".to_string(),
                ..Default::default()
            },
            AuditFinding {
                file: "src/a.js.bak".to_string(),
                problem: "Backup file not in S0".to_string(),
                fix: "Remove".to_string(),
                ..Default::default()
            },
            AuditFinding {
                file: "README.md".to_string(),
                problem: "Docs not in S0".to_string(),
                fix: "Ignore".to_string(),
                ..Default::default()
            },
        ];

        let routed = route_repairs(&findings, &s0);
        assert_eq!(routed.routes["codex"].len(), 1);
        assert_eq!(routed.routes["codex"][0].file, "src/a.js");
        assert_eq!(routed.by_agent["antigravity"].len(), 1);
        assert_eq!(routed.by_agent["antigravity"][0].file, "tests/a.test.js");
        assert_eq!(routed.unroutable.len(), 2);
        assert_eq!(routed.unroutable[0].file, "src/a.js.bak");
        assert_eq!(routed.unroutable[1].file, "README.md");
    }

    #[test]
    fn schemas_are_closed_objects_and_restrict_to_supported_json_schema_keywords() {
        let err = supervisor_schema(&[]).unwrap_err();
        assert_eq!(err.code, "MISSION_S0_REQUIRED");

        let s0 = sample_s0();
        let sup = supervisor_schema(&s0).unwrap();
        assert_eq!(sup["additionalProperties"], json!(false));
        assert_eq!(
            sup["properties"]["assignments"]["items"]["additionalProperties"],
            json!(false)
        );
        assert_eq!(
            sup["properties"]["assignments"]["items"]["properties"]["assignment_id"]["enum"],
            json!(["codex-core", "agy-tests"])
        );

        let aud = audit_schema();
        assert_eq!(aud["additionalProperties"], json!(false));
        assert_eq!(
            aud["properties"]["findings"]["items"]["additionalProperties"],
            json!(false)
        );
        assert_eq!(
            aud["properties"]["verdict"]["enum"],
            json!(["PASS", "REPAIR", "BLOCK"])
        );

        for schema in [&sup, &aud] {
            assert_eq!(schema["type"], "object");
            assert_eq!(schema["additionalProperties"], json!(false));
            assert!(schema["required"].as_array().is_some_and(|r| !r.is_empty()));
        }
    }

    #[test]
    fn acceptance_instruction_and_prompts_enforce_node_test_contract_and_valid_embedded_examples() {
        let acc1 = acceptance_instruction("npm test (node --test)").unwrap();
        assert!(acc1.contains("npm test (node --test)"));
        assert!(acc1.contains("never through npm"));

        let acc2 =
            acceptance_instruction("node --test --experimental-test-isolation=none").unwrap();
        assert!(acc2.contains("node --test --experimental-test-isolation=none"));

        for bad in ["npm test", "vitest", "rm -rf /", ""] {
            let err = acceptance_instruction(bad).unwrap_err();
            assert_eq!(err.code, "MISSION_ACCEPTANCE_REQUIRED");
        }

        let s0 = sample_s0();
        let files = vec!["src/a.js".to_string(), "tests/a.test.js".to_string()];

        let claude_sup = supervisor_prompt(&SupervisorPromptOptions {
            objective: "Build add(a, b).",
            assignments: &s0,
            files: &files,
            acceptance: "npm test (node --test)",
            provider: "Claude",
            context_files: &[],
        })
        .unwrap();
        assert!(claude_sup.contains("You are Claude Supervisor for ORCHESTOR."));
        assert!(!claude_sup.contains("2–4 concise sentences"));

        let gravity_sup = supervisor_prompt(&SupervisorPromptOptions {
            objective: "Build add(a, b).",
            assignments: &s0,
            files: &files,
            acceptance: "npm test (node --test)",
            provider: "Gravity Orquesta",
            context_files: &[],
        })
        .unwrap();
        assert!(gravity_sup.contains("2–4 concise sentences"));

        // Extract and validate the embedded example from supervisor_prompt
        let example_prefix = "Minimal valid example (shape only): ";
        let example_line = claude_sup
            .lines()
            .find(|l| l.starts_with(example_prefix))
            .unwrap();
        let example_json = &example_line[example_prefix.len()..];
        let parsed_example = parse_supervisor_plan(example_json, &s0).unwrap();
        assert_eq!(parsed_example.assignments.len(), 2);

        let impl_prompt = implementer_prompt(
            "Build add(a, b).",
            &parsed_example.assignments[0],
            "/tmp/wt-codex",
            "npm test (node --test)",
            &[],
        )
        .unwrap();
        assert!(impl_prompt.contains("You may create or modify ONLY these files: src/a.js."));
        let stripped_impl = impl_prompt.replace("\"npm test (node --test)\"", "");
        assert!(!stripped_impl.contains("npm test"));
        assert!(!stripped_impl.contains("npm run"));

        let rep_prompt = repair_prompt(
            "Build add(a, b).",
            &parsed_example.assignments[0],
            &[AuditFinding {
                file: "src/a.js".to_string(),
                problem: "Return value wrong".to_string(),
                fix: "Return a + b".to_string(),
                ..Default::default()
            }],
            Some(&TestReportSummary {
                ok: false,
                command: "node --test".to_string(),
                exit_code: Some(1),
                total: Some(2),
                passed: Some(1),
                failed: Some(1),
                output: "x".repeat(3500),
            }),
            "npm test (node --test)",
            "Referencia de errores similares (Castor): revisar coerciones.",
            &[],
        )
        .unwrap();
        assert!(rep_prompt.contains("exit 1, 1/2 passed"));
        assert!(rep_prompt.contains("Test output tail:\n"));
        assert!(rep_prompt.contains("Referencia de errores similares (Castor)"));

        let aud_prompt = auditor_prompt(
            "Build add(a, b).",
            &parsed_example,
            &AuditorPromptCandidate {
                candidate_sha: "1111111111111111111111111111111111111111",
                base_sha: "0000000000000000000000000000000000000000",
                files: &[CandidateFileEntry {
                    path: "src/a.js".to_string(),
                    sha256: "a".repeat(64),
                    agent: Some("codex".to_string()),
                }],
                scope_ok: true,
                scope_violations: &[],
                diff: "+export const add = (a, b) => a + b;\n",
                diff_sha256: &"b".repeat(64),
            },
            &TestReportSummary {
                ok: true,
                command: "node --test".to_string(),
                exit_code: Some(0),
                total: Some(1),
                passed: Some(1),
                failed: Some(0),
                output: String::new(),
            },
            "Claude",
        );
        assert!(aud_prompt.contains("You are Claude Auditor for ORCHESTOR"));
        assert!(!aud_prompt.contains("npm test"));
        assert!(!aud_prompt.contains("npm run"));
        assert_eq!(
            parse_audit_verdict("{\"verdict\":\"PASS\",\"findings\":[]}")
                .unwrap()
                .verdict,
            "PASS"
        );
        assert_eq!(
            parse_audit_verdict(
                "{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/module.js\",\"problem\":\"What is wrong.\",\"fix\":\"What to change.\"}]}"
            )
            .unwrap()
            .verdict,
            "REPAIR"
        );
    }

    #[test]
    fn single_and_isolatable_test_contracts_and_manifest_sha256_match_node_contract() {
        let def = single_test_contract("node --test").unwrap();
        assert_eq!(def.command, "npm test (node --test)");
        assert!(isolatable_test_contract(Some(&def)));

        let vitest = single_test_contract("vitest run").unwrap();
        assert_eq!(vitest.command, "vitest run");
        assert!(isolatable_test_contract(Some(&vitest)));

        let iso = crate::contracts::isolated_test_contract();
        assert!(isolatable_test_contract(Some(&iso)));

        assert!(single_test_contract("npm test").is_none());
        assert!(!isolatable_test_contract(None));

        let custom = TestContract {
            script: "custom".to_string(),
            runner: "shell".to_string(),
            command: "sh -c exit 0".to_string(),
            args: vec![],
            child_processes: true,
        };
        assert!(!isolatable_test_contract(Some(&custom)));

        let h1 = manifest_sha256(&[
            CandidateFileEntry {
                path: "src/a.js".to_string(),
                sha256: "1".repeat(64),
                agent: None,
            },
            CandidateFileEntry {
                path: "tests/a.test.js".to_string(),
                sha256: "2".repeat(64),
                agent: None,
            },
        ]);
        assert_eq!(h1.len(), 64);
        let expected = sha256_hex(
            format!(
                "src/a.js\0{}\ntests/a.test.js\0{}",
                "1".repeat(64),
                "2".repeat(64)
            )
            .as_bytes(),
        );
        assert_eq!(h1, expected);
    }

    #[test]
    fn claude_final_text_and_diagnostic_text_extract_structured_output_and_redact_secrets() {
        let structured = serde_json::to_string(&json!({
            "type": "result",
            "structured_output": {
                "verdict": "PASS",
                "findings": []
            }
        }))
        .unwrap();
        let extracted = claude_final_text(&structured);
        assert_eq!(parse_audit_verdict(&extracted).unwrap().verdict, "PASS");

        let result_str = serde_json::to_string(&json!({
            "type": "result",
            "result": "{\"verdict\":\"BLOCK\",\"findings\":[]}"
        }))
        .unwrap();
        let extracted2 = claude_final_text(&result_str);
        assert_eq!(parse_audit_verdict(&extracted2).unwrap().verdict, "BLOCK");

        let raw_with_secret = "Error calling provider with sk-ant-api03-1234567890abcdefghijklmnop and Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.secret.sig";
        let diag = diagnostic_text(raw_with_secret);
        assert!(!diag.contains("sk-ant-api03-1234567890abcdefghijklmnop"));
        assert!(!diag.contains("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9"));
        assert!(diag.contains("[REDACTED]"));
    }

    #[test]
    fn real_e2e_manifests_001_to_006_and_candidate_chain_validate_against_s0_contract() {
        let dir = repo_root_evidence_dir("evidence-mvp-real");
        if !dir.exists() {
            return;
        }
        for num in ["001", "002", "003", "004", "006"] {
            let path = dir.join(format!("E2E_MANIFEST_{num}.json"));
            let raw = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            let val: Value = serde_json::from_str(&raw).unwrap();
            let validated = validate_manifest(&val).unwrap();
            assert!(!validated.project_id.is_empty());
            assert!(!validated.assignments.is_empty());
        }

        let path005 = dir.join("E2E_MANIFEST_005.json");
        if path005.exists() {
            let val005: Value =
                serde_json::from_str(&std::fs::read_to_string(&path005).unwrap()).unwrap();
            let err005 = validate_manifest(&val005).unwrap_err();
            assert_eq!(err005.code, "MISSION_MANIFEST_INVALID");
            assert_eq!(err005.reason.as_deref(), Some("OBJECTIVE"));
        }

        let chain_path = dir.join("candidates/chain.json");
        let verify_path = dir.join("candidates/chain-verification.json");
        if chain_path.exists() && verify_path.exists() {
            let chain: Value =
                serde_json::from_str(&std::fs::read_to_string(&chain_path).unwrap()).unwrap();
            let verify: Value =
                serde_json::from_str(&std::fs::read_to_string(&verify_path).unwrap()).unwrap();
            let order = chain["order"].as_array().unwrap();
            assert_eq!(order.len(), 5);
            assert_eq!(verify["ok"], json!(true));
            for i in 1..order.len() {
                assert_eq!(
                    order[i]["parent"],
                    order[i - 1]["commit"],
                    "candidate chain link {i} parent must equal previous commit"
                );
            }
        }
    }

    #[test]
    fn mission_verdict_table_requires_all_conditions_for_verified_and_cancelled_always_wins() {
        let pass_audit = AuditVerdict {
            verdict: "PASS".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };
        let repair_audit = AuditVerdict {
            verdict: "REPAIR".to_string(),
            summary: String::new(),
            findings: vec![AuditFinding {
                file: "src/a.js".to_string(),
                problem: "p".to_string(),
                fix: "f".to_string(),
                ..Default::default()
            }],
            engine_reason: None,
        };
        let block_audit = AuditVerdict {
            verdict: "BLOCK".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };

        let tests_ok = TestReportSummary {
            ok: true,
            command: "node --test".to_string(),
            exit_code: Some(0),
            total: Some(3),
            passed: Some(3),
            failed: Some(0),
            output: String::new(),
        };
        let tests_nonzero_exit = TestReportSummary {
            ok: false,
            command: "node --test".to_string(),
            exit_code: Some(1),
            total: Some(3),
            passed: Some(3),
            failed: Some(0),
            output: String::new(),
        };
        let tests_zero_total = TestReportSummary {
            ok: false,
            command: "node --test".to_string(),
            exit_code: Some(0),
            total: Some(0),
            passed: Some(0),
            failed: Some(0),
            output: String::new(),
        };
        let tests_with_failed = TestReportSummary {
            ok: false,
            command: "node --test".to_string(),
            exit_code: Some(0),
            total: Some(3),
            passed: Some(2),
            failed: Some(1),
            output: String::new(),
        };

        struct Case<'a> {
            name: &'static str,
            input: MissionVerdictInput<'a>,
            expected_status: &'static str,
            expected_reason: &'static str,
        }

        let all_good = MissionVerdictInput {
            tests: Some(&tests_ok),
            candidate_present: true,
            candidate_scope_ok: true,
            audit: Some(&pass_audit),
            immutable: true,
            unroutable_count: 0,
            cancelled: false,
            ..Default::default()
        };

        let cases = [
            Case {
                name: "all conditions met -> VERIFIED",
                input: all_good.clone(),
                expected_status: "VERIFIED",
                expected_reason: "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED",
            },
            Case {
                name: "cancelled wins even when every other condition is VERIFIED",
                input: MissionVerdictInput {
                    cancelled: true,
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "CANCELLED",
            },
            Case {
                name: "cancelled wins even when candidate is missing and scope failed",
                input: MissionVerdictInput {
                    cancelled: true,
                    candidate_present: false,
                    candidate_scope_ok: false,
                    immutable: false,
                    audit: None,
                    tests: None,
                    ..Default::default()
                },
                expected_status: "FAILED",
                expected_reason: "CANCELLED",
            },
            Case {
                name: "missing candidate -> BLOCKED CANDIDATE_NOT_IMMUTABLE",
                input: MissionVerdictInput {
                    candidate_present: false,
                    candidate_built: false,
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "CANDIDATE_NOT_IMMUTABLE",
            },
            Case {
                name: "mutable candidate -> BLOCKED CANDIDATE_NOT_IMMUTABLE",
                input: MissionVerdictInput {
                    immutable: false,
                    candidate_immutable: false,
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "CANDIDATE_NOT_IMMUTABLE",
            },
            Case {
                name: "scope violation -> BLOCKED SCOPE_VIOLATION",
                input: MissionVerdictInput {
                    candidate_scope_ok: false,
                    scope_ok: false,
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "SCOPE_VIOLATION",
            },
            Case {
                name: "unroutable findings -> BLOCKED UNROUTABLE_FINDINGS",
                input: MissionVerdictInput {
                    unroutable_count: 1,
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "UNROUTABLE_FINDINGS",
            },
            Case {
                name: "missing audit -> BLOCKED AUDIT_UNAVAILABLE",
                input: MissionVerdictInput {
                    audit: None,
                    audit_verdict: None,
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "AUDIT_UNAVAILABLE",
            },
            Case {
                name: "audit BLOCK -> BLOCKED AUDIT_BLOCK",
                input: MissionVerdictInput {
                    audit: Some(&block_audit),
                    ..all_good.clone()
                },
                expected_status: "BLOCKED",
                expected_reason: "AUDIT_BLOCK",
            },
            Case {
                name: "audit REPAIR -> FAILED AUDIT_NOT_PASSED",
                input: MissionVerdictInput {
                    audit: Some(&repair_audit),
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "AUDIT_NOT_PASSED",
            },
            Case {
                name: "tests nonzero exit_code -> FAILED TESTS_FAILED",
                input: MissionVerdictInput {
                    tests: Some(&tests_nonzero_exit),
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "TESTS_FAILED",
            },
            Case {
                name: "tests total == 0 -> FAILED TESTS_FAILED",
                input: MissionVerdictInput {
                    tests: Some(&tests_zero_total),
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "TESTS_FAILED",
            },
            Case {
                name: "tests failed > 0 -> FAILED TESTS_FAILED",
                input: MissionVerdictInput {
                    tests: Some(&tests_with_failed),
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "TESTS_FAILED",
            },
            Case {
                name: "tests None and tests_passed false -> FAILED TESTS_FAILED",
                input: MissionVerdictInput {
                    tests: None,
                    tests_passed: false,
                    ..all_good.clone()
                },
                expected_status: "FAILED",
                expected_reason: "TESTS_FAILED",
            },
        ];

        for case in &cases {
            let out = mission_verdict(&case.input);
            assert_eq!(out.status, case.expected_status, "case: {}", case.name);
            assert_eq!(out.reason, case.expected_reason, "case: {}", case.name);
            if case.name != "all conditions met -> VERIFIED" {
                assert_ne!(
                    out.status, "VERIFIED",
                    "no omitted/failed condition may produce VERIFIED: {}",
                    case.name
                );
            }
        }

        // Exhaustive boolean hypercube over the 6 core boolean conditions + cancelled flag:
        // Verify that out of all 2^7 = 128 combinations, ONLY (cancelled=false, all 6=true) yields VERIFIED,
        // and EVERY combination with cancelled=true yields (FAILED, CANCELLED).
        let mut verified_count = 0usize;
        for mask in 0u8..128u8 {
            let cancelled = (mask & 1) != 0;
            let cand_present = (mask & 2) != 0;
            let cand_immutable = (mask & 4) != 0;
            let scope_ok = (mask & 8) != 0;
            let no_unroutable = (mask & 16) != 0;
            let audit_pass = (mask & 32) != 0;
            let tests_pass = (mask & 64) != 0;

            let input = MissionVerdictInput {
                cancelled,
                candidate_present: cand_present,
                immutable: cand_immutable,
                candidate_scope_ok: scope_ok,
                unroutable_count: if no_unroutable { 0 } else { 1 },
                audit: if audit_pass {
                    Some(&pass_audit)
                } else {
                    Some(&repair_audit)
                },
                tests: if tests_pass {
                    Some(&tests_ok)
                } else {
                    Some(&tests_with_failed)
                },
                ..Default::default()
            };
            let out = mission_verdict(&input);
            if cancelled {
                assert_eq!(out.status, "FAILED", "mask {mask:#09b}");
                assert_eq!(out.reason, "CANCELLED", "mask {mask:#09b}");
            }
            if out.status == "VERIFIED" {
                verified_count += 1;
                assert!(!cancelled);
                assert!(cand_present);
                assert!(cand_immutable);
                assert!(scope_ok);
                assert!(no_unroutable);
                assert!(audit_pass);
                assert!(tests_pass);
            }
        }
        assert_eq!(
            verified_count, 1,
            "exactly 1 of 128 boolean combinations may reach VERIFIED"
        );
    }

    #[test]
    fn s0_accepts_only_explicit_files_rejects_globs_and_overlaps() {
        // Globs are rejected
        let glob_err = validate_s0_assignments(
            &json!([
                { "id": "codex-glob", "agent": "codex", "write_scope": ["src/**"] }
            ]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(glob_err.code, "MISSION_S0_INVALID");

        // Overlapping files across agents are rejected
        let overlap_err = validate_s0_assignments(
            &json!([
                { "id": "c-1", "agent": "codex", "write_scope": ["src/sum.js"] },
                { "id": "a-1", "agent": "antigravity", "write_scope": ["src/sum.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap_err();
        assert_eq!(overlap_err.code, "MISSION_S0_INVALID");
        assert_eq!(overlap_err.reason.as_deref(), Some("OVERLAP"));

        // Duplicate agent is rejected
        let dup_agent_err = validate_s0_assignments(
            &json!([
                { "id": "c-1", "agent": "codex", "write_scope": ["src/a.js"] },
                { "id": "c-2", "agent": "codex", "write_scope": ["src/b.js"] }
            ]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(dup_agent_err.code, "MISSION_S0_INVALID");
        assert_eq!(dup_agent_err.reason.as_deref(), Some("DUPLICATE_AGENT"));

        // Empty file list is rejected
        let empty_files_err = validate_s0_assignments(
            &json!([
                { "id": "c-1", "agent": "codex", "write_scope": [] }
            ]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(empty_files_err.code, "MISSION_S0_INVALID");
        assert_eq!(empty_files_err.reason.as_deref(), Some("COUNT"));

        // Forbidden root rejected
        let bad_root = validate_s0_assignments(
            &json!([
                { "id": "c-1", "agent": "codex", "write_scope": ["package.json"] }
            ]),
            &["codex"],
        )
        .unwrap_err();
        assert_eq!(bad_root.code, "MISSION_S0_INVALID");
        assert_eq!(bad_root.reason.as_deref(), Some("INVALID_PATH"));

        // Invalid assignment id (uppercase, too short, spaces)
        for bad_id in ["A", "invalid ID", "x", ""] {
            let id_err = validate_s0_assignments(
                &json!([
                    { "id": bad_id, "agent": "codex", "write_scope": ["src/a.js"] }
                ]),
                &["codex"],
            )
            .unwrap_err();
            assert_eq!(id_err.code, "MISSION_S0_INVALID");
            assert_eq!(id_err.reason.as_deref(), Some("INVALID_ID"));
        }
    }

    #[test]
    fn s0_from_real_manifest_001_exact_files_and_bindings() {
        let path = repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_001.json");
        if !path.exists() {
            return;
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        let val: Value = serde_json::from_str(&raw).unwrap();
        let s0 = s0_from_manifest(&val, &["codex"]).unwrap();
        assert_eq!(s0.assignments.len(), 1);
        assert_eq!(s0.assignments[0].id, "codex-implementation");
        assert_eq!(s0.assignments[0].agent, "codex");
        assert_eq!(
            s0.assignments[0].write_scope,
            vec!["src/agent-history.js", "tests/agent-history.test.js"]
        );
        assert_eq!(s0.base_commit, "57e91769028abe784b520b27db2029c2c68be046");
        assert_eq!(s0.test, default_test_contract());
    }

    #[test]
    fn manifest_objective_length_boundaries_and_whitespace() {
        let manifest_path =
            repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_001.json");
        if !manifest_path.exists() {
            return;
        }
        let base_val: Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();

        let obj = |len: usize| format!("Objective {}", "x".repeat(len - 10));

        // Exactly 12 chars: valid
        let mut m12 = base_val.clone();
        m12["objective"] = json!(obj(12));
        assert!(s0_from_manifest(&m12, &["codex"]).is_ok());

        // 11 chars: invalid
        let mut m11 = base_val.clone();
        m11["objective"] = json!(obj(11));
        let err11 = s0_from_manifest(&m11, &["codex"]).unwrap_err();
        assert_eq!(err11.code, "MISSION_MANIFEST_INVALID");
        assert_eq!(err11.reason.as_deref(), Some("OBJECTIVE"));

        // Exactly 1200 chars: valid
        let mut m1200 = base_val.clone();
        m1200["objective"] = json!(obj(1200));
        assert!(s0_from_manifest(&m1200, &["codex"]).is_ok());

        // 1201 chars: invalid
        let mut m1201 = base_val.clone();
        m1201["objective"] = json!(obj(1201));
        let err1201 = s0_from_manifest(&m1201, &["codex"]).unwrap_err();
        assert_eq!(err1201.code, "MISSION_MANIFEST_INVALID");
        assert_eq!(err1201.reason.as_deref(), Some("OBJECTIVE"));

        // Whitespace untrimmed: invalid
        let mut m_space = base_val.clone();
        m_space["objective"] = json!(format!(" {}", obj(100)));
        assert_eq!(
            s0_from_manifest(&m_space, &["codex"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("OBJECTIVE")
        );

        // Newline in objective: invalid
        let mut m_nl = base_val.clone();
        m_nl["objective"] = json!(format!("{}\nmore", obj(100)));
        assert_eq!(
            s0_from_manifest(&m_nl, &["codex"])
                .unwrap_err()
                .reason
                .as_deref(),
            Some("OBJECTIVE")
        );
    }

    #[test]
    fn manifest_parse_test_command_and_bounds() {
        let cmd1 = json!("npm test (node --test)");
        let parsed1 = parse_manifest_test_command(Some(&cmd1)).unwrap();
        assert_eq!(parsed1.command, "npm test (node --test)");
        assert_eq!(parsed1.script, "node --test");

        let cmd2 = json!("node --test --experimental-test-isolation=none");
        let parsed2 = parse_manifest_test_command(Some(&cmd2)).unwrap();
        assert_eq!(
            parsed2.command,
            "node --test --experimental-test-isolation=none"
        );

        for bad in [
            None,
            Some(json!("npm test")),
            Some(json!("")),
            Some(json!("npx vitest")),
        ] {
            let err = parse_manifest_test_command(bad.as_ref()).unwrap_err();
            assert_eq!(err.code, "MISSION_MANIFEST_INVALID");
            assert_eq!(err.reason.as_deref(), Some("TEST_COMMAND"));
        }
    }

    #[test]
    fn manifest_003_disjoint_assignments_and_read_only_verified() {
        let path = repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_003.json");
        if !path.exists() {
            return;
        }
        let val: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let s0 = s0_from_manifest(&val, &["codex", "antigravity"]).unwrap();
        assert_eq!(s0.assignments.len(), 2);
        assert_eq!(s0.assignments[0].id, "codex-timeline");
        assert_eq!(s0.assignments[1].id, "antigravity-report");
        assert_eq!(s0.base_commit, "09b8df4ee08dcca81b1eafd9e34093bb1ee184e4");

        // Verified file src/agent-history.js must not be in any write scope
        for a in &s0.assignments {
            assert!(!a.write_scope.contains(&"src/agent-history.js".to_string()));
        }

        // Must reject implementers mismatch
        let mismatch1 = s0_from_manifest(&val, &["codex"]).unwrap_err();
        assert_eq!(mismatch1.reason.as_deref(), Some("IMPLEMENTERS_MISMATCH"));
        let mismatch2 = s0_from_manifest(&val, &["antigravity"]).unwrap_err();
        assert_eq!(mismatch2.reason.as_deref(), Some("IMPLEMENTERS_MISMATCH"));
    }

    #[test]
    fn manifest_004_pinned_candidate_and_disjoint_scope() {
        let manifest_path =
            repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_004.json");
        let cand_path =
            repo_root_evidence_dir("evidence-mvp-real").join("candidates/7674515b/candidate.json");
        if !manifest_path.exists() || !cand_path.exists() {
            return;
        }
        let m_val: Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
        let c_val: Value =
            serde_json::from_str(&std::fs::read_to_string(&cand_path).unwrap()).unwrap();

        let s0 = s0_from_manifest(&m_val, &["codex", "antigravity"]).unwrap();
        assert_eq!(s0.base_commit, c_val["candidate_commit"].as_str().unwrap());
        assert_eq!(s0.assignments.len(), 2);
        assert_eq!(s0.assignments[0].id, "codex-phases");
        assert_eq!(s0.assignments[1].id, "antigravity-markdown");

        // Existing files from candidate must remain read-only
        let cand_files: Vec<&str> = c_val["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["path"].as_str().unwrap())
            .collect();
        for a in &s0.assignments {
            for f in &a.write_scope {
                assert!(!cand_files.contains(&f.as_str()));
            }
        }
    }

    #[test]
    fn manifest_006_chain_rebuilds_project_from_empty_repo() {
        let manifest_path =
            repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_006.json");
        let chain_path = repo_root_evidence_dir("evidence-mvp-real").join("candidates/chain.json");
        if !manifest_path.exists() || !chain_path.exists() {
            return;
        }
        let m_val: Value =
            serde_json::from_str(&std::fs::read_to_string(&manifest_path).unwrap()).unwrap();
        let chain: Value =
            serde_json::from_str(&std::fs::read_to_string(&chain_path).unwrap()).unwrap();

        let s0 = s0_from_manifest(&m_val, &["codex", "antigravity"]).unwrap();
        assert_eq!(s0.assignments[0].id, "codex-events");
        assert_eq!(s0.assignments[1].id, "antigravity-insights");
        assert_eq!(
            s0.base_commit,
            chain["branches"]["mvp-integration-003"].as_str().unwrap()
        );
    }

    #[test]
    fn manifest_002_isolated_contract_and_supersedes() {
        let path = repo_root_evidence_dir("evidence-mvp-real").join("E2E_MANIFEST_002.json");
        if !path.exists() {
            return;
        }
        let val: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            val["project"]["test_command"],
            "node --test --experimental-test-isolation=none"
        );
        let supersedes = val["supersedes"].as_str().unwrap();
        assert!(supersedes.contains("E2E_MANIFEST_001"));

        // Instructive content outside supersedes must never mention npm test or npm run
        let mut instructive = val.clone();
        if let Some(obj) = instructive.as_object_mut() {
            obj.remove("supersedes");
        }
        let serialized = serde_json::to_string(&instructive).unwrap();
        assert!(!serialized.contains("npm test"));
        assert!(!serialized.contains("npm run"));
    }

    #[test]
    fn extract_json_object_rejects_non_object_json_types() {
        // Array at root outside fence
        let err_arr = extract_json_object_with_shape("[1, 2, 3]").unwrap_err();
        assert_eq!(err_arr.code, "MISSION_JSON_INVALID");
        assert_eq!(err_arr.reason.as_deref(), Some("NOT_AN_OBJECT"));

        // Array inside fence
        let err_fenced_arr = extract_json_object_with_shape("```json\n[1, 2, 3]\n```").unwrap_err();
        assert_eq!(err_fenced_arr.code, "MISSION_JSON_INVALID");
        assert_eq!(err_fenced_arr.reason.as_deref(), Some("NOT_AN_OBJECT"));

        // Non-JSON primitives without braces return NO_JSON
        for non_json in [
            "\"just a string\"",
            "12345",
            "true",
            "false",
            "null",
            "hello",
        ] {
            let err = extract_json_object_with_shape(non_json).unwrap_err();
            assert_eq!(err.code, "MISSION_JSON_INVALID");
            assert_eq!(err.reason.as_deref(), Some("NO_JSON"));
        }
    }

    #[test]
    fn supervisor_example_satisfies_schema_and_matches_s0_ids() {
        let s0 = sample_s0();
        let ex = supervisor_example(&s0);
        let serialized = serde_json::to_string(&ex).unwrap();
        let parsed = parse_supervisor_plan(&serialized, &s0).unwrap();
        assert_eq!(parsed.assignments.len(), 2);
        assert_eq!(parsed.assignments[0].id, "codex-core");
        assert_eq!(parsed.assignments[1].id, "agy-tests");
    }

    #[test]
    fn route_repairs_empty_findings_produces_empty_routes() {
        let s0 = sample_s0();
        let routed = route_repairs(&[], &s0);
        assert!(routed.routes.is_empty());
        assert!(routed.by_agent.is_empty());
        assert!(routed.unroutable.is_empty());
    }

    #[test]
    fn mission_verdict_audit_unavailable_when_no_verdict_supplied() {
        let input = MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            candidate_scope_ok: true,
            unroutable_count: 0,
            audit: None,
            audit_verdict: None,
            tests_passed: true,
            ..Default::default()
        };
        let out = mission_verdict(&input);
        assert_eq!(out.status, "BLOCKED");
        assert_eq!(out.reason, "AUDIT_UNAVAILABLE");
    }

    #[test]
    fn mission_verdict_precedence_hierarchy_order() {
        let pass_audit = AuditVerdict {
            verdict: "PASS".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };
        let block_audit = AuditVerdict {
            verdict: "BLOCK".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };
        let failing_tests = TestReportSummary {
            ok: false,
            command: "node --test".to_string(),
            exit_code: Some(1),
            total: Some(2),
            passed: Some(0),
            failed: Some(2),
            output: String::new(),
        };

        // 1. Cancelled wins over everything (even if candidate not immutable, scope violated, etc.)
        let out1 = mission_verdict(&MissionVerdictInput {
            cancelled: true,
            candidate_present: false,
            immutable: false,
            scope_ok: false,
            unroutable_count: 5,
            audit: Some(&block_audit),
            tests: Some(&failing_tests),
            ..Default::default()
        });
        assert_eq!(out1.status, "FAILED");
        assert_eq!(out1.reason, "CANCELLED");

        // 2. Candidate not immutable wins over scope violation
        let out2 = mission_verdict(&MissionVerdictInput {
            candidate_present: false,
            immutable: false,
            scope_ok: false,
            unroutable_count: 2,
            audit: Some(&block_audit),
            ..Default::default()
        });
        assert_eq!(out2.status, "BLOCKED");
        assert_eq!(out2.reason, "CANDIDATE_NOT_IMMUTABLE");

        // 3. Scope violation wins over unroutable findings
        let out3 = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: false,
            unroutable_count: 3,
            audit: Some(&block_audit),
            ..Default::default()
        });
        assert_eq!(out3.status, "BLOCKED");
        assert_eq!(out3.reason, "SCOPE_VIOLATION");

        // 4. Unroutable findings wins over audit BLOCK
        let out4 = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            unroutable_count: 1,
            audit: Some(&block_audit),
            ..Default::default()
        });
        assert_eq!(out4.status, "BLOCKED");
        assert_eq!(out4.reason, "UNROUTABLE_FINDINGS");

        // 5. Audit BLOCK wins over failing tests
        let out5 = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            unroutable_count: 0,
            audit: Some(&block_audit),
            tests: Some(&failing_tests),
            ..Default::default()
        });
        assert_eq!(out5.status, "BLOCKED");
        assert_eq!(out5.reason, "AUDIT_BLOCK");

        // 6. Audit REPAIR wins over failing tests (produces FAILED AUDIT_NOT_PASSED)
        let repair_audit = AuditVerdict {
            verdict: "REPAIR".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };
        let out6 = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            unroutable_count: 0,
            audit: Some(&repair_audit),
            tests: Some(&failing_tests),
            ..Default::default()
        });
        assert_eq!(out6.status, "FAILED");
        assert_eq!(out6.reason, "AUDIT_NOT_PASSED");

        // 7. PASS audit + passing tests -> VERIFIED
        let out7 = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            unroutable_count: 0,
            audit: Some(&pass_audit),
            tests_passed: true,
            ..Default::default()
        });
        assert_eq!(out7.status, "VERIFIED");
    }

    #[test]
    fn mission_verdict_alternative_field_pairs_matrix() {
        let pass_audit = AuditVerdict {
            verdict: "PASS".to_string(),
            summary: String::new(),
            findings: vec![],
            engine_reason: None,
        };
        let tests_ok = TestReportSummary {
            ok: true,
            command: "node --test".to_string(),
            exit_code: Some(0),
            total: Some(1),
            passed: Some(1),
            failed: Some(0),
            output: String::new(),
        };

        // Test candidate_present vs candidate_built
        for (pres, built) in [(true, false), (false, true), (true, true)] {
            let out = mission_verdict(&MissionVerdictInput {
                candidate_present: pres,
                candidate_built: built,
                immutable: true,
                scope_ok: true,
                audit: Some(&pass_audit),
                tests: Some(&tests_ok),
                ..Default::default()
            });
            assert_eq!(out.status, "VERIFIED");
        }
        let out_no_pres_or_built = mission_verdict(&MissionVerdictInput {
            candidate_present: false,
            candidate_built: false,
            immutable: true,
            scope_ok: true,
            audit: Some(&pass_audit),
            tests: Some(&tests_ok),
            ..Default::default()
        });
        assert_eq!(out_no_pres_or_built.status, "BLOCKED");
        assert_eq!(out_no_pres_or_built.reason, "CANDIDATE_NOT_IMMUTABLE");

        // Test immutable vs candidate_immutable
        for (imm, cand_imm) in [(true, false), (false, true), (true, true)] {
            let out = mission_verdict(&MissionVerdictInput {
                candidate_present: true,
                immutable: imm,
                candidate_immutable: cand_imm,
                scope_ok: true,
                audit: Some(&pass_audit),
                tests: Some(&tests_ok),
                ..Default::default()
            });
            assert_eq!(out.status, "VERIFIED");
        }
        let out_no_imm = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: false,
            candidate_immutable: false,
            scope_ok: true,
            audit: Some(&pass_audit),
            tests: Some(&tests_ok),
            ..Default::default()
        });
        assert_eq!(out_no_imm.status, "BLOCKED");
        assert_eq!(out_no_imm.reason, "CANDIDATE_NOT_IMMUTABLE");

        // Test candidate_scope_ok vs scope_ok
        for (c_scope, scope) in [(true, false), (false, true), (true, true)] {
            let out = mission_verdict(&MissionVerdictInput {
                candidate_present: true,
                immutable: true,
                candidate_scope_ok: c_scope,
                scope_ok: scope,
                audit: Some(&pass_audit),
                tests: Some(&tests_ok),
                ..Default::default()
            });
            assert_eq!(out.status, "VERIFIED");
        }
        let out_no_scope = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            candidate_scope_ok: false,
            scope_ok: false,
            audit: Some(&pass_audit),
            tests: Some(&tests_ok),
            ..Default::default()
        });
        assert_eq!(out_no_scope.status, "BLOCKED");
        assert_eq!(out_no_scope.reason, "SCOPE_VIOLATION");

        // Test audit vs audit_verdict
        let out_str_pass = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            audit: None,
            audit_verdict: Some("PASS".to_string()),
            tests: Some(&tests_ok),
            ..Default::default()
        });
        assert_eq!(out_str_pass.status, "VERIFIED");

        // Test tests vs tests_passed
        let out_bool_tests = mission_verdict(&MissionVerdictInput {
            candidate_present: true,
            immutable: true,
            scope_ok: true,
            audit: Some(&pass_audit),
            tests: None,
            tests_passed: true,
            ..Default::default()
        });
        assert_eq!(out_bool_tests.status, "VERIFIED");
    }

    #[test]
    fn supervisor_plan_accepts_clean_empty_integration_notes_or_valid_notes() {
        let s0 = sample_s0();
        let plan_with_notes = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "Code core." },
                    { "assignment_id": "agy-tests", "instructions": "Write tests." }
                ],
                "integration_notes": "All modules connect via standard exports."
            }))
            .unwrap(),
            &s0,
        )
        .unwrap();
        assert_eq!(
            plan_with_notes.integration_notes,
            "All modules connect via standard exports."
        );

        let plan_empty_notes = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "Code core." },
                    { "assignment_id": "agy-tests", "instructions": "Write tests." }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap();
        assert_eq!(plan_empty_notes.integration_notes, "");
    }

    #[test]
    fn audit_verdict_parses_markdown_fenced_json_with_preamble() {
        let text =
            "Here is the audit verdict:\n```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```\n";
        let parsed = parse_audit_verdict(text).unwrap();
        assert_eq!(parsed.verdict, "PASS");
        assert!(parsed.findings.is_empty());

        let repair_fenced = "```json\n{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/a.js\",\"problem\":\"fix needed\",\"fix\":\"change return\"}]}\n```";
        let parsed_repair = parse_audit_verdict(repair_fenced).unwrap();
        assert_eq!(parsed_repair.verdict, "REPAIR");
        assert_eq!(parsed_repair.findings.len(), 1);
        assert_eq!(parsed_repair.findings[0].file, "src/a.js");
    }

    #[test]
    fn repair_prompt_formats_empty_findings_and_missing_test_report() {
        let s0 = sample_s0();
        let plan = supervisor_example(&s0);
        let parsed = parse_supervisor_plan(&serde_json::to_string(&plan).unwrap(), &s0).unwrap();
        let prompt = repair_prompt(
            "Test objective",
            &parsed.assignments[0],
            &[],
            None,
            "npm test (node --test)",
            "",
            &[],
        )
        .unwrap();
        assert!(prompt.contains("exit n/a, n/a/n/a passed"));
        assert!(!prompt.contains("Test output tail:"));
    }

    #[test]
    fn context_files_block_formatting_and_prompt_injection() {
        let files = vec![
            ContextFileContent {
                path: "plantilla/index.html".to_string(),
                sha256: "abc123def456".to_string(),
                content: "<!DOCTYPE html><html><body>Template</body></html>".to_string(),
            },
            ContextFileContent {
                path: "docs/spec.md".to_string(),
                sha256: "789xyz000111".to_string(),
                content: "# Specification\nMust follow guidelines.".to_string(),
            },
        ];

        let block = format_context_files_block(&files).unwrap();
        assert!(block.contains("Read-only reference material from repository base commit:"));
        assert!(block
            .contains("--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: abc123def456) ---"));
        assert!(block.contains("<!DOCTYPE html><html><body>Template</body></html>"));
        assert!(block.contains("--- END READ-ONLY FILE: plantilla/index.html ---"));
        assert!(block.contains("--- BEGIN READ-ONLY FILE: docs/spec.md (sha256: 789xyz000111) ---"));
        assert!(block.contains("# Specification\nMust follow guidelines."));
        assert!(block.contains("--- END READ-ONLY FILE: docs/spec.md ---"));

        // When empty, block is None
        assert!(format_context_files_block(&[]).is_none());

        let s0 = sample_s0();
        let repo_files = vec![
            "README.md".to_string(),
            "package.json".to_string(),
            "plantilla/index.html".to_string(),
        ];

        // Supervisor prompt with context files
        let sup_prompt = supervisor_prompt(&SupervisorPromptOptions {
            objective: "Copy template and build app.",
            assignments: &s0,
            files: &repo_files,
            acceptance: "npm test (node --test)",
            provider: "Claude",
            context_files: &files,
        })
        .unwrap();

        assert!(sup_prompt.contains(
            "Existing repository files: [\"README.md\",\"package.json\",\"plantilla/index.html\"]."
        ));
        assert!(!sup_prompt.contains("Existing repository files: []."));
        assert!(sup_prompt
            .contains("--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: abc123def456) ---"));
        assert!(sup_prompt
            .contains("--- BEGIN READ-ONLY FILE: docs/spec.md (sha256: 789xyz000111) ---"));

        // Implementer prompt with context files
        let parsed_plan = parse_supervisor_plan(
            &serde_json::to_string(&supervisor_example(&s0)).unwrap(),
            &s0,
        )
        .unwrap();
        let impl_prompt = implementer_prompt(
            "Copy template and build app.",
            &parsed_plan.assignments[0],
            "/tmp/wt-codex",
            "npm test (node --test)",
            &files,
        )
        .unwrap();

        assert!(impl_prompt
            .contains("--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: abc123def456) ---"));
        assert!(impl_prompt
            .contains("--- BEGIN READ-ONLY FILE: docs/spec.md (sha256: 789xyz000111) ---"));

        // Implementer prompt without context files
        let impl_clean = implementer_prompt(
            "Copy template and build app.",
            &parsed_plan.assignments[0],
            "/tmp/wt-codex",
            "npm test (node --test)",
            &[],
        )
        .unwrap();
        assert!(!impl_clean.contains("BEGIN READ-ONLY FILE"));

        // Repair prompt with context files
        let rep_prompt = repair_prompt(
            "Copy template and build app.",
            &parsed_plan.assignments[0],
            &[],
            None,
            "npm test (node --test)",
            "",
            &files,
        )
        .unwrap();
        assert!(rep_prompt
            .contains("--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: abc123def456) ---"));
    }
}
