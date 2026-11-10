use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fiber::{
    resolve_executable, CastorBridge, CastorConsultation, LiveProjects, LiveRunner,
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
    fn consult(&self, cycle: usize, test_output: &str) -> Option<CastorConsultation> {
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
    extra_env.insert("FAKE_CODEX_SCENARIO".to_string(), "repair".to_string());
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
