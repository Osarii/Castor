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

#[derive(Debug, Clone)]
pub struct SupervisorPromptOptions<'a> {
    pub objective: &'a str,
    pub assignments: &'a [S0Assignment],
    pub files: &'a [String],
    pub acceptance: &'a str,
    pub provider: &'a str,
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
) -> Result<String, ContractError> {
    let accepted = acceptance_instruction(acceptance)?;
    Ok([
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
        accepted,
    ]
    .join("\n"))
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
    use crate::contracts::validate_s0_assignments;

    #[test]
    fn extract_json_object_with_shape_handles_json_fences_preamble_and_rejects_ambiguous() {
        let direct =
            extract_json_object_with_shape("{\"verdict\":\"PASS\",\"findings\":[]}").unwrap();
        assert_eq!(direct.shape, "json");

        let fenced = extract_json_object_with_shape(
            "Here is the plan:\n```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```",
        )
        .unwrap();
        assert_eq!(fenced.shape, "fenced_json");

        let preamble = extract_json_object_with_shape(
            "I checked {the files}.\n{\"verdict\":\"PASS\",\"findings\":[]}",
        )
        .unwrap();
        assert_eq!(preamble.shape, "preamble_json");

        let ambig =
            extract_json_object_with_shape("{\"a\":1}\n{\"verdict\":\"PASS\",\"findings\":[]}")
                .unwrap_err();
        assert_eq!(ambig.code, "MISSION_JSON_INVALID");
        assert_eq!(ambig.reason.as_deref(), Some("AMBIGUOUS_OBJECTS"));
    }

    #[test]
    fn supervisor_plan_binds_instructions_to_s0_and_rejects_extra_or_missing_keys() {
        let s0 = validate_s0_assignments(
            &json!([
                { "id": "codex-core", "agent": "codex", "write_scope": ["src/a.js"] },
                { "id": "agy-tests", "agent": "antigravity", "write_scope": ["tests/a.test.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap();

        let reply = serde_json::to_string(&json!({
            "assignments": [
                { "assignment_id": "codex-core", "instructions": "Export add(a, b) from src/a.js." },
                { "assignment_id": "agy-tests", "instructions": "Test add(2, 3) === 5." }
            ],
            "integration_notes": "Clean split."
        }))
        .unwrap();

        let plan = parse_supervisor_plan(&reply, &s0).unwrap();
        assert_eq!(plan.assignments.len(), 2);
        assert_eq!(plan.assignments[0].write_scope, vec!["src/a.js"]);

        let extra_err = parse_supervisor_plan(
            &serde_json::to_string(&json!({
                "assignments": [
                    { "assignment_id": "codex-core", "instructions": "x", "write_scope": ["src/b.js"] }
                ],
                "integration_notes": ""
            }))
            .unwrap(),
            &s0,
        )
        .unwrap_err();
        assert_eq!(extra_err.code, "SUPERVISOR_PLAN_INVALID");
        assert_eq!(extra_err.reason.as_deref(), Some("UNEXPECTED_KEYS"));
    }

    #[test]
    fn audit_verdict_and_repair_routing_and_mission_verdict_enforce_all_rules() {
        let s0 = validate_s0_assignments(
            &json!([
                { "id": "codex-core", "agent": "codex", "write_scope": ["src/a.js"] },
                { "id": "agy-tests", "agent": "antigravity", "write_scope": ["tests/a.test.js"] }
            ]),
            &["codex", "antigravity"],
        )
        .unwrap();

        let pass = parse_audit_verdict("{\"verdict\":\"PASS\",\"findings\":[]}").unwrap();
        assert_eq!(pass.verdict, "PASS");

        let pass_with_finding = parse_audit_verdict(
            "{\"verdict\":\"PASS\",\"findings\":[{\"file\":\"src/a.js\",\"problem\":\"p\",\"fix\":\"f\"}]}",
        )
        .unwrap_err();
        assert_eq!(pass_with_finding.code, "AUDIT_PASS_WITH_FINDINGS");

        let repair = parse_audit_verdict(
            "{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/a.js\",\"problem\":\"p\",\"fix\":\"f\"},{\"file\":\"src/other.js\",\"problem\":\"p2\",\"fix\":\"f2\"}]}",
        )
        .unwrap();
        let routed = route_repairs(&repair.findings, &s0);
        assert_eq!(routed.routes.get("codex").unwrap().len(), 1);
        assert_eq!(routed.unroutable.len(), 1);

        let tests_ok = TestReportSummary {
            exit_code: Some(0),
            total: Some(1),
            passed: Some(1),
            failed: Some(0),
            output: String::new(),
            ..Default::default()
        };
        let v = mission_verdict(&MissionVerdictInput {
            tests: Some(&tests_ok),
            candidate_present: true,
            candidate_scope_ok: true,
            audit: Some(&pass),
            immutable: true,
            ..Default::default()
        });
        assert_eq!(v.status, "VERIFIED");
    }
}
