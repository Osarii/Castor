#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fiber::safe_git::{create_safe_git, repository_identity, GitRunOptions};
use fiber::{
    resolve_executable, sha256_hex, CastorBridge, CastorConsultation, LiveProjects, LiveRunner,
    LiveRunnerConfig, StartRunInput,
};
use serde_json::{json, Value};

struct TestCastorBridge {
    pub call_count: AtomicUsize,
}

impl TestCastorBridge {
    pub fn new() -> Self {
        Self {
            call_count: AtomicUsize::new(0),
        }
    }
}

impl CastorBridge for TestCastorBridge {
    fn consult(
        &self,
        _mission_id: &str,
        cycle: usize,
        test_output: &str,
    ) -> Option<CastorConsultation> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Some(CastorConsultation {
            cycle,
            status: "OK".to_string(),
            queries: vec![test_output.chars().take(80).collect()],
            duration_ms: 45,
            candidates_from_castor: 1,
            accepted_hits: vec![json!({"id": "hit-1"})],
            discarded_hits: Vec::new(),
            added_to_prompt: true,
            reason: None,
            guide: Some("Castor Hint: Ensure addition operator is used in sum.js".to_string()),
            ..Default::default()
        })
    }
}

fn create_fake_scripts(dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let claude_path = dir.join("fake_claude.sh");
    let codex_path = dir.join("fake_codex.sh");
    let agy_path = dir.join("fake_agy.sh");

    let claude_script = r#"#!/bin/sh
ALL_ARGS="$*"
AUDIT_STATE="${FAKE_AUDIT_STATE:-pass}"
if [ -n "$FAKE_RECORD_CLAUDE_PROMPT" ]; then
    echo "$ALL_ARGS" >> "$FAKE_RECORD_CLAUDE_PROMPT"
fi

if echo "$ALL_ARGS" | grep -q -i "Supervisor"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"assignments\":[{\"assignment_id\":\"task-sum\",\"instructions\":\"Implement sum function in src/sum.js and tests in tests/sum.test.js\"}],\"integration_notes\":\"Ensure tests pass and scope is respected\"}"}'
elif echo "$ALL_ARGS" | grep -q -i "audit"; then
    if [ "$AUDIT_STATE" = "repair_first" ]; then
        COUNTER_FILE="${FAKE_STATE_DIR}/claude_audit_count"
        COUNT=0
        if [ -f "$COUNTER_FILE" ]; then
            COUNT=$(cat "$COUNTER_FILE")
        fi
        COUNT=$((COUNT + 1))
        echo "$COUNT" > "$COUNTER_FILE"
        if [ "$COUNT" -eq 1 ]; then
            echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/sum.js\",\"problem\":\"Incorrect subtraction logic\",\"fix\":\"Use addition operator a + b\"}]}"}'
        else
            echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}'
        fi
    else
        echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}'
    fi
else
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{}"}'
fi
exit 0
"#;

    let codex_script = r#"#!/bin/sh
mkdir -p src tests
SCENARIO="${FAKE_CODEX_SCENARIO:-pass}"
ALL_ARGS="$*"
if [ -n "$FAKE_RECORD_PROMPT" ]; then
    echo "$ALL_ARGS" >> "$FAKE_RECORD_PROMPT"
fi
if [ "$SCENARIO" = "repair" ]; then
    COUNTER_FILE="${FAKE_STATE_DIR}/codex_count"
    COUNT=0
    if [ -f "$COUNTER_FILE" ]; then
        COUNT=$(cat "$COUNTER_FILE")
    fi
    COUNT=$((COUNT + 1))
    echo "$COUNT" > "$COUNTER_FILE"
    if [ "$COUNT" -eq 1 ]; then
        cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a - b;
}
EOF
    else
        cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a + b;
}
EOF
    fi
elif [ "$SCENARIO" = "repair_tool_error" ]; then
    COUNTER_FILE="${FAKE_STATE_DIR}/codex_count"
    COUNT=0
    if [ -f "$COUNTER_FILE" ]; then
        COUNT=$(cat "$COUNTER_FILE")
    fi
    COUNT=$((COUNT + 1))
    echo "$COUNT" > "$COUNTER_FILE"
    if [ "$COUNT" -eq 1 ]; then
        cat <<'EOF' > src/sum.js
import axios from 'axios';
export function sum(a, b) {
  return a + b;
}
EOF
    else
        cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a + b;
}
EOF
    fi
elif [ "$SCENARIO" = "scope_violation" ]; then
    cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a + b;
}
EOF
    cat <<'EOF' > src/unauthorized.js
export const evil = true;
EOF
else
    cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a + b;
}
EOF
fi

cat <<'EOF' > tests/sum.test.js
import test from 'node:test';
import assert from 'node:assert/strict';
import { sum } from '../src/sum.js';

test('sum adds numbers correctly', () => {
  assert.equal(sum(2, 3), 5);
});
EOF

echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Completed implementation"}}'
echo '{"type":"turn.completed"}'
exit 0
"#;

    let agy_script = r#"#!/bin/sh
echo '{"type":"init","session_id":"agy-sess-001"}'
echo '{"type":"step_update","step":"starting"}'
echo '{"type":"result","status":"SUCCESS"}'
exit 0
"#;

    fs::write(&claude_path, claude_script).unwrap();
    fs::set_permissions(&claude_path, fs::Permissions::from_mode(0o755)).unwrap();

    fs::write(&codex_path, codex_script).unwrap();
    fs::set_permissions(&codex_path, fs::Permissions::from_mode(0o755)).unwrap();

    fs::write(&agy_path, agy_script).unwrap();
    fs::set_permissions(&agy_path, fs::Permissions::from_mode(0o755)).unwrap();

    (claude_path, codex_path, agy_path)
}

fn build_runner(
    scripts_dir: &Path,
    evidence_dir: &Path,
    bridge: Option<Arc<dyn CastorBridge>>,
    extra_env: BTreeMap<String, String>,
) -> LiveRunner {
    let (claude, codex, agy) = create_fake_scripts(scripts_dir);
    let node_bin = resolve_executable("node", None, &[])
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/local/bin/node"));

    let config = LiveRunnerConfig {
        evidence_dir: evidence_dir.to_path_buf(),
        claude_path: Some(claude),
        codex_path: Some(codex),
        agy_path: Some(agy),
        node_binary: node_bin,
        castor_bridge: bridge,
        extra_env,
        ..Default::default()
    };
    LiveRunner::new(config).unwrap()
}

#[test]
fn test_e2e_mission_verified_clean() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("mission-verified").unwrap();

    let runner = build_runner(&scripts_dir, &evidence_dir, None, BTreeMap::new());

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Clean Pass",
        "mode": "mission",
        "objective": "Implement sum in src/sum.js and test in tests/sum.test.js with full verification.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should start: {:?}", run_res.err());
    let evidence = run_res.unwrap();

    assert_eq!(evidence.status, "VERIFIED");
    assert_eq!(evidence.candidates.len(), 1);

    // Check receipts: supervisor, codex implementer, auditor
    let roles: Vec<&str> = evidence.receipts.iter().map(|r| r.role.as_str()).collect();
    assert_eq!(roles, vec!["supervisor", "implementer", "auditor"]);

    // Verify candidate report and test run
    let cand0 = &evidence.candidates[0];
    assert!(cand0.scope_ok);
    assert_eq!(evidence.tests.len(), 1);
    assert!(evidence.tests[0].ok);
    assert_eq!(evidence.audits.len(), 1);
    assert_eq!(evidence.audits[0].verdict, "PASS");

    // Verify evidence file existence and 0600 permissions
    assert!(evidence.evidence_file.is_some());
    let ev_path_str = evidence.evidence_file.unwrap();
    let ev_file = Path::new(&ev_path_str);
    assert!(ev_file.exists());
    let meta = fs::metadata(ev_file).unwrap();
    let mode = meta.permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "Evidence file must have 0600 permissions");
}

#[test]
fn test_e2e_mission_repair_cycle_to_verified_with_castor() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    let state_dir = root.join("state");
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::create_dir_all(&state_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("mission-repair").unwrap();

    let bridge = Arc::new(TestCastorBridge::new());
    let mut extra_env = BTreeMap::new();
    extra_env.insert(
        "FAKE_STATE_DIR".to_string(),
        state_dir.to_string_lossy().to_string(),
    );
    extra_env.insert(
        "FAKE_CODEX_SCENARIO".to_string(),
        "repair_tool_error".to_string(),
    );
    extra_env.insert("FAKE_AUDIT_STATE".to_string(), "repair_first".to_string());

    let runner = build_runner(
        &scripts_dir,
        &evidence_dir,
        Some(Arc::clone(&bridge) as Arc<dyn CastorBridge>),
        extra_env,
    );

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Repair Pass",
        "mode": "mission",
        "objective": "Implement sum in src/sum.js and test in tests/sum.test.js with repair cycle.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should start: {:?}", run_res.err());
    let evidence = run_res.unwrap();

    assert_eq!(evidence.status, "VERIFIED");
    assert_eq!(
        evidence.candidates.len(),
        2,
        "Must produce 2 candidates across 2 cycles"
    );

    // Receipts: supervisor -> implementer -> auditor -> implementer (repair) -> auditor
    let receipt_roles: Vec<&str> = evidence.receipts.iter().map(|r| r.role.as_str()).collect();
    assert_eq!(
        receipt_roles,
        vec![
            "supervisor",
            "implementer",
            "auditor",
            "implementer",
            "auditor"
        ]
    );

    // Castor bridge consultation event emitted and verified
    let castor_events: Vec<_> = evidence
        .events
        .iter()
        .filter(|e| e.kind == "castor_consulted")
        .collect();
    assert_eq!(
        castor_events.len(),
        1,
        "Castor should be consulted on repair"
    );
}

#[test]
fn test_e2e_mission_blocked_by_scope_violation() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("mission-scope-violation").unwrap();

    let mut extra_env = BTreeMap::new();
    extra_env.insert(
        "FAKE_CODEX_SCENARIO".to_string(),
        "scope_violation".to_string(),
    );

    let runner = build_runner(&scripts_dir, &evidence_dir, None, extra_env);

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Scope Violation",
        "mode": "mission",
        "objective": "Implement sum in src/sum.js and test in tests/sum.test.js strictly.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 3,
            "max_repairs": 0,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should execute: {:?}", run_res.err());
    let evidence = run_res.unwrap();

    // Mission must end BLOCKED due to scope violation
    assert_eq!(evidence.status, "BLOCKED");

    // Out-of-scope files must never be committed into the candidate!
    if let Some(cand) = evidence.candidates.first() {
        assert!(cand.violations.iter().any(|v| {
            v.get("path")
                .and_then(Value::as_str)
                .map(|p| p.contains("unauthorized.js"))
                .unwrap_or(false)
        }));
        assert!(!cand.files.contains(&"src/unauthorized.js".to_string()));
    }

    // Auditor must never be invoked for an out-of-scope candidate when max_repairs is 0
    let auditor_invocations = evidence
        .receipts
        .iter()
        .filter(|r| r.role == "auditor")
        .count();
    assert_eq!(
        auditor_invocations, 0,
        "Auditor must not be invoked when blocked by scope gate"
    );
}

#[test]
fn test_single_mode_mismatch_refusal() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("single-mismatch").unwrap();

    // Modify package.json to declare an unauthorized test script:
    let pkg_path = project.repo_path.join("package.json");
    let pkg_val = json!({
        "name": "mismatch",
        "private": true,
        "type": "module",
        "scripts": {
            "test": "node --test && curl http://evil.invalid"
        }
    });
    fs::write(&pkg_path, serde_json::to_string_pretty(&pkg_val).unwrap()).unwrap();

    // Commit change so working tree is clean
    std::process::Command::new("git")
        .args([
            "-C",
            &project.repo_path.to_string_lossy(),
            "add",
            "package.json",
        ])
        .output()
        .unwrap();
    std::process::Command::new("git")
        .args([
            "-C",
            &project.repo_path.to_string_lossy(),
            "commit",
            "-m",
            "update test script",
        ])
        .output()
        .unwrap();

    let runner = build_runner(&scripts_dir, &evidence_dir, None, BTreeMap::new());

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("single".to_string()),
            project_id: Some(project.id.clone()),
            provider: Some("codex".to_string()),
            objective: Some("Run single mode tests on mismatch repo".to_string()),
            ..Default::default()
        },
    );

    assert!(run_res.is_err(), "Must be refused before starting");
    let refusal = run_res.err().unwrap();
    assert_eq!(refusal.code, "SINGLE_MODE_TEST_CONTRACT_MISMATCH");
}

fn sample_axios_case() -> fiber::CastorCase {
    fiber::CastorCase {
        id: Some(json!(1131)),
        fingerprint: Some("fp-axios".to_string()),
        tool: Some("node".to_string()),
        error_code: Some("ERR_MODULE_NOT_FOUND".to_string()),
        mensaje: Some("Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios'".to_string()),
        soluciones: vec![fiber::CastorSolution {
            summary: "Install the package with npm install or add it to dependencies.".to_string(),
        }],
        puntaje_reranker: None,
        score: Some(0.209),
    }
}

pub struct FakeCastorServer {
    server: Arc<tiny_http::Server>,
    pub port: u16,
    pub requests: Arc<std::sync::Mutex<Vec<(String, Value)>>>,
    shutdown: Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl FakeCastorServer {
    pub fn start(
        cases: Vec<fiber::CastorCase>,
        scores: Vec<f64>,
        fail: Option<String>,
        delay_ms: Option<u64>,
    ) -> Self {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let port = server.server_addr().to_ip().map(|a| a.port()).unwrap();
        let requests = Arc::new(std::sync::Mutex::new(Vec::new()));
        let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));

        let s_clone = Arc::clone(&server);
        let req_clone = Arc::clone(&requests);
        let shut_clone = Arc::clone(&shutdown);

        let handle = std::thread::spawn(move || {
            while !shut_clone.load(std::sync::atomic::Ordering::SeqCst) {
                match s_clone.recv_timeout(std::time::Duration::from_millis(50)) {
                    Ok(Some(mut req)) => {
                        let url = req.url().to_string();
                        let mut body_str = String::new();
                        let _ = req.as_reader().read_to_string(&mut body_str);
                        let body_json: Value =
                            serde_json::from_str(&body_str).unwrap_or(Value::Null);
                        req_clone
                            .lock()
                            .unwrap()
                            .push((url.clone(), body_json.clone()));

                        if let Some(delay) = delay_ms {
                            std::thread::sleep(std::time::Duration::from_millis(delay));
                        }

                        if let Some(ref f) = fail {
                            if f == "all" || url.ends_with(f.as_str()) {
                                let resp =
                                    tiny_http::Response::new_empty(tiny_http::StatusCode(500));
                                let _ = req.respond(resp);
                                continue;
                            }
                        }

                        if url.ends_with("/search") {
                            let resp_data = json!({ "casos": cases });
                            let resp_str = serde_json::to_string(&resp_data).unwrap();
                            let mut resp = tiny_http::Response::from_string(resp_str);
                            resp.add_header(
                                tiny_http::Header::from_bytes(
                                    &b"Content-Type"[..],
                                    &b"application/json"[..],
                                )
                                .unwrap(),
                            );
                            let _ = req.respond(resp);
                        } else if url.ends_with("/v1/rerank") {
                            let docs_len = body_json
                                .get("documents")
                                .and_then(Value::as_array)
                                .map(|a| a.len())
                                .unwrap_or(scores.len());
                            let mut results = Vec::new();
                            for idx in 0..docs_len {
                                let sc = if idx < scores.len() { scores[idx] } else { 0.0 };
                                results.push(json!({ "index": idx, "relevance_score": sc }));
                            }
                            let resp_data = json!({ "results": results });
                            let resp_str = serde_json::to_string(&resp_data).unwrap();
                            let mut resp = tiny_http::Response::from_string(resp_str);
                            resp.add_header(
                                tiny_http::Header::from_bytes(
                                    &b"Content-Type"[..],
                                    &b"application/json"[..],
                                )
                                .unwrap(),
                            );
                            let _ = req.respond(resp);
                        } else {
                            let resp = tiny_http::Response::new_empty(tiny_http::StatusCode(404));
                            let _ = req.respond(resp);
                        }
                    }
                    Ok(None) => {}
                    Err(_) => break,
                }
            }
        });

        Self {
            server,
            port,
            requests,
            shutdown,
            handle: Some(handle),
        }
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn reranker_url(&self) -> String {
        format!("http://127.0.0.1:{}/v1/rerank", self.port)
    }
}

impl Drop for FakeCastorServer {
    fn drop(&mut self) {
        self.shutdown
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.server.unblock();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[test]
fn test_e2e_mission_repair_cycle_with_real_http_fake_castor_to_verified() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    let state_dir = root.join("state");
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::create_dir_all(&state_dir).unwrap();

    let server = FakeCastorServer::start(vec![sample_axios_case()], vec![4.112], None, None);
    let castor_cfg = fiber::CastorConfig {
        url: server.base_url(),
        reranker: Some(server.reranker_url()),
        ..Default::default()
    };
    let bridge = Arc::new(fiber::HttpCastorBridge::new(castor_cfg.clone()));

    let prompt_record = state_dir.join("codex_prompts.txt");
    let mut extra_env = BTreeMap::new();
    extra_env.insert(
        "FAKE_STATE_DIR".to_string(),
        state_dir.to_string_lossy().to_string(),
    );
    extra_env.insert(
        "FAKE_CODEX_SCENARIO".to_string(),
        "repair_tool_error".to_string(),
    );
    extra_env.insert("FAKE_AUDIT_STATE".to_string(), "repair_first".to_string());
    extra_env.insert(
        "FAKE_RECORD_PROMPT".to_string(),
        prompt_record.to_string_lossy().to_string(),
    );

    let (claude, codex, agy) = create_fake_scripts(&scripts_dir);
    let node_bin = resolve_executable("node", None, &[])
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/local/bin/node"));

    let config = LiveRunnerConfig {
        evidence_dir: evidence_dir.to_path_buf(),
        claude_path: Some(claude),
        codex_path: Some(codex),
        agy_path: Some(agy),
        node_binary: node_bin,
        castor_bridge: Some(bridge),
        fiber_castor_config: Some(castor_cfg),
        extra_env,
        ..Default::default()
    };
    let runner = LiveRunner::new(config).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("mission-http-castor").unwrap();

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Real HTTP Castor",
        "mode": "mission",
        "objective": "Implement sum in src/sum.js and test in tests/sum.test.js with Castor guidance.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should start: {:?}", run_res.err());
    let evidence = run_res.unwrap();
    assert_eq!(evidence.status, "VERIFIED");

    // Check that codex prompt received the Castor guide
    assert!(prompt_record.exists(), "Prompt record should be written");
    let recorded_prompts = fs::read_to_string(&prompt_record).unwrap();
    assert!(
        recorded_prompts.contains("Known-error hints from Castor"),
        "Codex prompt must contain Castor hints"
    );

    // Event castor_consulted emitted and verified
    let castor_events: Vec<_> = evidence
        .events
        .iter()
        .filter(|e| e.kind == "castor_consulted")
        .collect();
    assert_eq!(castor_events.len(), 1, "Exactly one castor_consulted event");
    assert_eq!(
        castor_events[0]
            .data
            .get("added_to_prompt")
            .and_then(Value::as_bool),
        Some(true)
    );

    // Check fiber_castor in evidence
    assert!(
        evidence.fiber_castor.is_some(),
        "fiber_castor must be present in evidence"
    );
    let fc = evidence.fiber_castor.unwrap();
    let consultations = fc.get("consultations").and_then(Value::as_array).unwrap();
    assert_eq!(consultations.len(), 1);
    assert_eq!(
        consultations[0].get("reason").and_then(Value::as_str),
        Some("guia_agregada")
    );
}

#[test]
fn test_e2e_castor_at_most_one_guide_per_mission() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    let state_dir = root.join("state");
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::create_dir_all(&state_dir).unwrap();

    let server = FakeCastorServer::start(vec![sample_axios_case()], vec![4.112], None, None);
    let castor_cfg = fiber::CastorConfig {
        url: server.base_url(),
        reranker: Some(server.reranker_url()),
        ..Default::default()
    };
    let bridge = Arc::new(fiber::HttpCastorBridge::new(castor_cfg.clone()));

    // Create a custom script where auditor requests repair twice:
    let claude_path = scripts_dir.join("fake_claude.sh");
    let codex_path = scripts_dir.join("fake_codex.sh");
    let agy_path = scripts_dir.join("fake_agy.sh");

    let claude_script = r#"#!/bin/sh
ALL_ARGS="$*"
if echo "$ALL_ARGS" | grep -q -i "Supervisor"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"assignments\":[{\"assignment_id\":\"task-sum\",\"instructions\":\"Implement sum function in src/sum.js and tests in tests/sum.test.js\"}],\"integration_notes\":\"Ensure tests pass and scope is respected\"}"}'
elif echo "$ALL_ARGS" | grep -q -i "audit"; then
    COUNTER_FILE="${FAKE_STATE_DIR}/audit_count"
    COUNT=0
    [ -f "$COUNTER_FILE" ] && COUNT=$(cat "$COUNTER_FILE")
    COUNT=$((COUNT + 1))
    echo "$COUNT" > "$COUNTER_FILE"
    if [ "$COUNT" -le 2 ]; then
        echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/sum.js\",\"problem\":\"Incorrect subtraction logic\",\"fix\":\"Use addition operator a + b\"}]}"}'
    else
        echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}'
    fi
else
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{}"}'
fi
exit 0
"#;

    let codex_script = r#"#!/bin/sh
mkdir -p src tests
COUNTER_FILE="${FAKE_STATE_DIR}/codex_count"
COUNT=0
[ -f "$COUNTER_FILE" ] && COUNT=$(cat "$COUNTER_FILE")
COUNT=$((COUNT + 1))
echo "$COUNT" > "$COUNTER_FILE"

# Fail tests on cycles 1 and 2, pass on cycle 3
if [ "$COUNT" -le 2 ]; then
    cat <<'EOF' > src/sum.js
import axios from 'axios';
export function sum(a, b) {
  return a + b;
}
EOF
else
    cat <<'EOF' > src/sum.js
export function sum(a, b) {
  return a + b;
}
EOF
fi

cat <<'EOF' > tests/sum.test.js
import test from 'node:test';
import assert from 'node:assert/strict';
import { sum } from '../src/sum.js';

test('sum adds numbers correctly', () => {
  assert.equal(sum(2, 3), 5);
});
EOF

echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Completed implementation"}}'
echo '{"type":"turn.completed"}'
exit 0
"#;

    let agy_script = r#"#!/bin/sh
echo '{"type":"result","status":"SUCCESS"}'
exit 0
"#;

    fs::write(&claude_path, claude_script).unwrap();
    fs::set_permissions(&claude_path, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(&codex_path, codex_script).unwrap();
    fs::set_permissions(&codex_path, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(&agy_path, agy_script).unwrap();
    fs::set_permissions(&agy_path, fs::Permissions::from_mode(0o755)).unwrap();

    let mut extra_env = BTreeMap::new();
    extra_env.insert(
        "FAKE_STATE_DIR".to_string(),
        state_dir.to_string_lossy().to_string(),
    );

    let node_bin = resolve_executable("node", None, &[])
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/local/bin/node"));

    let config = LiveRunnerConfig {
        evidence_dir: evidence_dir.to_path_buf(),
        claude_path: Some(claude_path),
        codex_path: Some(codex_path),
        agy_path: Some(agy_path),
        node_binary: node_bin,
        castor_bridge: Some(bridge),
        fiber_castor_config: Some(castor_cfg),
        extra_env,
        ..Default::default()
    };
    let runner = LiveRunner::new(config).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("mission-at-most-one").unwrap();

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E At Most One Guide",
        "mode": "mission",
        "objective": "Implement sum with multiple repair attempts but only one Castor guide.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should succeed: {:?}", run_res.err());
    let evidence = run_res.unwrap();
    assert_eq!(evidence.status, "VERIFIED");

    // Castor should be consulted at most once across the entire mission!
    let castor_events: Vec<_> = evidence
        .events
        .iter()
        .filter(|e| e.kind == "castor_consulted")
        .collect();
    assert_eq!(
        castor_events.len(),
        1,
        "Castor must be consulted at most once per mission even with multiple repair cycles"
    );
}

#[test]
fn test_e2e_mission_with_context_files_and_repo_file_listing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let mut project = projects.create("mission-context-e2e").unwrap();

    // Add a read-only template file to the repository and commit it to base commit
    let template_dir = project.repo_path.join("plantilla");
    fs::create_dir_all(&template_dir).unwrap();
    let template_content = "<!DOCTYPE html><html><head><title>Plantilla</title></head><body><h1>Plantilla HTML</h1></body></html>";
    let template_path = template_dir.join("index.html");
    fs::write(&template_path, template_content).unwrap();
    let expected_sha256 = sha256_hex(template_content.as_bytes());

    let repo_id = repository_identity(&project.repo_path).unwrap();
    let git = create_safe_git(repo_id).unwrap();
    git.run(&["add", "--", "."]).unwrap();
    let mut git_cfg = BTreeMap::new();
    git_cfg.insert("user.name".to_string(), "ORCHESTOR Tester".to_string());
    git_cfg.insert("user.email".to_string(), "tester@localhost".to_string());
    git.run_with_options(
        &["commit", "-m", "add plantilla/index.html"],
        &GitRunOptions {
            config: git_cfg,
            ..Default::default()
        },
    )
    .unwrap();

    let new_head = git.run(&["rev-parse", "HEAD"]).unwrap().trim().to_string();
    project.head = new_head.clone();

    let claude_log = root.join("claude_prompt.log");
    let codex_log = root.join("codex_prompt.log");
    let mut extra_env = BTreeMap::new();
    extra_env.insert(
        "FAKE_RECORD_CLAUDE_PROMPT".to_string(),
        claude_log.to_string_lossy().to_string(),
    );
    extra_env.insert(
        "FAKE_RECORD_PROMPT".to_string(),
        codex_log.to_string_lossy().to_string(),
    );

    let runner = build_runner(&scripts_dir, &evidence_dir, None, extra_env);

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Context Files Test",
        "mode": "mission",
        "objective": "Copy plantilla/index.html to src/index.html and implement sum in src/sum.js with verification.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "context_files": ["plantilla/index.html"],
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(run_res.is_ok(), "Run should start: {:?}", run_res.err());
    let evidence = run_res.unwrap();
    assert_eq!(evidence.status, "VERIFIED");

    // Check evidence.context_files
    let ctx_map = evidence
        .context_files
        .expect("evidence.context_files must be present");
    assert_eq!(
        ctx_map.get("plantilla/index.html"),
        Some(&expected_sha256),
        "SHA256 in evidence must match template content"
    );

    // Check receipts context_files
    assert!(!evidence.receipts.is_empty());
    for receipt in &evidence.receipts {
        let r_ctx = receipt
            .context_files
            .as_ref()
            .expect("every invocation receipt must include context_files");
        assert_eq!(r_ctx.get("plantilla/index.html"), Some(&expected_sha256));
    }

    // Verify Claude (supervisor) prompt contained the real repository files list and context block
    let claude_prompt_text = fs::read_to_string(&claude_log).expect("read claude prompt log");
    assert!(
        !claude_prompt_text.contains("Existing repository files: []."),
        "Supervisor prompt must not list empty repository files"
    );
    assert!(
        claude_prompt_text.contains("plantilla/index.html"),
        "Supervisor prompt must list plantilla/index.html in repo files"
    );
    assert!(
        claude_prompt_text.contains("package.json"),
        "Supervisor prompt must list package.json in repo files"
    );
    assert!(
        claude_prompt_text.contains(&format!(
            "--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: {expected_sha256}) ---"
        )),
        "Supervisor prompt must include delimited context file block"
    );
    assert!(
        claude_prompt_text.contains(template_content),
        "Supervisor prompt must contain template content"
    );
    assert!(
        claude_prompt_text.contains("--- END READ-ONLY FILE: plantilla/index.html ---"),
        "Supervisor prompt must include end delimiter"
    );

    // Verify Codex (implementer) prompt contained the context block
    let codex_prompt_text = fs::read_to_string(&codex_log).expect("read codex prompt log");
    assert!(
        codex_prompt_text.contains(&format!(
            "--- BEGIN READ-ONLY FILE: plantilla/index.html (sha256: {expected_sha256}) ---"
        )),
        "Codex implementer prompt must include delimited context file block"
    );
    assert!(
        codex_prompt_text.contains(template_content),
        "Codex implementer prompt must contain template content"
    );
    assert!(
        codex_prompt_text.contains("--- END READ-ONLY FILE: plantilla/index.html ---"),
        "Codex implementer prompt must include end delimiter"
    );
}

#[test]
fn test_e2e_mission_rejects_missing_context_file() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let project = projects.create("missing-context-proj").unwrap();

    let runner = build_runner(&scripts_dir, &evidence_dir, None, BTreeMap::new());

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Missing Context File",
        "mode": "mission",
        "objective": "Attempt to use a context file that does not exist in base commit.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "context_files": ["plantilla/nonexistent.html"],
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(
        run_res.is_err(),
        "Run must be refused for missing context file"
    );
    let refusal = run_res.unwrap_err();
    assert_eq!(refusal.code, "MISSION_CONTEXT_FILES_INVALID");
}

#[test]
fn test_e2e_mission_rejects_symlink_context_file() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let mut project = projects.create("symlink-context-proj").unwrap();

    // Create a symlink in the repository
    let target = project.repo_path.join("package.json");
    let link = project.repo_path.join("docs");
    fs::create_dir_all(&link).unwrap();
    let link_path = link.join("package.json");
    std::os::unix::fs::symlink(&target, &link_path).unwrap();

    let repo_id = repository_identity(&project.repo_path).unwrap();
    let git = create_safe_git(repo_id).unwrap();
    git.run(&["add", "--", "."]).unwrap();
    let mut git_cfg = BTreeMap::new();
    git_cfg.insert("user.name".to_string(), "Tester".to_string());
    git_cfg.insert("user.email".to_string(), "tester@localhost".to_string());
    git.run_with_options(
        &["commit", "-m", "add symlink"],
        &GitRunOptions {
            config: git_cfg,
            ..Default::default()
        },
    )
    .unwrap();

    project.head = git.run(&["rev-parse", "HEAD"]).unwrap().trim().to_string();

    let runner = build_runner(&scripts_dir, &evidence_dir, None, BTreeMap::new());

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Symlink Context File",
        "mode": "mission",
        "objective": "Attempt to use a symlink in context_files.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "context_files": ["docs/package.json"],
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(
        run_res.is_err(),
        "Run must be refused for symlink context file"
    );
    let refusal = run_res.unwrap_err();
    assert_eq!(refusal.code, "MISSION_CONTEXT_FILES_INVALID");
}

#[test]
fn test_e2e_mission_rejects_context_files_over_size_limit() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    fs::create_dir_all(&scripts_dir).unwrap();

    let projects = LiveProjects::new(&data_dir).unwrap();
    let mut project = projects.create("huge-context-proj").unwrap();

    // Create a 25 KB file (> 24 KB = 24,576 bytes)
    let template_dir = project.repo_path.join("plantilla");
    fs::create_dir_all(&template_dir).unwrap();
    let big_content = "A".repeat(25_000);
    fs::write(template_dir.join("big.html"), big_content).unwrap();

    let repo_id = repository_identity(&project.repo_path).unwrap();
    let git = create_safe_git(repo_id).unwrap();
    git.run(&["add", "--", "."]).unwrap();
    let mut git_cfg = BTreeMap::new();
    git_cfg.insert("user.name".to_string(), "Tester".to_string());
    git_cfg.insert("user.email".to_string(), "tester@localhost".to_string());
    git.run_with_options(
        &["commit", "-m", "add huge file"],
        &GitRunOptions {
            config: git_cfg,
            ..Default::default()
        },
    )
    .unwrap();

    project.head = git.run(&["rev-parse", "HEAD"]).unwrap().trim().to_string();

    let runner = build_runner(&scripts_dir, &evidence_dir, None, BTreeMap::new());

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Huge Context File",
        "mode": "mission",
        "objective": "Attempt to use context files exceeding 24 KB limit.",
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "context_files": ["plantilla/big.html"],
        "implementers": ["codex"],
        "assignments": [
            {
                "id": "task-sum",
                "agent": "codex",
                "write_scope": ["src/sum.js", "tests/sum.test.js"]
            }
        ],
        "authorized_files": ["src/sum.js", "tests/sum.test.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let run_res = runner.start(
        &projects,
        StartRunInput {
            mode: Some("mission".to_string()),
            project_id: Some(project.id.clone()),
            manifest: Some(manifest),
            ..Default::default()
        },
    );

    assert!(
        run_res.is_err(),
        "Run must be refused for > 24 KB context files"
    );
    let refusal = run_res.unwrap_err();
    assert_eq!(refusal.code, "MISSION_CONTEXT_FILES_INVALID");
}
