use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::platform::set_private_permissions;

use crate::contracts::{canonical_json, plan_hash, sha256_hex, validate_plan, Plan, PlanTask};
use crate::processes::{run_command, BrokerOptions};
use crate::safe_git::create_safe_git;
use crate::scope_audit::{audit_worktree_scope, ScopeAuditOptions};
use crate::worktrees::{
    head_sha, provision_worktree, restore_pinned_worktree, ProvisionWorktreeOptions,
    ProvisionedWorktree,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IsolationStatus {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<String>,
}

/// Default fail-closed isolation verifier matching `src/isolation.mjs`.
pub fn verify_runtime_isolation() -> IsolationStatus {
    if !cfg!(target_os = "macos") {
        return IsolationStatus {
            status: "UNAVAILABLE".to_string(),
            code: Some("ISOLATION_UNAVAILABLE".to_string()),
            evidence: Some("macOS isolation is required".to_string()),
        };
    }
    let has_sb = Path::new("/usr/bin/sandbox-exec").exists();
    IsolationStatus {
        status: "UNAVAILABLE".to_string(),
        code: Some("ISOLATION_UNAVAILABLE".to_string()),
        evidence: Some(
            if has_sb {
                "sandbox-exec present but no host-enforced policy proof"
            } else {
                "sandbox-exec unavailable"
            }
            .to_string(),
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionAuthorization {
    pub token: String,
    pub plan_sha: String,
    pub base_sha: String,
    pub task_id: String,
    pub provider: String,
    pub model: String,
    pub budget: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoordinatorEvent {
    pub seq: usize,
    pub at: String,
    pub kind: String,
    pub status: String,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoordinatorState {
    pub schema: String,
    pub mode: String,
    pub status: String,
    pub plan: Plan,
    pub plan_sha: String,
    pub base_sha: String,
    pub task_id: String,
    pub authorization: Option<ExecutionAuthorization>,
    pub worktree: Option<ProvisionedWorktree>,
    pub events: Vec<CoordinatorEvent>,
}

#[derive(Debug, Clone)]
pub struct RunnerDispatchInput {
    pub task: PlanTask,
    pub worktree: PathBuf,
    pub cancel_flag: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunnerDispatchOutput {
    pub ok: bool,
    pub outcome: Option<String>,
    pub declared: Option<Value>,
}

pub type RunnerFn =
    Arc<dyn Fn(RunnerDispatchInput) -> Result<RunnerDispatchOutput, String> + Send + Sync>;
pub type IsolationFn = Arc<dyn Fn() -> IsolationStatus + Send + Sync>;

pub struct ExecutionCoordinatorOptions {
    pub file: PathBuf,
    pub repo: PathBuf,
    pub disposable_root: PathBuf,
    pub worktree_root: PathBuf,
    pub isolation: Option<IsolationFn>,
    pub runner: Option<RunnerFn>,
    pub simulated: bool,
}

pub struct ExecutionCoordinator {
    pub file: PathBuf,
    pub repo: PathBuf,
    pub root: PathBuf,
    pub worktrees: PathBuf,
    pub isolation: IsolationFn,
    pub runner: Option<RunnerFn>,
    pub simulated: bool,
    pub state: Option<CoordinatorState>,
    pub cancel_flag: Arc<AtomicBool>,
}

fn fail<T>(code: &str) -> Result<T, String> {
    Err(format!("ORCH_M0_{code}"))
}

fn digest_auth(auth: &ExecutionAuthorization) -> String {
    let raw = json!({
        "token": auth.token,
        "plan_sha": auth.plan_sha,
        "base_sha": auth.base_sha,
        "task_id": auth.task_id,
        "provider": auth.provider,
        "model": auth.model,
        "budget": auth.budget,
    });
    sha256_hex(canonical_json(&raw))
}

impl ExecutionCoordinator {
    pub fn new(opts: ExecutionCoordinatorOptions) -> Result<Self, String> {
        let isolation = opts
            .isolation
            .unwrap_or_else(|| Arc::new(verify_runtime_isolation));
        let mut coord = Self {
            file: opts.file,
            repo: opts.repo,
            root: opts.disposable_root,
            worktrees: opts.worktree_root,
            isolation,
            runner: opts.runner,
            simulated: opts.simulated,
            state: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
        };
        if coord.file.exists() {
            let text = fs::read_to_string(&coord.file)
                .map_err(|e| format!("failed to read state: {e}"))?;
            let state: CoordinatorState =
                serde_json::from_str(&text).map_err(|e| format!("invalid state JSON: {e}"))?;
            let needs_recovery = state.status == "RUNNING" || state.status == "AUDITING";
            coord.state = Some(state);
            if needs_recovery {
                coord.record_event(
                    "RECOVERY_REQUIRED",
                    json!({ "reason": "ambiguous_restart" }),
                    "BLOCKED_RECOVERY",
                )?;
            }
        }
        Ok(coord)
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(state) = &self.state else {
            return Ok(());
        };
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
            let _ = set_private_permissions(parent, true);
        }
        let next = self.file.with_extension("json.next");
        let bytes = serde_json::to_vec(state).map_err(|e| format!("serialize failed: {e}"))?;
        let mut f = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&next)
            .map_err(|e| format!("open failed: {e}"))?;
        let _ = set_private_permissions(&next, false);
        f.write_all(&bytes)
            .map_err(|e| format!("write failed: {e}"))?;
        f.sync_all().map_err(|e| format!("sync failed: {e}"))?;
        fs::rename(&next, &self.file).map_err(|e| format!("rename failed: {e}"))?;
        Ok(())
    }

    pub fn record_event(
        &mut self,
        kind: &str,
        mut payload: Value,
        status: &str,
    ) -> Result<CoordinatorState, String> {
        let Some(state) = &mut self.state else {
            return fail("NOT_READY");
        };
        state.status = status.to_string();
        let seq = state.events.last().map(|e| e.seq).unwrap_or(0) + 1;
        if self.simulated {
            if let Some(obj) = payload.as_object_mut() {
                obj.insert(
                    "simulation".to_string(),
                    Value::String("SIMULATED".to_string()),
                );
            }
        }
        state.events.push(CoordinatorEvent {
            seq,
            at: Utc::now().to_rfc3339(),
            kind: kind.to_string(),
            status: status.to_string(),
            payload,
        });
        if state.events.len() > 128 {
            let drain = state.events.len() - 128;
            state.events.drain(0..drain);
        }
        let cloned = state.clone();
        self.save()?;
        Ok(cloned)
    }

    pub fn prepare(
        &mut self,
        plan_input: &Value,
        task_id: &str,
    ) -> Result<CoordinatorState, String> {
        if self.file.exists() {
            return fail("ALREADY_PREPARED");
        }
        let valid = validate_plan(plan_input).map_err(|e| e.code)?;
        let Some(_task) = valid.tasks.iter().find(|t| t.id == task_id) else {
            return fail("TASK_UNKNOWN");
        };
        let base_sha = head_sha(&self.repo).map_err(|e| e.to_string())?;
        let plan_sha = plan_hash(&valid);
        self.state = Some(CoordinatorState {
            schema: "orchestor.execution/v1".to_string(),
            mode: if self.simulated {
                "SIMULATED".to_string()
            } else {
                "LIVE".to_string()
            },
            status: "PLAN_VALID".to_string(),
            plan: valid,
            plan_sha: plan_sha.clone(),
            base_sha: base_sha.clone(),
            task_id: task_id.to_string(),
            authorization: None,
            worktree: None,
            events: Vec::new(),
        });
        self.record_event(
            "PLAN_VALID",
            json!({
                "plan_sha": plan_sha,
                "base_sha": base_sha,
                "task_id": task_id,
            }),
            "AWAITING_APPROVAL",
        )
    }

    pub fn approve(
        &mut self,
        authorization: ExecutionAuthorization,
    ) -> Result<CoordinatorState, String> {
        let Some(s) = &self.state else {
            return fail("AUTHORIZATION_REQUIRED");
        };
        let Some(task) = s.plan.tasks.iter().find(|t| t.id == s.task_id) else {
            return fail("AUTHORIZATION_REQUIRED");
        };
        let current_head = head_sha(&self.repo).map_err(|e| e.to_string())?;
        let task_budget_val = serde_json::to_value(&task.provider.budget).unwrap_or(Value::Null);
        if s.status != "AWAITING_APPROVAL"
            || current_head != s.base_sha
            || authorization.token != "I_AUTHORIZE_ORCHESTOR_EXECUTION"
            || authorization.plan_sha != s.plan_sha
            || authorization.base_sha != s.base_sha
            || authorization.task_id != task.id
            || authorization.provider != task.provider.name
            || authorization.model != task.provider.model
            || canonical_json(&authorization.budget) != canonical_json(&task_budget_val)
        {
            return fail("AUTHORIZATION_REQUIRED");
        }
        let hash = digest_auth(&authorization);
        let mut auth = authorization;
        auth.used_at = None;
        auth.hash = Some(hash.clone());
        if let Some(st) = &mut self.state {
            st.authorization = Some(auth);
        }
        self.record_event(
            "APPROVED",
            json!({ "authorization_hash": hash }),
            "APPROVED",
        )
    }

    pub fn start(&mut self) -> Result<CoordinatorState, String> {
        let Some(s) = self.state.clone() else {
            return fail("NOT_READY");
        };
        let Some(task) = s.plan.tasks.iter().find(|t| t.id == s.task_id).cloned() else {
            return fail("NOT_READY");
        };
        if s.status != "APPROVED"
            || s.authorization
                .as_ref()
                .and_then(|a| a.used_at.as_ref())
                .is_some()
        {
            return fail("NOT_READY");
        }
        let current_head = head_sha(&self.repo).map_err(|e| e.to_string())?;
        if current_head != s.base_sha {
            return fail("NOT_READY");
        }
        let iso = (self.isolation)();
        if iso.status != "VERIFIED" {
            return fail("ISOLATION_UNAVAILABLE");
        }
        let worktree = provision_worktree(ProvisionWorktreeOptions {
            repo: &self.repo,
            disposable_root: &self.root,
            worktree_root: &self.worktrees,
            task_id: &task.id,
            base_sha: &s.base_sha,
            pinned: None,
        })
        .map_err(|e| e.to_string())?;

        if let Some(st) = &mut self.state {
            st.worktree = Some(worktree.clone());
        }
        self.record_event(
            "WORKTREE_READY",
            json!({ "worktree": worktree.path }),
            "WORKTREE_READY",
        )?;

        if let Some(st) = &mut self.state {
            if let Some(auth) = &mut st.authorization {
                auth.used_at = Some(Utc::now().to_rfc3339());
            }
        }
        self.record_event(
            "RUNNING",
            json!({
                "provider": task.provider.name,
                "model": task.provider.model,
            }),
            "RUNNING",
        )?;

        self.cancel_flag.store(false, Ordering::SeqCst);
        let dispatch_res = if let Some(runner) = &self.runner {
            runner(RunnerDispatchInput {
                task: task.clone(),
                worktree: worktree.path.clone(),
                cancel_flag: Arc::clone(&self.cancel_flag),
            })
        } else {
            Ok(RunnerDispatchOutput {
                ok: false,
                outcome: Some("FAILED".to_string()),
                declared: None,
            })
        };

        let result = match dispatch_res {
            Ok(r) => r,
            Err(code) => {
                let _ = self.record_event("EXECUTION_FAILED", json!({ "code": code }), "FAILED");
                return Err(code);
            }
        };

        let current_status = self
            .state
            .as_ref()
            .map(|st| st.status.clone())
            .unwrap_or_default();
        if current_status == "CANCELLED" || self.cancel_flag.load(Ordering::SeqCst) || !result.ok {
            if current_status != "CANCELLED" {
                let outcome = result
                    .outcome
                    .clone()
                    .unwrap_or_else(|| "FAILED".to_string());
                let next_status =
                    if outcome == "CANCELLED" || self.cancel_flag.load(Ordering::SeqCst) {
                        "CANCELLED"
                    } else {
                        "FAILED"
                    };
                if next_status == "CANCELLED" {
                    return self.record_event("CANCELLED", json!({}), "CANCELLED");
                }
                return self.record_event(
                    "EXECUTION_FAILED",
                    json!({ "outcome": outcome }),
                    next_status,
                );
            }
            return Ok(self.state.clone().unwrap());
        }

        self.record_event("AUDITING", json!({}), "AUDITING")?;
        let wt_id =
            restore_pinned_worktree(&worktree.git_identity, &self.repo, &worktree.path, &task.id)
                .map_err(|e| e.to_string())?;
        let git = create_safe_git(wt_id).map_err(|e| e.to_string())?;
        let scope =
            audit_worktree_scope(ScopeAuditOptions::new(&git, &s.base_sha, &task.write_scope))
                .map_err(|e| e.to_string())?;
        let files: Vec<String> = scope.changes.iter().map(|c| c.path.clone()).collect();
        let mut checks = Vec::new();
        if scope.ok {
            for argv in &task.verification_commands {
                if self.simulated {
                    checks.push(json!({
                        "argv": argv,
                        "outcome": "SIMULATED_NOT_RUN",
                        "exit_code": Value::Null,
                    }));
                } else if !argv.is_empty() {
                    let check = run_command(
                        &argv[0],
                        &argv[1..],
                        &BrokerOptions {
                            cwd: worktree.path.clone(),
                            allowed_root: worktree.path.clone(),
                            env: std::collections::BTreeMap::new(),
                            timeout_ms: task.provider.budget.timeout_ms,
                            max_output_bytes: task.provider.budget.output_bytes as usize,
                            stdin: None,
                        },
                    )
                    .map_err(|e| e.to_string())?;
                    checks.push(json!({
                        "argv": argv,
                        "outcome": if check.exit_code == 0 { "COMPLETED" } else { "FAILED" },
                        "exit_code": check.exit_code,
                    }));
                }
            }
        }
        let all_completed = checks
            .iter()
            .all(|c| c.get("outcome").and_then(Value::as_str) == Some("COMPLETED"));
        let verified = scope.ok && (self.simulated || all_completed);
        let audit_payload = json!({
            "files": files,
            "checks": checks,
            "declared": result.declared,
            "scope": scope,
            "verified": verified,
        });
        let final_status = if verified {
            "AWAITING_INTEGRATION_APPROVAL"
        } else {
            "FAILED"
        };
        self.record_event("AUDIT_COMPLETED", audit_payload, final_status)
    }

    pub fn cancel(&mut self) -> Result<CoordinatorState, String> {
        let Some(s) = &self.state else {
            return fail("NOT_RUNNING");
        };
        if s.status != "RUNNING" && s.status != "AUDITING" {
            return fail("NOT_RUNNING");
        }
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.record_event("CANCELLED", json!({}), "CANCELLED")
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::live_projects::LiveProjects;
    use std::os::unix::fs::symlink;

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
                        "budget": { "timeout_ms": 5000, "context_bytes": 4096, "output_bytes": 16384 }
                    },
                    "verification_commands": [["node", "--version"]]
                }
            ]
        })
    }

    fn auth_for(state: &CoordinatorState, task: &PlanTask) -> ExecutionAuthorization {
        ExecutionAuthorization {
            token: "I_AUTHORIZE_ORCHESTOR_EXECUTION".to_string(),
            plan_sha: state.plan_sha.clone(),
            base_sha: state.base_sha.clone(),
            task_id: task.id.clone(),
            provider: task.provider.name.clone(),
            model: task.provider.model.clone(),
            budget: serde_json::to_value(&task.provider.budget).unwrap(),
            used_at: None,
            hash: None,
        }
    }

    fn verified_isolation() -> IsolationFn {
        Arc::new(|| IsolationStatus {
            status: "VERIFIED".to_string(),
            code: None,
            evidence: None,
        })
    }

    #[test]
    fn m0_fake_execution_is_sha_bound_single_use_audited_and_awaits_integration_approval() {
        let tmp = tempfile::tempdir().unwrap();
        let lp = LiveProjects::new(tmp.path()).unwrap();
        let proj = lp.create("m0-test").unwrap();
        let file = proj.root.join("state").join("m0.json");
        let plan = sample_plan();

        let runner: RunnerFn = Arc::new(|input| {
            let dir = input.worktree.join("src/first");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("result.txt"), "fake provider\n").unwrap();
            Ok(RunnerDispatchOutput {
                ok: true,
                outcome: Some("COMPLETED".to_string()),
                declared: Some(json!({ "provider": "fake-codex" })),
            })
        });

        let mut c = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file,
            repo: proj.repo_path.clone(),
            disposable_root: proj.root.clone(),
            worktree_root: proj.worktree_root.clone(),
            isolation: Some(verified_isolation()),
            runner: Some(runner),
            simulated: false,
        })
        .unwrap();

        let prepared = c.prepare(&plan, "first-task").unwrap();
        assert_eq!(prepared.status, "AWAITING_APPROVAL");

        let mut bad_auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        bad_auth.token = "WRONG".to_string();
        assert!(c
            .approve(bad_auth)
            .unwrap_err()
            .contains("AUTHORIZATION_REQUIRED"));

        let good_auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        c.approve(good_auth).unwrap();

        let done = c.start().unwrap();
        assert_eq!(done.status, "AWAITING_INTEGRATION_APPROVAL");
        let statuses: Vec<&str> = done.events.iter().map(|e| e.status.as_str()).collect();
        assert_eq!(
            statuses,
            vec![
                "AWAITING_APPROVAL",
                "APPROVED",
                "WORKTREE_READY",
                "RUNNING",
                "AUDITING",
                "AWAITING_INTEGRATION_APPROVAL"
            ]
        );
        assert!(c.start().unwrap_err().contains("NOT_READY"));
    }

    #[test]
    fn m0_refuses_unavailable_isolation_and_marks_ambiguous_restart_for_recovery() {
        let tmp = tempfile::tempdir().unwrap();
        let lp = LiveProjects::new(tmp.path()).unwrap();
        let proj = lp.create("m0-iso").unwrap();
        let file = proj.root.join("state").join("m0.json");
        let plan = sample_plan();

        let mut c = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file: file.clone(),
            repo: proj.repo_path.clone(),
            disposable_root: proj.root.clone(),
            worktree_root: proj.worktree_root.clone(),
            isolation: None, // default is UNAVAILABLE
            runner: None,
            simulated: false,
        })
        .unwrap();

        let prepared = c.prepare(&plan, "first-task").unwrap();
        let auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        c.approve(auth).unwrap();
        assert!(c.start().unwrap_err().contains("ISOLATION_UNAVAILABLE"));

        c.state.as_mut().unwrap().status = "RUNNING".to_string();
        c.save().unwrap();

        let recovered = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file,
            repo: proj.repo_path,
            disposable_root: proj.root,
            worktree_root: proj.worktree_root,
            isolation: None,
            runner: None,
            simulated: false,
        })
        .unwrap();
        assert_eq!(recovered.state.unwrap().status, "BLOCKED_RECOVERY");
    }

    #[test]
    fn m0_cancellation_is_persisted_and_labelled_simulated() {
        let tmp = tempfile::tempdir().unwrap();
        let lp = LiveProjects::new(tmp.path()).unwrap();
        let proj = lp.create("m0-cancel").unwrap();
        let file = proj.root.join("state").join("m0.json");
        let plan = sample_plan();

        let runner: RunnerFn = Arc::new(|input| {
            input.cancel_flag.store(true, Ordering::SeqCst);
            Ok(RunnerDispatchOutput {
                ok: false,
                outcome: Some("CANCELLED".to_string()),
                declared: None,
            })
        });

        let mut c = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file,
            repo: proj.repo_path,
            disposable_root: proj.root,
            worktree_root: proj.worktree_root,
            isolation: Some(verified_isolation()),
            runner: Some(runner),
            simulated: true,
        })
        .unwrap();

        let prepared = c.prepare(&plan, "first-task").unwrap();
        let auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        c.approve(auth).unwrap();
        let done = c.start().unwrap();
        assert_eq!(done.status, "CANCELLED");
        assert!(done
            .events
            .iter()
            .all(|e| e.payload.get("simulation").and_then(Value::as_str) == Some("SIMULATED")));
    }

    #[test]
    fn m0_rejects_invalid_repo_and_unsafe_git_metadata_before_dispatch() {
        let tmp = tempfile::tempdir().unwrap();
        let lp = LiveProjects::new(tmp.path()).unwrap();
        let proj = lp.create("m0-unsafe").unwrap();
        let plan = sample_plan();

        let mut c_missing = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file: proj.root.join("state").join("m0-missing.json"),
            repo: proj.root.join("missing-repo"),
            disposable_root: proj.root.clone(),
            worktree_root: proj.worktree_root.clone(),
            isolation: Some(verified_isolation()),
            runner: None,
            simulated: false,
        })
        .unwrap();
        assert!(c_missing
            .prepare(&plan, "first-task")
            .unwrap_err()
            .contains("DISPOSABLE_BOUNDARY"));

        let mut c = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file: proj.root.join("state").join("m0.json"),
            repo: proj.repo_path.clone(),
            disposable_root: proj.root.clone(),
            worktree_root: proj.worktree_root.clone(),
            isolation: Some(verified_isolation()),
            runner: None,
            simulated: false,
        })
        .unwrap();
        let prepared = c.prepare(&plan, "first-task").unwrap();
        let auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        c.approve(auth).unwrap();
        fs::remove_file(proj.repo_path.join(".git/config")).unwrap();
        symlink("/etc/hosts", proj.repo_path.join(".git/config")).unwrap();
        assert!(c.start().unwrap_err().contains("DISPOSABLE_BOUNDARY"));
    }

    #[test]
    fn m0_audits_ignored_and_out_of_scope_files_before_running_verification() {
        let tmp = tempfile::tempdir().unwrap();
        let lp = LiveProjects::new(tmp.path()).unwrap();
        let proj = lp.create("m0-scope").unwrap();
        let file = proj.root.join("state").join("m0.json");
        let plan = sample_plan();

        let runner: RunnerFn = Arc::new(|input| {
            let first = input.worktree.join("src/first");
            let planted = input.worktree.join("node_modules/.bin");
            fs::create_dir_all(&first).unwrap();
            fs::create_dir_all(&planted).unwrap();
            fs::write(first.join("result.txt"), "ok\n").unwrap();
            fs::write(planted.join("planted"), "no\n").unwrap();
            Ok(RunnerDispatchOutput {
                ok: true,
                outcome: Some("COMPLETED".to_string()),
                declared: None,
            })
        });

        let mut c = ExecutionCoordinator::new(ExecutionCoordinatorOptions {
            file,
            repo: proj.repo_path,
            disposable_root: proj.root,
            worktree_root: proj.worktree_root,
            isolation: Some(verified_isolation()),
            runner: Some(runner),
            simulated: false,
        })
        .unwrap();

        let prepared = c.prepare(&plan, "first-task").unwrap();
        let auth = auth_for(&prepared, &prepared.plan.tasks[0]);
        c.approve(auth).unwrap();
        let done = c.start().unwrap();
        assert_eq!(done.status, "FAILED");
        let audit = &done.events.last().unwrap().payload;
        assert_eq!(audit["checks"], json!([]));
        let files: Vec<&str> = audit["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert!(files.contains(&"node_modules/.bin/planted"));
    }
}
