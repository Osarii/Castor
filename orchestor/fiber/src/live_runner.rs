use crate::contracts::{
    check_manifest_runtime_conflicts, default_test_contract, invocation_budget,
    isolated_test_contract, plan_hash, s0_from_manifest, sha256_hex, validate_context_file_paths,
    validate_plan, validate_s0_assignments, ContractError, Plan, S0Assignment, S0Contract,
    S0Limits, TemplateS0, TestContract, MAX_CONTEXT_TOTAL_BYTES, MAX_REPAIRS, MISSION_IMPLEMENTERS,
    PLAN_SCHEMA, TIMEOUT_MAX_MS, TIMEOUT_MIN_MS,
};
use crate::experiment::{apply_mutation, experiment_from_env};
use crate::live_projects::{LiveProjects, ProjectEntry};
use crate::mission::{
    audit_schema, auditor_prompt, format_context_files_block, implementer_prompt,
    isolatable_test_contract, mission_verdict, parse_audit_verdict, parse_supervisor_plan,
    repair_prompt, route_repairs, single_test_contract, supervisor_prompt, supervisor_schema,
    AuditFinding, AuditVerdict, ContextFileContent, MissionVerdictInput, TestReportSummary,
};
use crate::processes::{
    agy_child_env, base_env, now_epoch_ms, now_iso8601, spawn_group, test_sandbox_env,
    SpawnGroupOptions, SpawnGroupResult, KILL_GRACE_MS, OUTPUT_LIMIT, PIPE_DRAIN_TIMEOUT_MS,
    TERMINATION_CONFIRM_MS,
};
use crate::providers::{
    build_agy_argv, build_claude_implementer_argv, build_claude_read_only_argv,
    build_codex_implementer_argv, claude_final_text, diagnostic_text, file_sha256,
    is_executable_file, pin_agy_binary, provider_usage, resolve_executable, AgyArgsOptions,
    AgyStreamParser, AgyStreamSummary, ClaudeImplementerArgsOptions, ClaudeReadOnlyArgsOptions,
    CodexImplementerArgsOptions, InvocationReceipt, PinnedBinary, ResolvedBinary,
    AGY_DEFAULT_CLI_PATH,
};
use crate::safe_git::{
    create_safe_git, repository_identity, GitIdentity, GitRunOptions, SafeGit, SafeGitError,
};
use crate::sandbox::{
    build_agy_sandbox_profile, build_claude_read_only_profile, build_test_sandbox_profile,
    realpath_or_resolve, test_canary_expected, test_canary_script, user_cache_dir,
    AgySandboxOptions, ClaudeReadOnlySandboxOptions, TestSandboxOptions, SANDBOX_EXEC_BINARY,
};
use crate::scheduler::{
    DagScheduler, DispatchError, DispatchRequest, DispatchResult, JournalRecord, PlanApproval,
    SchedulerError, SchedulerOptions, SchedulerState, TaskApproval, TaskDispatcher,
    VerificationOutcome,
};
use crate::scope_audit::{
    audit_worktree_scope, ScopeAuditOptions, ScopeAuditReport, SCOPE_AUDIT_SCHEMA,
};
use crate::templates::{
    load_template_zip, render_template, rendered_template_files, template_prompt, Template,
};
use crate::worktrees::{
    assert_disposable_repository, cleanup_agent_worktree, cleanup_worktree,
    provision_agent_worktree, provision_worktree, restore_pinned_worktree, DisposableRepoOptions,
    ProvisionWorktreeOptions, ProvisionedWorktree,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use thiserror::Error;

use crate::platform::set_private_permissions;

pub const DEFAULT_TIMEOUT_MS: u64 = 180_000;
pub const MISSION_TIMEOUT_MS: u64 = 900_000;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{code}: {message}")]
pub struct RunnerRefusal {
    pub code: String,
    pub message: String,
    pub detail: Option<Value>,
}

impl RunnerRefusal {
    pub fn new(code: &str, detail: Option<Value>) -> Self {
        Self {
            code: code.to_string(),
            message: code.to_string(),
            detail,
        }
    }

    pub fn from_contract(err: ContractError) -> Self {
        Self {
            code: err.code.clone(),
            message: err.code,
            detail: err.detail,
        }
    }
}

// ============================================================================
// Castor Bridge Trait Hook (Stage 3 Integration)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CastorConsultation {
    pub cycle: usize,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub queries: Vec<String>,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub candidates_from_castor: usize,
    #[serde(default)]
    pub accepted_hits: Vec<Value>,
    #[serde(default)]
    pub discarded_hits: Vec<Value>,
    #[serde(default)]
    pub added_to_prompt: bool,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(skip_serializing)]
    pub guide: Option<String>,

    #[serde(default)]
    pub consulted: bool,
    #[serde(default)]
    pub signature: Option<crate::castor::CastorSignatureRecord>,
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub search_url: Option<String>,
    #[serde(default)]
    pub score_source: Option<String>,
    #[serde(default)]
    pub threshold: Option<f64>,
    #[serde(default)]
    pub margin: Option<f64>,
    #[serde(default)]
    pub max: Option<usize>,
    #[serde(default)]
    pub latency_ms: Option<crate::castor::CastorLatency>,
    #[serde(default)]
    pub results: Vec<crate::castor::CastorResult>,
    #[serde(default)]
    pub accepted: Vec<crate::castor::CastorResult>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub agents: Vec<String>,
}

impl CastorConsultation {
    pub fn from_record(record: crate::castor::CastorRecord, guide: String) -> Self {
        let added_to_prompt = !guide.is_empty();
        let accepted_hits: Vec<Value> = record
            .accepted
            .iter()
            .map(|a| serde_json::to_value(a).unwrap_or(Value::Null))
            .collect();
        let discarded_hits: Vec<Value> = record
            .results
            .iter()
            .filter(|r| !r.accepted)
            .map(|a| serde_json::to_value(a).unwrap_or(Value::Null))
            .collect();
        let duration_ms = record.latency_ms.total.unwrap_or(0);
        let queries = record.query.clone().into_iter().collect();
        let candidates_from_castor = record.results.len();
        let status = if record.consulted {
            "CONSULTED".to_string()
        } else {
            "SKIPPED".to_string()
        };

        Self {
            cycle: record.cycle.unwrap_or(0),
            status,
            queries,
            duration_ms,
            candidates_from_castor,
            accepted_hits,
            discarded_hits,
            added_to_prompt,
            reason: Some(record.reason.clone()),
            guide: if added_to_prompt { Some(guide) } else { None },

            consulted: record.consulted,
            signature: Some(record.signature),
            query: record.query,
            search_url: Some(record.search_url),
            score_source: record.score_source,
            threshold: Some(record.threshold),
            margin: Some(record.margin),
            max: Some(record.max),
            latency_ms: Some(record.latency_ms),
            results: record.results,
            accepted: record.accepted,
            error: record.error,
            agents: record.agents,
        }
    }

    pub fn to_event_value(&self) -> Value {
        let accepted_count = if !self.accepted.is_empty() {
            self.accepted.len()
        } else {
            self.accepted_hits.len()
        };
        json!({
            "cycle": self.cycle,
            "consulted": self.consulted,
            "reason": self.reason,
            "query": self.query,
            "signature": self.signature,
            "score_source": self.score_source,
            "results": self.results.iter().map(|r| json!({
                "fingerprint": r.fingerprint,
                "error_code": r.error_code,
                "score": r.score,
                "accepted": r.accepted,
                "rejection": r.rejection,
            })).collect::<Vec<_>>(),
            "accepted": accepted_count,
            "added_to_prompt": self.added_to_prompt,
            "latency_ms": self.latency_ms,
            "error": self.error,
        })
    }
}

/// Hook trait for Stage 3 (Castor Bridge).
pub trait CastorBridge: Send + Sync {
    fn consult(
        &self,
        mission_id: &str,
        cycle: usize,
        test_output: &str,
    ) -> Option<CastorConsultation>;
}

#[derive(Debug, Default, Clone)]
pub struct NoopCastorBridge;

impl CastorBridge for NoopCastorBridge {
    fn consult(
        &self,
        _mission_id: &str,
        _cycle: usize,
        _test_output: &str,
    ) -> Option<CastorConsultation> {
        None
    }
}

// ============================================================================
// LiveRunner Configuration & State Types
// ============================================================================

#[derive(Debug, Clone, Default)]
pub struct ProviderTimeoutConfig {
    pub supervisor_ms: Option<u64>,
    pub implementer_ms: Option<u64>,
    pub auditor_ms: Option<u64>,
    pub test_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ProviderModelConfig {
    pub claude_supervisor: String,
    pub claude_auditor: String,
    pub claude_implementer: String,
    pub codex_implementer: String,
    pub agy_implementer: String,
    pub claude_supervisor_effort: String,
    pub claude_auditor_effort: String,
    pub claude_implementer_effort: String,
    pub codex_reasoning_effort: String,
    pub claude_max_budget_usd: Option<String>,
}

impl Default for ProviderModelConfig {
    fn default() -> Self {
        Self {
            claude_supervisor: std::env::var("ORCHESTOR_CLAUDE_SUPERVISOR_MODEL")
                .unwrap_or_else(|_| "claude-sonnet-4-6".to_string()),
            claude_auditor: std::env::var("ORCHESTOR_CLAUDE_AUDITOR_MODEL")
                .unwrap_or_else(|_| "claude-sonnet-4-6".to_string()),
            claude_implementer: std::env::var("ORCHESTOR_CLAUDE_IMPLEMENTER_MODEL")
                .unwrap_or_else(|_| "claude-sonnet-4-6".to_string()),
            codex_implementer: std::env::var("ORCHESTOR_CODEX_MODEL")
                .unwrap_or_else(|_| "gpt-5.4".to_string()),
            agy_implementer: std::env::var("ORCHESTOR_AGY_MODEL")
                .unwrap_or_else(|_| "gemini-2.5-pro".to_string()),
            claude_supervisor_effort: std::env::var("ORCHESTOR_CLAUDE_SUPERVISOR_EFFORT")
                .unwrap_or_else(|_| "low".to_string()),
            claude_auditor_effort: std::env::var("ORCHESTOR_CLAUDE_AUDITOR_EFFORT")
                .unwrap_or_else(|_| "low".to_string()),
            claude_implementer_effort: std::env::var("ORCHESTOR_CLAUDE_IMPLEMENTER_EFFORT")
                .unwrap_or_else(|_| "medium".to_string()),
            codex_reasoning_effort: std::env::var("ORCHESTOR_CODEX_EFFORT")
                .unwrap_or_else(|_| "medium".to_string()),
            claude_max_budget_usd: std::env::var("ORCHESTOR_CLAUDE_MAX_BUDGET_USD").ok(),
        }
    }
}

#[derive(Clone)]
pub struct LiveRunnerConfig {
    pub evidence_dir: PathBuf,
    pub claude_path: Option<PathBuf>,
    pub codex_path: Option<PathBuf>,
    pub agy_path: Option<PathBuf>,
    pub sandbox_exec_path: PathBuf,
    pub node_binary: PathBuf,
    pub timeout_ms: u64,
    pub kill_grace_ms: u64,
    pub termination_confirm_ms: u64,
    pub pipe_drain_timeout_ms: u64,
    pub provider_timeouts: ProviderTimeoutConfig,
    pub models: ProviderModelConfig,
    pub extra_env: BTreeMap<String, String>,
    pub castor_bridge: Option<Arc<dyn CastorBridge>>,
    pub fiber_castor_config: Option<crate::castor::CastorConfig>,
}

impl Default for LiveRunnerConfig {
    fn default() -> Self {
        let node_bin = resolve_executable("node", None, &[])
            .path
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/opt/local/bin/node"));
        Self {
            evidence_dir: std::env::temp_dir().join("orchestor-evidence"),
            claude_path: std::env::var("ORCHESTOR_CLAUDE_BIN")
                .ok()
                .map(PathBuf::from),
            codex_path: std::env::var("ORCHESTOR_CODEX_BIN").ok().map(PathBuf::from),
            agy_path: std::env::var("ORCHESTOR_AGY_PATH")
                .ok()
                .map(PathBuf::from)
                .or_else(|| {
                    let p = PathBuf::from(AGY_DEFAULT_CLI_PATH);
                    if p.exists() {
                        Some(p)
                    } else {
                        None
                    }
                }),
            sandbox_exec_path: PathBuf::from(SANDBOX_EXEC_BINARY),
            node_binary: node_bin,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            kill_grace_ms: KILL_GRACE_MS,
            termination_confirm_ms: TERMINATION_CONFIRM_MS,
            pipe_drain_timeout_ms: PIPE_DRAIN_TIMEOUT_MS,
            provider_timeouts: ProviderTimeoutConfig::default(),
            models: ProviderModelConfig::default(),
            extra_env: BTreeMap::new(),
            castor_bridge: None,
            fiber_castor_config: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunEvent {
    pub seq: u64,
    pub at: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(flatten)]
    pub data: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidateFingerprint {
    pub head_sha: Option<String>,
    pub status_lines: Vec<String>,
    pub status_sha256: String,
    pub worktree_clean: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidateReport {
    pub cycle: usize,
    pub base_sha: String,
    pub commit_sha: Option<String>,
    pub manifest_sha256: Option<String>,
    pub diff_sha256: Option<String>,
    pub files: Vec<String>,
    pub scope_ok: bool,
    pub violations: Vec<Value>,
    pub diff: String,
    pub worktree_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestRunReceipt {
    pub cycle: usize,
    pub command: String,
    pub ok: bool,
    pub exit_code: Option<i32>,
    pub signal: Option<String>,
    pub timed_out: bool,
    pub cancelled: bool,
    pub termination: String,
    pub duration_ms: u64,
    pub output: String,
    pub isolated: bool,
    pub sandbox_profile_sha256: Option<String>,
    pub canary: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditReceipt {
    pub cycle: usize,
    pub verdict: String,
    pub raw_verdict: Option<String>,
    pub engine_override: Option<String>,
    pub summary: String,
    pub findings: Vec<AuditFinding>,
    pub unroutable: Vec<AuditFinding>,
    pub candidate_immutable: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepairReceipt {
    pub cycle: usize,
    pub agent: String,
    pub task_id: String,
    pub findings: Vec<AuditFinding>,
    pub receipt_id: String,
    pub ok: bool,
    pub scope: Option<ScopeAuditReport>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunEvidence {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traspaso: Option<crate::objetivos::Traspaso>,
    pub id: String,
    pub mode: String,
    pub supervisor_backend: String,
    pub implementers: Vec<String>,
    pub project_id: String,
    pub project_name: String,
    pub repo_path: String,
    pub base_sha: String,
    pub manifest: Option<Value>,
    pub manifest_sha256: Option<String>,
    pub s0: Option<Vec<S0Assignment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<TemplateS0>,
    pub max_repairs: usize,
    pub max_invocations: usize,
    pub invocation_timeout_ms: u64,
    pub test_contract: TestContract,
    pub provider: Option<String>,
    pub objective: String,
    pub status: String,
    pub created_at: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub plan: Option<Plan>,
    pub plan_sha: Option<String>,
    pub runtime: Value,
    pub summary: Value,
    pub receipts: Vec<InvocationReceipt>,
    pub scope_reports: Vec<Value>,
    pub candidates: Vec<CandidateReport>,
    pub tests: Vec<TestRunReceipt>,
    pub audits: Vec<AuditReceipt>,
    pub repairs: Vec<RepairReceipt>,
    pub events: Vec<RunEvent>,
    pub scheduler_state: Option<SchedulerState>,
    pub evidence_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fiber_castor: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_files: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_file_paths: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct StartRunInput {
    pub traspaso: Option<crate::objetivos::Traspaso>,
    pub run_id: Option<String>,
    pub mode: Option<String>,
    pub project_id: Option<String>,
    pub provider: Option<String>,
    pub objective: Option<String>,
    pub s0: Option<Value>,
    pub manifest: Option<Value>,
    pub implementers: Option<Vec<String>>,
    pub max_repairs: Option<usize>,
    pub timeout_ms: Option<u64>,
    pub context_files: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DryRunPlan {
    pub ok: bool,
    pub mode: String,
    pub project_id: String,
    pub repo_path: String,
    pub base_commit: String,
    pub manifest_sha256: Option<String>,
    pub objective: String,
    pub implementers: Vec<String>,
    pub assignments: Vec<S0Assignment>,
    pub test_contract: TestContract,
    pub limits: S0Limits,
    pub planned_invocations: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_files: Vec<String>,
}

// ============================================================================
// LiveRunner Implementation
// ============================================================================

pub type RunEventListener = Arc<dyn Fn(&str, &RunEvent) + Send + Sync>;

pub struct LiveRunner {
    config: LiveRunnerConfig,
    pinned_agy: Mutex<Option<PinnedBinary>>,
    runs: Mutex<BTreeMap<String, RunEvidence>>,
    start_guard: Mutex<()>,
    active_run_id: Mutex<Option<String>>,
    active_cancel: Mutex<Option<Arc<AtomicBool>>>,
    run_counter: Mutex<u64>,
    event_listener: Mutex<Option<RunEventListener>>,
}

impl LiveRunner {
    pub fn new(mut config: LiveRunnerConfig) -> Result<Self, RunnerRefusal> {
        fs::create_dir_all(&config.evidence_dir).map_err(|e| {
            RunnerRefusal::new(
                "EVIDENCE_DIR_ERROR",
                Some(json!({ "message": e.to_string() })),
            )
        })?;
        if config.castor_bridge.is_none() && config.fiber_castor_config.is_none() {
            if let Ok(Some(cfg)) = crate::castor::fiber_castor_from_process_env() {
                config.castor_bridge =
                    Some(Arc::new(crate::castor::HttpCastorBridge::new(cfg.clone())));
                config.fiber_castor_config = Some(cfg);
            }
        }
        Ok(Self {
            config,
            pinned_agy: Mutex::new(None),
            runs: Mutex::new(BTreeMap::new()),
            start_guard: Mutex::new(()),
            active_run_id: Mutex::new(None),
            active_cancel: Mutex::new(None),
            run_counter: Mutex::new(0),
            event_listener: Mutex::new(None),
        })
    }

    pub fn set_event_listener(&self, listener: RunEventListener) {
        *self
            .event_listener
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(listener);
    }

    pub fn active_run_id(&self) -> Option<String> {
        self.active_run_id
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn config(&self) -> &LiveRunnerConfig {
        &self.config
    }

    pub fn providers_status(&self) -> BTreeMap<String, ResolvedBinary> {
        let mut map = BTreeMap::new();
        map.insert(
            "claude".to_string(),
            resolve_executable("claude", self.config.claude_path.as_deref(), &[]),
        );
        map.insert(
            "codex".to_string(),
            resolve_executable("codex", self.config.codex_path.as_deref(), &[]),
        );
        let agy_default = PathBuf::from(AGY_DEFAULT_CLI_PATH);
        let agy_explicit = self
            .config
            .agy_path
            .as_deref()
            .or(Some(agy_default.as_path()));
        map.insert(
            "antigravity".to_string(),
            resolve_executable("agy", agy_explicit, &[]),
        );
        map
    }

    pub fn ensure_pinned_agy(&self) -> Result<PinnedBinary, RunnerRefusal> {
        let p_status = self.providers_status();
        let agy_info = p_status.get("antigravity");
        let Some(agy_path_str) = agy_info.and_then(|p| p.path.as_deref()) else {
            return Err(RunnerRefusal::new("AGY_NOT_AVAILABLE", None));
        };
        let agy_path = PathBuf::from(agy_path_str);

        {
            let guard = self.pinned_agy.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(pinned) = &*guard {
                if pinned.source_path == agy_path && pinned.pinned_path.exists() {
                    return Ok(pinned.clone());
                }
            }
        }

        let pin_dir = self
            .config
            .evidence_dir
            .join(".pinned-bin")
            .join(format!("pid-{}", std::process::id()));
        let pinned = pin_agy_binary(&agy_path, &pin_dir)
            .map_err(|e| RunnerRefusal::new(e.code(), Some(json!({ "message": e.to_string() }))))?;
        *self.pinned_agy.lock().unwrap_or_else(|e| e.into_inner()) = Some(pinned.clone());
        Ok(pinned)
    }

    pub fn runtime_identity(&self) -> Value {
        let p = self.providers_status();
        let pinned_guard = self.pinned_agy.lock().unwrap_or_else(|e| e.into_inner());
        let agy_entry = if let Some(pinned) = &*pinned_guard {
            json!({
                "provider": "antigravity",
                "available": true,
                "path": pinned.source_path.to_string_lossy(),
                "pinned_path": pinned.pinned_path.to_string_lossy(),
                "sha256": pinned.sha256,
                "size_bytes": pinned.size_bytes
            })
        } else {
            serde_json::to_value(p.get("antigravity")).unwrap_or(Value::Null)
        };

        let sb_exists = self.config.sandbox_exec_path.is_file();
        let sb_sha = if sb_exists {
            file_sha256(&self.config.sandbox_exec_path)
        } else {
            None
        };

        json!({
            "node_version": "rust-fiber/0.1.0",
            "platform": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "pid": std::process::id(),
            "models": {
                "claude_supervisor": self.config.models.claude_supervisor,
                "claude_auditor": self.config.models.claude_auditor,
                "claude_implementer": self.config.models.claude_implementer,
                "codex_implementer": self.config.models.codex_implementer,
                "agy_implementer": self.config.models.agy_implementer
            },
            "efforts": {
                "claude_supervisor": self.config.models.claude_supervisor_effort,
                "claude_auditor": self.config.models.claude_auditor_effort,
                "claude_implementer": self.config.models.claude_implementer_effort,
                "codex_implementer": self.config.models.codex_reasoning_effort
            },
            "providers": {
                "claude": p.get("claude"),
                "codex": p.get("codex"),
                "antigravity": agy_entry
            },
            "sandbox_exec": {
                "path": self.config.sandbox_exec_path.to_string_lossy(),
                "available": sb_exists,
                "sha256": sb_sha
            }
        })
    }

    pub fn project_test_script(&self, repo_path: &Path) -> Option<String> {
        let pkg_path = repo_path.join("package.json");
        let raw = fs::read_to_string(pkg_path).ok()?;
        let pkg: Value = serde_json::from_str(&raw).ok()?;
        let script = pkg
            .get("scripts")?
            .get("test")?
            .as_str()?
            .trim()
            .to_string();
        if script.is_empty() {
            None
        } else {
            Some(script)
        }
    }

    pub fn normalize_implementers(
        &self,
        raw: Option<&[String]>,
    ) -> Result<Vec<String>, RunnerRefusal> {
        let Some(list) = raw else {
            return Ok(MISSION_IMPLEMENTERS.iter().map(|s| s.to_string()).collect());
        };
        if list.is_empty() || list.len() > MISSION_IMPLEMENTERS.len() {
            return Err(RunnerRefusal::new("MISSION_IMPLEMENTERS_INVALID", None));
        }
        let mut unique = Vec::new();
        for item in list {
            let trimmed = item.trim().to_string();
            if !MISSION_IMPLEMENTERS.contains(&trimmed.as_str()) {
                return Err(RunnerRefusal::new("MISSION_IMPLEMENTERS_INVALID", None));
            }
            if !unique.contains(&trimmed) {
                unique.push(trimmed);
            }
        }
        if unique.len() != list.len() {
            return Err(RunnerRefusal::new("MISSION_IMPLEMENTERS_INVALID", None));
        }
        Ok(unique)
    }

    pub fn mission_preflight(&self, implementers: &[String]) -> Result<(), RunnerRefusal> {
        let p = self.providers_status();
        if !p.get("claude").map(|b| b.available).unwrap_or(false) {
            return Err(RunnerRefusal::new("CLAUDE_NOT_AVAILABLE", None));
        }
        for agent in implementers {
            if agent == "codex" && !p.get("codex").map(|b| b.available).unwrap_or(false) {
                return Err(RunnerRefusal::new("CODEX_NOT_AVAILABLE", None));
            }
            if agent == "antigravity" {
                if !p.get("antigravity").map(|b| b.available).unwrap_or(false) {
                    return Err(RunnerRefusal::new("AGY_NOT_AVAILABLE", None));
                }
                if !is_executable_file(&self.config.sandbox_exec_path) {
                    return Err(RunnerRefusal::new("SANDBOX_EXEC_MISSING", None));
                }
                self.ensure_pinned_agy()?;
            }
        }
        if !is_executable_file(&self.config.sandbox_exec_path) {
            return Err(RunnerRefusal::new("SANDBOX_EXEC_MISSING", None));
        }
        Ok(())
    }

    pub fn gravity_codex_preflight(&self) -> Result<(), RunnerRefusal> {
        let p = self.providers_status();
        if !p.get("antigravity").map(|b| b.available).unwrap_or(false) {
            return Err(RunnerRefusal::new("AGY_NOT_AVAILABLE", None));
        }
        if !p.get("codex").map(|b| b.available).unwrap_or(false) {
            return Err(RunnerRefusal::new("CODEX_NOT_AVAILABLE", None));
        }
        if !is_executable_file(&self.config.sandbox_exec_path) {
            return Err(RunnerRefusal::new("SANDBOX_EXEC_MISSING", None));
        }
        self.ensure_pinned_agy()?;
        Ok(())
    }

    pub fn mission_s0(
        &self,
        input: &StartRunInput,
        implementers: &[String],
    ) -> Result<S0Contract, RunnerRefusal> {
        let impl_refs: Vec<&str> = implementers.iter().map(String::as_str).collect();
        if let Some(manifest) = &input.manifest {
            let s0 =
                s0_from_manifest(manifest, &impl_refs).map_err(RunnerRefusal::from_contract)?;
            check_manifest_runtime_conflicts(
                &s0,
                None,
                input.objective.as_deref(),
                input.max_repairs,
                None,
                input.timeout_ms,
            )
            .map_err(RunnerRefusal::from_contract)?;
            return Ok(s0);
        }

        let s0_val = input.s0.as_ref().unwrap_or(&Value::Null);
        let assignments =
            validate_s0_assignments(s0_val, &impl_refs).map_err(RunnerRefusal::from_contract)?;

        let max_repairs = input.max_repairs.unwrap_or(MAX_REPAIRS);
        if max_repairs > MAX_REPAIRS {
            return Err(RunnerRefusal::new(
                "MISSION_LIMITS_INVALID",
                Some(json!({ "reason": "MAX_REPAIRS" })),
            ));
        }

        let timeout_per_invocation_ms = input.timeout_ms.unwrap_or(MISSION_TIMEOUT_MS);
        if !(TIMEOUT_MIN_MS..=TIMEOUT_MAX_MS).contains(&timeout_per_invocation_ms) {
            return Err(RunnerRefusal::new(
                "MISSION_LIMITS_INVALID",
                Some(json!({ "reason": "TIMEOUT" })),
            ));
        }

        let max_provider_invocations = invocation_budget(implementers.len(), max_repairs)
            .map_err(RunnerRefusal::from_contract)?;

        let context_files = if let Some(cf) = &input.context_files {
            let val = serde_json::to_value(cf).unwrap_or(Value::Null);
            crate::contracts::validate_context_files(Some(&val))
                .map_err(RunnerRefusal::from_contract)?
        } else {
            Vec::new()
        };

        Ok(S0Contract {
            assignments,
            project_id: input.project_id.clone().unwrap_or_default(),
            repo: None,
            base_commit: String::new(),
            objective: input
                .objective
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
            limits: S0Limits {
                max_provider_invocations,
                max_repairs,
                timeout_per_invocation_ms,
            },
            test: default_test_contract(),
            context_files,
            template: None,
        })
    }

    pub fn gravity_codex_s0(&self, input: &StartRunInput) -> Result<S0Contract, RunnerRefusal> {
        let implementers = ["codex"];
        if let Some(manifest) = &input.manifest {
            return s0_from_manifest(manifest, &implementers).map_err(RunnerRefusal::from_contract);
        }
        let s0_val = input.s0.as_ref().unwrap_or(&Value::Null);
        let assignments =
            validate_s0_assignments(s0_val, &implementers).map_err(RunnerRefusal::from_contract)?;

        let max_repairs = input.max_repairs.unwrap_or(MAX_REPAIRS);
        if max_repairs > MAX_REPAIRS {
            return Err(RunnerRefusal::new(
                "MISSION_LIMITS_INVALID",
                Some(json!({ "reason": "MAX_REPAIRS" })),
            ));
        }
        let timeout_per_invocation_ms = input.timeout_ms.unwrap_or(MISSION_TIMEOUT_MS);
        if !(TIMEOUT_MIN_MS..=TIMEOUT_MAX_MS).contains(&timeout_per_invocation_ms) {
            return Err(RunnerRefusal::new(
                "MISSION_LIMITS_INVALID",
                Some(json!({ "reason": "TIMEOUT" })),
            ));
        }
        let max_provider_invocations =
            invocation_budget(1, max_repairs).map_err(RunnerRefusal::from_contract)?;

        let context_files = if let Some(cf) = &input.context_files {
            let val = serde_json::to_value(cf).unwrap_or(Value::Null);
            crate::contracts::validate_context_files(Some(&val))
                .map_err(RunnerRefusal::from_contract)?
        } else {
            Vec::new()
        };

        Ok(S0Contract {
            assignments,
            project_id: input.project_id.clone().unwrap_or_default(),
            repo: None,
            base_commit: String::new(),
            objective: input
                .objective
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
            limits: S0Limits {
                max_provider_invocations,
                max_repairs,
                timeout_per_invocation_ms,
            },
            test: isolated_test_contract(),
            context_files,
            template: None,
        })
    }

    /// Dry-run (`--seco` mode for CLI `fiber correr <manifiesto> --repo <ruta> --seco`):
    /// Validates the manifest, verifies the repository and `base_commit` without launching models,
    /// and returns the complete invocation plan.
    pub fn dry_run_manifest(
        &self,
        manifest: &Value,
        repo_path: &Path,
    ) -> Result<DryRunPlan, RunnerRefusal> {
        let impl_arr = manifest
            .get("implementers")
            .and_then(Value::as_array)
            .ok_or_else(|| RunnerRefusal::new("MISSION_MANIFEST_INVALID", None))?;
        let implementers: Vec<String> = impl_arr
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect();
        let norm_impls = self.normalize_implementers(Some(&implementers))?;
        let impl_refs: Vec<&str> = norm_impls.iter().map(String::as_str).collect();
        let s0 = s0_from_manifest(manifest, &impl_refs).map_err(RunnerRefusal::from_contract)?;

        let disposable_root = repo_path.parent().unwrap_or(repo_path);
        let worktree_root = disposable_root.join("worktrees");
        let repo_check = assert_disposable_repository(DisposableRepoOptions {
            repo: repo_path,
            disposable_root,
            worktree_root: &worktree_root,
            base_sha: if s0.base_commit.is_empty() {
                "0000000000000000000000000000000000000000"
            } else {
                &s0.base_commit
            },
            pinned: None,
            marker_file: None,
        })
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;

        if !s0.base_commit.is_empty() && repo_check.head_sha != s0.base_commit {
            return Err(RunnerRefusal::new(
                "MANIFEST_BASE_COMMIT_MISMATCH",
                Some(json!({
                    "manifest": s0.base_commit,
                    "repo_head": repo_check.head_sha
                })),
            ));
        }

        let script = self.project_test_script(&repo_check.repo_root);
        if script.as_deref() != Some(s0.test.script.as_str()) {
            return Err(RunnerRefusal::new(
                "MANIFEST_TEST_COMMAND_MISMATCH",
                Some(json!({
                    "manifest": s0.test.command,
                    "required_script": s0.test.script,
                    "project": script
                })),
            ));
        }

        let mut planned_invocations = Vec::new();
        planned_invocations.push(json!({
            "step": 1,
            "role": "supervisor",
            "provider": "claude",
            "model": self.config.models.claude_supervisor,
            "mode": "read-only (sandbox-exec + --permission-mode plan)"
        }));
        for (i, a) in s0.assignments.iter().enumerate() {
            let provider = if a.agent == "antigravity" {
                "agy"
            } else {
                "codex"
            };
            let model = if a.agent == "antigravity" {
                &self.config.models.agy_implementer
            } else {
                &self.config.models.codex_implementer
            };
            planned_invocations.push(json!({
                "step": 2 + i,
                "role": "implementer",
                "agent": a.agent,
                "provider": provider,
                "model": model,
                "task_id": a.id,
                "write_scope": a.write_scope,
                "worktree": format!(".orchestor/worktrees/task-{}-{}", a.id, a.agent)
            }));
        }
        planned_invocations.push(json!({
            "step": 2 + s0.assignments.len(),
            "role": "auditor",
            "provider": "claude",
            "model": self.config.models.claude_auditor,
            "mode": "read-only (sandbox-exec + --permission-mode plan)"
        }));

        let dry_run_plan = DryRunPlan {
            ok: true,
            mode: "mission".to_string(),
            project_id: s0.project_id,
            repo_path: repo_check.repo_root.to_string_lossy().to_string(),
            base_commit: repo_check.head_sha.clone(),
            manifest_sha256: Some(sha256_hex(
                serde_json::to_string(manifest)
                    .unwrap_or_default()
                    .as_bytes(),
            )),
            objective: s0.objective,
            implementers: norm_impls,
            assignments: s0.assignments,
            test_contract: s0.test,
            limits: s0.limits,
            planned_invocations,
            context_files: s0.context_files.clone(),
        };

        if !s0.context_files.is_empty() {
            let repo_identity = repository_identity(&repo_check.repo_root).map_err(|e| {
                RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
            })?;
            let git = create_safe_git(repo_identity).map_err(|e| {
                RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
            })?;
            self.load_context_files(&git, &repo_check.head_sha, &s0.context_files)?;
        }

        Ok(dry_run_plan)
    }

    /// Read read-only reference context files from git base_commit (without touching dirty disk).
    /// Enforces: path syntax, max 8 files, max 24 KB total, no symlinks, regular blob files, UTF-8.
    pub fn load_context_files(
        &self,
        git: &SafeGit,
        base_sha: &str,
        paths: &[String],
    ) -> Result<Vec<ContextFileContent>, RunnerRefusal> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }

        validate_context_file_paths(paths).map_err(RunnerRefusal::from_contract)?;

        let mut results = Vec::new();
        let mut total_bytes: usize = 0;

        for path in paths {
            let ls_output = git.run(&["ls-tree", base_sha, path]).map_err(|e| {
                RunnerRefusal::new(
                    &e.code,
                    Some(json!({ "message": e.to_string(), "path": path })),
                )
            })?;

            let trimmed = ls_output.trim();
            if trimmed.is_empty() {
                return Err(RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "reason": format!("context file '{path}' not found in base commit {base_sha}")
                    })),
                ));
            }

            let line = trimmed.lines().next().unwrap_or("");
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                return Err(RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "reason": format!("malformed git ls-tree output for '{path}'")
                    })),
                ));
            }

            let mode = parts[0];
            let obj_type = parts[1];
            let obj_sha = parts[2];

            if mode == "120000" {
                return Err(RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "reason": format!("symbolic links are forbidden in context_files: '{path}'")
                    })),
                ));
            }

            if mode == "040000" || obj_type != "blob" {
                return Err(RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "reason": format!("directories and non-blob objects are forbidden in context_files: '{path}'")
                    })),
                ));
            }

            let bytes = git
                .run_bytes(&["cat-file", "blob", obj_sha], &GitRunOptions::default())
                .map_err(|e| {
                    RunnerRefusal::new(
                        &e.code,
                        Some(json!({ "message": e.to_string(), "path": path })),
                    )
                })?;

            total_bytes += bytes.len();
            if total_bytes > MAX_CONTEXT_TOTAL_BYTES {
                return Err(RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "bytes": total_bytes,
                        "max_bytes": MAX_CONTEXT_TOTAL_BYTES,
                        "reason": format!("total size of context_files ({total_bytes} bytes) exceeds limit of {MAX_CONTEXT_TOTAL_BYTES} bytes")
                    })),
                ));
            }

            let content = String::from_utf8(bytes).map_err(|_| {
                RunnerRefusal::new(
                    "MISSION_CONTEXT_FILES_INVALID",
                    Some(json!({
                        "path": path,
                        "reason": format!("context file '{path}' is not valid UTF-8 text")
                    })),
                )
            })?;

            let sha256 = sha256_hex(content.as_bytes());
            results.push(ContextFileContent {
                path: path.clone(),
                sha256,
                content,
            });
        }

        Ok(results)
    }

    /// Start and execute a run synchronously (`mission`, `gravity_codex`, or `single` mode),
    /// returning the completed `RunEvidence` once finished.
    pub fn start(
        &self,
        projects: &LiveProjects,
        input: StartRunInput,
    ) -> Result<RunEvidence, RunnerRefusal> {
        let _start_guard = match self.start_guard.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err(RunnerRefusal::new(
                    "RUN_ALREADY_ACTIVE",
                    Some(json!({ "active_run_id": self.active_run_id() })),
                ));
            }
            Err(std::sync::TryLockError::Poisoned(_)) => {
                return Err(RunnerRefusal::new("RUNNER_RECOVERY_REQUIRED", None));
            }
        };

        let mode = input.mode.as_deref().unwrap_or("single").to_string();
        if !matches!(mode.as_str(), "single" | "mission" | "gravity_codex") {
            return Err(RunnerRefusal::new("INVALID_MODE", None));
        }

        let is_mission = mode == "mission" || mode == "gravity_codex";
        let supervisor_backend = if mode == "gravity_codex" {
            "antigravity".to_string()
        } else {
            "claude".to_string()
        };

        let implementers = if mode == "gravity_codex" {
            vec!["codex".to_string()]
        } else if mode == "mission" {
            let from_manifest: Option<Vec<String>> = input
                .manifest
                .as_ref()
                .and_then(|m| m.get("implementers"))
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToString::to_string)
                        .collect()
                });
            let raw_impls = input.implementers.as_ref().or(from_manifest.as_ref());
            self.normalize_implementers(raw_impls.map(Vec::as_slice))?
        } else {
            Vec::new()
        };

        let s0_contract = if mode == "mission" {
            self.mission_preflight(&implementers)?;
            Some(self.mission_s0(&input, &implementers)?)
        } else if mode == "gravity_codex" {
            self.gravity_codex_preflight()?;
            Some(self.gravity_codex_s0(&input)?)
        } else {
            None
        };

        let resolved_project_id = s0_contract
            .as_ref()
            .map(|s| s.project_id.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| input.project_id.clone())
            .unwrap_or_default();

        let project: ProjectEntry = projects
            .get(&resolved_project_id)
            .map_err(|e| RunnerRefusal::new(&e, None))?;

        let objective = s0_contract
            .as_ref()
            .map(|s| s.objective.clone())
            .filter(|s| !s.is_empty())
            .or_else(|| input.objective.as_ref().map(|s| s.trim().to_string()))
            .unwrap_or_default();

        if objective.chars().count() < 12 {
            return Err(RunnerRefusal::new("OBJECTIVE_TOO_SHORT", None));
        }

        if !is_mission {
            let prov = input.provider.as_deref().unwrap_or("");
            if prov != "claude" && prov != "codex" {
                return Err(RunnerRefusal::new("INVALID_PROVIDER", None));
            }
            let p_status = self.providers_status();
            if !p_status.get(prov).map(|b| b.available).unwrap_or(false) {
                return Err(RunnerRefusal::new("PROVIDER_NOT_AVAILABLE", None));
            }
            if !is_executable_file(&self.config.sandbox_exec_path) {
                return Err(RunnerRefusal::new("SANDBOX_EXEC_MISSING", None));
            }
        }

        let repo_check = assert_disposable_repository(DisposableRepoOptions {
            repo: &project.repo_path,
            disposable_root: &project.root,
            worktree_root: &project.worktree_root,
            base_sha: &project.head,
            pinned: None,
            marker_file: None,
        })
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;

        if let Some(s0) = &s0_contract {
            if !s0.base_commit.is_empty() && repo_check.head_sha != s0.base_commit {
                return Err(RunnerRefusal::new(
                    "MANIFEST_BASE_COMMIT_MISMATCH",
                    Some(json!({
                        "manifest": s0.base_commit,
                        "repo_head": repo_check.head_sha
                    })),
                ));
            }
            if let Some(repo_str) = &s0.repo {
                let expected_repo = realpath_or_resolve(Path::new(repo_str));
                if expected_repo != repo_check.repo_root {
                    return Err(RunnerRefusal::new(
                        "MANIFEST_REPO_MISMATCH",
                        Some(json!({
                            "manifest": expected_repo.to_string_lossy(),
                            "project": repo_check.repo_root.to_string_lossy()
                        })),
                    ));
                }
            }
        }

        let script = self.project_test_script(&repo_check.repo_root);
        let single_contract = if !is_mission {
            script.as_deref().and_then(single_test_contract)
        } else {
            None
        };

        if let Some(s0) = &s0_contract {
            if script.as_deref() != Some(s0.test.script.as_str()) {
                return Err(RunnerRefusal::new(
                    "MANIFEST_TEST_COMMAND_MISMATCH",
                    Some(json!({
                        "manifest": s0.test.command,
                        "required_script": s0.test.script,
                        "project": script
                    })),
                ));
            }
        } else if single_contract.is_none() {
            return Err(RunnerRefusal::new(
                "SINGLE_MODE_TEST_CONTRACT_MISMATCH",
                Some(json!({
                    "allowed_scripts": ["node --test", "vitest run"],
                    "contract": "npm test (node --test)",
                    "required_script": "node --test",
                    "project": script
                })),
            ));
        }

        let run_id = if let Some(custom_id) = input.run_id.clone().filter(|s| !s.trim().is_empty())
        {
            custom_id
        } else {
            let mut c = self.run_counter.lock().unwrap_or_else(|e| e.into_inner());
            *c += 1;
            format!("run-{:x}-{:x}", now_epoch_ms(), *c)
        };

        let now = now_iso8601();
        let max_repairs = s0_contract
            .as_ref()
            .map(|s| s.limits.max_repairs)
            .unwrap_or(0);
        let max_invocations = s0_contract
            .as_ref()
            .map(|s| s.limits.max_provider_invocations)
            .unwrap_or(1);
        let invocation_timeout_ms = s0_contract
            .as_ref()
            .map(|s| s.limits.timeout_per_invocation_ms)
            .unwrap_or(self.config.timeout_ms);
        let test_contract = s0_contract
            .as_ref()
            .map(|s| s.test.clone())
            .or(single_contract)
            .unwrap_or_else(default_test_contract);

        let context_file_paths: Vec<String> = s0_contract
            .as_ref()
            .map(|s| s.context_files.clone())
            .or_else(|| input.context_files.clone())
            .unwrap_or_default();

        if s0_contract.is_none() && !context_file_paths.is_empty() {
            validate_context_file_paths(&context_file_paths)
                .map_err(RunnerRefusal::from_contract)?;
        }

        let repo_identity = repository_identity(&repo_check.repo_root)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let git = create_safe_git(repo_identity)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;

        let context_contents =
            self.load_context_files(&git, &repo_check.head_sha, &context_file_paths)?;
        let context_sha_map: Option<BTreeMap<String, String>> = if context_contents.is_empty() {
            None
        } else {
            Some(
                context_contents
                    .iter()
                    .map(|c| (c.path.clone(), c.sha256.clone()))
                    .collect(),
            )
        };
        let context_paths_opt = if context_file_paths.is_empty() {
            None
        } else {
            Some(context_file_paths)
        };

        let run = RunEvidence {
            traspaso: input.traspaso,
            id: run_id.clone(),
            mode: mode.clone(),
            supervisor_backend,
            implementers,
            project_id: project.id.clone(),
            project_name: project.label.clone(),
            repo_path: repo_check.repo_root.to_string_lossy().to_string(),
            base_sha: repo_check.head_sha,
            manifest: input.manifest.clone(),
            manifest_sha256: input
                .manifest
                .as_ref()
                .map(|m| sha256_hex(serde_json::to_string(m).unwrap_or_default().as_bytes())),
            s0: s0_contract.as_ref().map(|s| s.assignments.clone()),
            template: s0_contract.as_ref().and_then(|s| s.template.clone()),
            max_repairs,
            max_invocations,
            invocation_timeout_ms,
            test_contract,
            provider: if is_mission {
                Some("multi".to_string())
            } else {
                input.provider.clone()
            },
            objective,
            status: "RUNNING".to_string(),
            created_at: now.clone(),
            started_at: now,
            finished_at: None,
            plan: None,
            plan_sha: None,
            runtime: self.runtime_identity(),
            summary: Value::Null,
            receipts: Vec::new(),
            scope_reports: Vec::new(),
            candidates: Vec::new(),
            tests: Vec::new(),
            audits: Vec::new(),
            repairs: Vec::new(),
            events: Vec::new(),
            scheduler_state: None,
            evidence_file: None,
            fiber_castor: None,
            context_files: context_sha_map,
            context_file_paths: context_paths_opt,
        };

        let cancel_flag = Arc::new(AtomicBool::new(false));
        *self.active_run_id.lock().unwrap_or_else(|e| e.into_inner()) = Some(run_id.clone());
        *self.active_cancel.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(Arc::clone(&cancel_flag));
        self.runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(run_id.clone(), run);

        let exec_res = if is_mission {
            self.execute_mission(&run_id, Arc::clone(&cancel_flag))
        } else {
            self.execute_single(&run_id, Arc::clone(&cancel_flag))
        };

        if let Err(err) = exec_res {
            self.update_run(&run_id, |r| {
                if r.status == "RUNNING" {
                    r.status = if cancel_flag.load(Ordering::SeqCst) {
                        "INTERRUPTED".to_string()
                    } else {
                        "FAILED".to_string()
                    };
                }
                r.finished_at = Some(now_iso8601());
                if r.summary.is_null() {
                    r.summary = json!({
                        "status": r.status,
                        "reason": err.code,
                        "detail": err.detail
                    });
                }
            });
            let (status, summary) =
                self.read_run(&run_id, |r| (r.status.clone(), r.summary.clone()));
            self.emit_event(
                &run_id,
                "run_finished",
                json!({ "status": status, "summary": summary }),
            );
            let _ = self.write_evidence(&run_id);
        }

        *self.active_run_id.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.active_cancel.lock().unwrap_or_else(|e| e.into_inner()) = None;

        self.get(&run_id)
            .ok_or_else(|| RunnerRefusal::new("RUN_MISSING", None))
    }

    pub fn get(&self, id: &str) -> Option<RunEvidence> {
        self.runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id)
            .cloned()
    }

    pub fn list(&self) -> Vec<RunEvidence> {
        let mut list: Vec<RunEvidence> = self
            .runs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    pub fn cancel(&self, id: &str) -> Result<RunEvidence, RunnerRefusal> {
        let is_active = self
            .active_run_id
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_deref()
            == Some(id);
        if !is_active {
            return Err(RunnerRefusal::new("RUN_NOT_ACTIVE", None));
        }
        if let Some(cancel) = self
            .active_cancel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            cancel.store(true, Ordering::SeqCst);
        }
        self.emit_event(id, "cancel_requested", json!({}));
        self.get(id)
            .ok_or_else(|| RunnerRefusal::new("RUN_NOT_ACTIVE", None))
    }

    pub fn shutdown(&self) {
        if let Some(cancel) = self
            .active_cancel
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
        {
            cancel.store(true, Ordering::SeqCst);
        }
        let mut guard = self.pinned_agy.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(pinned) = guard.take() {
            if let Some(parent) = pinned.pinned_path.parent() {
                let _ = set_private_permissions(parent, true);
                let _ = fs::remove_dir_all(parent);
            }
        }
    }

    fn update_run<F: FnOnce(&mut RunEvidence)>(&self, run_id: &str, f: F) {
        let mut guard = self.runs.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(run) = guard.get_mut(run_id) {
            f(run);
        }
    }

    fn read_run<T, F: FnOnce(&RunEvidence) -> T>(&self, run_id: &str, f: F) -> T {
        let guard = self.runs.lock().unwrap_or_else(|e| e.into_inner());
        let run = guard.get(run_id).expect("run exists");
        f(run)
    }

    pub fn emit_event(&self, run_id: &str, kind: &str, data: Value) {
        let (event, listener) = {
            let mut guard = self.runs.lock().unwrap_or_else(|e| e.into_inner());
            let Some(run) = guard.get_mut(run_id) else {
                return;
            };
            let seq = (run.events.len() + 1) as u64;
            let map = data.as_object().cloned().unwrap_or_default();
            let event = RunEvent {
                seq,
                at: now_iso8601(),
                kind: kind.to_string(),
                data: map,
            };
            run.events.push(event.clone());
            let listener = self
                .event_listener
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            (event, listener)
        };
        if let Some(cb) = listener {
            cb(run_id, &event);
        }
    }

    fn timeout_for(&self, run_id: &str, role: &str) -> u64 {
        let inv_timeout = self.read_run(run_id, |r| r.invocation_timeout_ms);
        match role {
            "supervisor" => self
                .config
                .provider_timeouts
                .supervisor_ms
                .unwrap_or(inv_timeout),
            "implementer" => self
                .config
                .provider_timeouts
                .implementer_ms
                .unwrap_or(inv_timeout),
            "auditor" => self
                .config
                .provider_timeouts
                .auditor_ms
                .unwrap_or(inv_timeout),
            "test" => self.config.provider_timeouts.test_ms.unwrap_or(inv_timeout),
            _ => inv_timeout,
        }
    }

    // ========================================================================
    // Provider Invocations (`claude`, `codex`, `agy`)
    // ========================================================================

    #[allow(clippy::too_many_arguments)]
    fn invoke_provider(
        &self,
        run_id: &str,
        role: &str,
        provider: &str,
        executable: &Path,
        args: Vec<String>,
        cwd: &Path,
        task_id: Option<String>,
        attempt: u32,
        env_override: Option<BTreeMap<String, String>>,
        binary_sha256: Option<String>,
        pinned_binary_path: Option<String>,
        isolated_state_root: Option<String>,
        sandbox_profile_sha256: Option<String>,
        timeout_ms: Option<u64>,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<
        (
            InvocationReceipt,
            SpawnGroupResult,
            Option<AgyStreamSummary>,
        ),
        RunnerRefusal,
    > {
        let (receipts_len, max_invocations) =
            self.read_run(run_id, |r| (r.receipts.len(), r.max_invocations));
        if receipts_len >= max_invocations {
            return Err(RunnerRefusal::new(
                "MISSION_BUDGET_EXHAUSTED",
                Some(json!({
                    "used": receipts_len,
                    "max": max_invocations,
                    "role": role,
                    "provider": provider
                })),
            ));
        }

        let receipt_id = format!("{}-{}", role, receipts_len + 1);
        let started_at = now_iso8601();
        self.emit_event(
            run_id,
            "provider_started",
            json!({
                "receipt_id": receipt_id,
                "provider": provider,
                "role": role,
                "task_id": task_id,
                "attempt": attempt,
                "cwd": cwd.to_string_lossy(),
                "args": args
            }),
        );

        let agy_parser: Option<Arc<Mutex<AgyStreamParser>>> = if provider == "agy" {
            Some(Arc::new(Mutex::new(AgyStreamParser::new(None))))
        } else {
            None
        };

        let env = env_override.unwrap_or_else(|| base_env(&self.config.extra_env));
        let resolved_timeout = timeout_ms.unwrap_or_else(|| self.timeout_for(run_id, role));

        let agy_parser_chunk = agy_parser.clone();
        let on_chunk: Option<crate::processes::ChunkCallback> = Some(Arc::new({
            let receipt_id_c = receipt_id.clone();
            let provider_c = provider.to_string();
            let role_c = role.to_string();
            let task_id_c = task_id.clone();
            move |stream: &str, text: &str| {
                if stream == "stdout" {
                    if let Some(p) = &agy_parser_chunk {
                        p.lock().unwrap_or_else(|e| e.into_inner()).push(text);
                    }
                }
                let _ = (&receipt_id_c, &provider_c, &role_c, &task_id_c);
            }
        }));

        let result = spawn_group(SpawnGroupOptions {
            executable: executable.to_path_buf(),
            args: args.clone(),
            cwd: cwd.to_path_buf(),
            env,
            stdin_data: None,
            timeout_ms: resolved_timeout,
            kill_grace_ms: self.config.kill_grace_ms,
            termination_confirm_ms: self.config.termination_confirm_ms,
            pipe_drain_timeout_ms: self.config.pipe_drain_timeout_ms,
            output_limit: OUTPUT_LIMIT,
            on_chunk,
            cancel_flag: Some(cancel_flag),
        });

        if !result.stdout.is_empty() {
            self.emit_event(
                run_id,
                "provider_output",
                json!({
                    "receipt_id": receipt_id,
                    "provider": provider,
                    "role": role,
                    "task_id": task_id,
                    "stream": "stdout",
                    "text": result.stdout.chars().take(4000).collect::<String>()
                }),
            );
        }
        if !result.stderr.is_empty() {
            self.emit_event(
                run_id,
                "provider_output",
                json!({
                    "receipt_id": receipt_id,
                    "provider": provider,
                    "role": role,
                    "task_id": task_id,
                    "stream": "stderr",
                    "text": result.stderr.chars().take(4000).collect::<String>()
                }),
            );
        }

        let agy_summary = agy_parser.map(|p| p.lock().unwrap_or_else(|e| e.into_inner()).end());
        if let Some(summary) = &agy_summary {
            for ev in &summary.events {
                let phase = ev.get("type").and_then(Value::as_str).unwrap_or("event");
                self.emit_event(
                    run_id,
                    "provider_state",
                    json!({
                        "receipt_id": receipt_id,
                        "provider": "agy",
                        "role": role,
                        "task_id": task_id,
                        "phase": phase,
                        "session_id": summary.session_id,
                        "status": summary.status,
                        "steps_count": summary.steps_count
                    }),
                );
            }
        }

        let agy_ok = match &agy_summary {
            Some(s) => s.result.is_some() && s.status.as_deref() != Some("error"),
            None => true,
        };

        let bin_sha = binary_sha256.or_else(|| file_sha256(executable));
        let usage = provider_usage(provider, &result.stdout, agy_summary.as_ref());
        let ok = result.ok && agy_ok;

        let receipt = InvocationReceipt {
            id: receipt_id.clone(),
            provider: provider.to_string(),
            role: role.to_string(),
            task_id: task_id.clone(),
            attempt,
            executable: executable.to_string_lossy().to_string(),
            binary_sha256: bin_sha,
            pinned_binary_path,
            args,
            cwd: cwd.to_string_lossy().to_string(),
            isolated_state_root,
            sandbox_profile_sha256,
            pid: result.pid,
            started_at: started_at.clone(),
            finished_at: result.finished_at.clone(),
            duration_ms: result.duration_ms,
            exit_code: result.code,
            signal: result.signal.clone(),
            timed_out: result.timed_out,
            cancelled: result.cancelled,
            termination: result.termination.clone(),
            ok,
            usage: usage.clone(),
            stdout_sha256: sha256_hex(result.stdout.as_bytes()),
            stderr_sha256: sha256_hex(result.stderr.as_bytes()),
            stdout_diagnostic: Some(diagnostic_text(&result.stdout)),
            stderr_diagnostic: Some(diagnostic_text(&result.stderr)),
            agy_session_id: agy_summary.as_ref().and_then(|s| s.session_id.clone()),
            agy_status: agy_summary.as_ref().and_then(|s| s.status.clone()),
            agy_steps_count: agy_summary.as_ref().map(|s| s.steps_count),
            agy_malformed_lines: agy_summary.as_ref().map(|s| s.malformed_count),
            context_files: self.read_run(run_id, |r| r.context_files.clone()),
        };

        self.update_run(run_id, |r| {
            r.receipts.push(receipt.clone());
        });

        let event_name = if ok {
            "provider_completed"
        } else {
            "provider_failed"
        };
        self.emit_event(
            run_id,
            event_name,
            json!({
                "receipt_id": receipt.id,
                "provider": provider,
                "role": role,
                "task_id": task_id,
                "attempt": attempt,
                "exit_code": receipt.exit_code,
                "timed_out": receipt.timed_out,
                "cancelled": receipt.cancelled,
                "termination": receipt.termination,
                "duration_ms": receipt.duration_ms,
                "usage": receipt.usage
            }),
        );

        Ok((receipt, result, agy_summary))
    }

    #[allow(clippy::too_many_arguments)]
    fn claude_read_only(
        &self,
        run_id: &str,
        role: &str,
        cwd: &Path,
        prompt: &str,
        schema: &Value,
        worktree_paths: &[PathBuf],
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(InvocationReceipt, SpawnGroupResult, String), RunnerRefusal> {
        let p_status = self.providers_status();
        let claude_bin = p_status
            .get("claude")
            .and_then(|b| b.path.as_ref())
            .map(PathBuf::from)
            .ok_or_else(|| RunnerRefusal::new("CLAUDE_NOT_AVAILABLE", None))?;

        let model = if role == "supervisor" {
            self.config.models.claude_supervisor.clone()
        } else {
            self.config.models.claude_auditor.clone()
        };
        let effort = if role == "supervisor" {
            self.config.models.claude_supervisor_effort.clone()
        } else {
            self.config.models.claude_auditor_effort.clone()
        };

        let claude_args = build_claude_read_only_argv(&ClaudeReadOnlyArgsOptions {
            schema_json: serde_json::to_string(schema).unwrap_or_default(),
            model: Some(model),
            effort: Some(effort),
            max_budget_usd: self.config.models.claude_max_budget_usd.clone(),
            prompt: prompt.to_string(),
        });

        let repo_path = self.read_run(run_id, |r| PathBuf::from(&r.repo_path));
        let profile_text = build_claude_read_only_profile(&ClaudeReadOnlySandboxOptions {
            repo_path,
            cwd: cwd.to_path_buf(),
            worktree_paths: worktree_paths.to_vec(),
        });
        let profile_sha256 = sha256_hex(profile_text.as_bytes());
        let profile_dir = self.config.evidence_dir.join(".sandbox-profiles");
        let _ = fs::create_dir_all(&profile_dir);
        let receipts_count = self.read_run(run_id, |r| r.receipts.len());
        let profile_path =
            profile_dir.join(format!("{}-{}-{}.sb", run_id, role, receipts_count + 1));
        let _ = fs::write(&profile_path, &profile_text);

        let mut sandbox_args = vec![
            "-f".to_string(),
            profile_path.to_string_lossy().to_string(),
            claude_bin.to_string_lossy().to_string(),
        ];
        sandbox_args.extend(claude_args);

        let claude_sha = file_sha256(&claude_bin);
        let res = self.invoke_provider(
            run_id,
            role,
            "claude",
            &self.config.sandbox_exec_path,
            sandbox_args,
            cwd,
            None,
            1,
            None,
            claude_sha,
            None,
            None,
            Some(profile_sha256),
            None,
            cancel_flag,
        );
        let _ = fs::remove_file(&profile_path);
        let (receipt, group_res, _) = res?;
        let text = claude_final_text(&group_res.stdout);
        Ok((receipt, group_res, text))
    }

    fn gravity_read_only(
        &self,
        run_id: &str,
        role: &str,
        cwd: &Path,
        prompt: &str,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(InvocationReceipt, SpawnGroupResult, String), RunnerRefusal> {
        let pinned = self.ensure_pinned_agy()?;
        let state_root = self
            .config
            .evidence_dir
            .join(".provider-state")
            .join(run_id)
            .join(format!("agy-{}", role));
        let _ = fs::create_dir_all(&state_root);
        let _ = fs::create_dir_all(cwd.join(".tmp"));

        let home_dir = std::env::var("HOME").ok().map(PathBuf::from);
        let profile_text = build_agy_sandbox_profile(&AgySandboxOptions {
            worktree_path: cwd.to_path_buf(),
            agy_state_root: Some(state_root.clone()),
            home_dir,
        });
        let profile_sha256 = sha256_hex(profile_text.as_bytes());
        let profile_path = state_root.join(format!("{}.sb", role));
        let _ = fs::write(&profile_path, &profile_text);

        let agy_args = build_agy_argv(&AgyArgsOptions {
            prompt: prompt.to_string(),
            worktree_path: cwd.to_path_buf(),
            mode: Some("ask".to_string()),
            model: Some(self.config.models.agy_implementer.clone()),
            output_format: Some("stream-json".to_string()),
        })
        .map_err(|e| RunnerRefusal::new(e.code(), None))?;

        let mut sandbox_args = vec![
            "-f".to_string(),
            profile_path.to_string_lossy().to_string(),
            pinned.pinned_path.to_string_lossy().to_string(),
        ];
        sandbox_args.extend(agy_args);

        let env = agy_child_env(Some(&base_env(&self.config.extra_env)), cwd);
        let (receipt, group_res, agy_summary) = self.invoke_provider(
            run_id,
            role,
            "agy",
            &self.config.sandbox_exec_path,
            sandbox_args,
            cwd,
            None,
            1,
            Some(env),
            Some(pinned.sha256),
            Some(pinned.pinned_path.to_string_lossy().to_string()),
            Some(state_root.to_string_lossy().to_string()),
            Some(profile_sha256),
            None,
            cancel_flag,
        )?;

        let response_text = agy_summary
            .and_then(|s| s.result)
            .and_then(|r| {
                r.get("response")
                    .or_else(|| r.get("text"))
                    .and_then(Value::as_str)
                    .map(ToString::to_string)
            })
            .unwrap_or_else(|| group_res.stdout.clone());

        Ok((receipt, group_res, response_text))
    }

    #[allow(clippy::too_many_arguments)]
    fn run_implementer(
        &self,
        run_id: &str,
        agent: &str,
        task_id: &str,
        attempt: u32,
        worktree_path: &Path,
        prompt: &str,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(InvocationReceipt, SpawnGroupResult), RunnerRefusal> {
        let p_status = self.providers_status();
        let state_root = self
            .config
            .evidence_dir
            .join(".provider-state")
            .join(run_id)
            .join(format!("{}-{}-{}", agent, task_id, attempt));
        let _ = fs::create_dir_all(&state_root);

        if agent == "codex" {
            let codex_bin = p_status
                .get("codex")
                .and_then(|b| b.path.as_ref())
                .map(PathBuf::from)
                .ok_or_else(|| RunnerRefusal::new("CODEX_NOT_AVAILABLE", None))?;

            let codex_home = state_root.join("codex-home");
            let _ = fs::create_dir_all(&codex_home);
            if let Ok(real_home) = std::env::var("HOME") {
                let real_auth = Path::new(&real_home).join(".codex").join("auth.json");
                let target_auth = codex_home.join("auth.json");
                if real_auth.exists() && !target_auth.exists() {
                    if let Ok(bytes) = fs::read(&real_auth) {
                        let _ = fs::write(&target_auth, bytes);
                        let _ = set_private_permissions(&target_auth, false);
                    }
                }
            }

            let args = build_codex_implementer_argv(&CodexImplementerArgsOptions {
                worktree_path: worktree_path.to_path_buf(),
                model: Some(self.config.models.codex_implementer.clone()),
                reasoning_effort: Some(self.config.models.codex_reasoning_effort.clone()),
                prompt: prompt.to_string(),
            });

            let mut extra = self.config.extra_env.clone();
            extra.insert(
                "CODEX_HOME".to_string(),
                codex_home.to_string_lossy().to_string(),
            );
            extra.insert(
                "TMPDIR".to_string(),
                state_root.to_string_lossy().to_string(),
            );
            let env = base_env(&extra);

            let (receipt, group_res, _) = self.invoke_provider(
                run_id,
                "implementer",
                "codex",
                &codex_bin,
                args,
                worktree_path,
                Some(task_id.to_string()),
                attempt,
                Some(env),
                None,
                None,
                Some(codex_home.to_string_lossy().to_string()),
                None,
                None,
                cancel_flag,
            )?;
            return Ok((receipt, group_res));
        }

        if agent == "antigravity" {
            let pinned = self.ensure_pinned_agy()?;
            let _ = fs::create_dir_all(worktree_path.join(".tmp"));
            let home_dir = std::env::var("HOME").ok().map(PathBuf::from);
            let profile_text = build_agy_sandbox_profile(&AgySandboxOptions {
                worktree_path: worktree_path.to_path_buf(),
                agy_state_root: Some(state_root.clone()),
                home_dir,
            });
            let profile_sha256 = sha256_hex(profile_text.as_bytes());
            let profile_path = state_root.join("agy-seatbelt.sb");
            let _ = fs::write(&profile_path, &profile_text);

            self.emit_event(
                run_id,
                "sandbox_applied",
                json!({
                    "agent": "antigravity",
                    "task_id": task_id,
                    "attempt": attempt,
                    "profile_sha256": profile_sha256,
                    "worktree_path": worktree_path.to_string_lossy()
                }),
            );

            let agy_args = build_agy_argv(&AgyArgsOptions {
                prompt: prompt.to_string(),
                worktree_path: worktree_path.to_path_buf(),
                mode: Some("agent".to_string()),
                model: Some(self.config.models.agy_implementer.clone()),
                output_format: Some("stream-json".to_string()),
            })
            .map_err(|e| RunnerRefusal::new(e.code(), None))?;

            let mut sandbox_args = vec![
                "-f".to_string(),
                profile_path.to_string_lossy().to_string(),
                pinned.pinned_path.to_string_lossy().to_string(),
            ];
            sandbox_args.extend(agy_args);

            let env = agy_child_env(Some(&base_env(&self.config.extra_env)), worktree_path);
            let (receipt, group_res, _) = self.invoke_provider(
                run_id,
                "implementer",
                "agy",
                &self.config.sandbox_exec_path,
                sandbox_args,
                worktree_path,
                Some(task_id.to_string()),
                attempt,
                Some(env),
                Some(pinned.sha256),
                Some(pinned.pinned_path.to_string_lossy().to_string()),
                Some(state_root.to_string_lossy().to_string()),
                Some(profile_sha256),
                None,
                cancel_flag,
            )?;
            return Ok((receipt, group_res));
        }

        // Claude implementer (single mode)
        let claude_bin = p_status
            .get("claude")
            .and_then(|b| b.path.as_ref())
            .map(PathBuf::from)
            .ok_or_else(|| RunnerRefusal::new("CLAUDE_NOT_AVAILABLE", None))?;
        let args = build_claude_implementer_argv(&ClaudeImplementerArgsOptions {
            model: Some(self.config.models.claude_implementer.clone()),
            effort: Some(self.config.models.claude_implementer_effort.clone()),
            max_budget_usd: self.config.models.claude_max_budget_usd.clone(),
            prompt: prompt.to_string(),
        });
        let (receipt, group_res, _) = self.invoke_provider(
            run_id,
            "implementer",
            "claude",
            &claude_bin,
            args,
            worktree_path,
            Some(task_id.to_string()),
            attempt,
            None,
            None,
            None,
            None,
            None,
            None,
            cancel_flag,
        )?;
        Ok((receipt, group_res))
    }

    // ========================================================================
    // Candidate Building, Fingerprinting & Sandbox Tests
    // ========================================================================

    pub fn candidate_fingerprint(&self, identity: &GitIdentity) -> CandidateFingerprint {
        let Ok(git) = create_safe_git(identity.clone()) else {
            return CandidateFingerprint {
                head_sha: None,
                status_lines: Vec::new(),
                status_sha256: sha256_hex(b""),
                worktree_clean: false,
            };
        };
        let head = git
            .run(&["rev-parse", "--verify", "HEAD"])
            .ok()
            .map(|r| r.trim().to_string());
        let status = git
            .run(&[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--ignored=matching",
            ])
            .unwrap_or_default();
        let status_lines: Vec<String> = status
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        CandidateFingerprint {
            head_sha: head,
            status_sha256: sha256_hex(status.as_bytes()),
            worktree_clean: status_lines.is_empty(),
            status_lines,
        }
    }

    fn copy_clean_files(
        &self,
        from_root: &Path,
        to_root: &Path,
        files: &[String],
    ) -> Result<Vec<String>, SafeGitError> {
        let mut copied = Vec::new();
        for rel in files {
            let src = from_root.join(rel);
            if !src.exists() {
                continue;
            }
            let st = fs::symlink_metadata(&src).map_err(|e| {
                SafeGitError::new("IO_ERROR", Some(json!({ "error": e.to_string() })))
            })?;
            if st.file_type().is_symlink() || !st.is_file() {
                continue;
            }
            let dst = to_root.join(rel);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    SafeGitError::new("IO_ERROR", Some(json!({ "error": e.to_string() })))
                })?;
            }
            fs::copy(&src, &dst).map_err(|e| {
                SafeGitError::new("IO_ERROR", Some(json!({ "error": e.to_string() })))
            })?;
            copied.push(rel.clone());
        }
        Ok(copied)
    }

    fn build_candidate(
        &self,
        run_id: &str,
        cycle: usize,
        worktrees: &BTreeMap<String, ProvisionedWorktree>,
        scope_by_agent: &BTreeMap<String, ScopeAuditReport>,
    ) -> Result<(CandidateReport, Option<ProvisionedWorktree>), RunnerRefusal> {
        let (repo_path, base_sha, s0_opt, manifest_sha) = self.read_run(run_id, |r| {
            (
                PathBuf::from(&r.repo_path),
                r.base_sha.clone(),
                r.s0.clone().unwrap_or_default(),
                r.manifest_sha256.clone(),
            )
        });
        let disposable_root = repo_path.parent().unwrap_or(&repo_path);
        let worktree_root = disposable_root.join("worktrees");
        let _ = cleanup_worktree(&repo_path, &worktree_root, "candidate");

        let candidate_wt = provision_worktree(ProvisionWorktreeOptions {
            repo: &repo_path,
            disposable_root,
            worktree_root: &worktree_root,
            task_id: "candidate",
            base_sha: &base_sha,
            pinned: None,
        })
        .map_err(|e| {
            RunnerRefusal::new(
                "CANDIDATE_PROVISION_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;

        let mut all_violations: Vec<Value> = Vec::new();
        let mut copied_files: Vec<String> = Vec::new();

        for entry in &s0_opt {
            let scope = scope_by_agent.get(&entry.agent);
            let wt = worktrees.get(&entry.agent);
            if let Some(sc) = scope {
                if !sc.ok {
                    for v in &sc.violations {
                        all_violations.push(json!({
                            "agent": entry.agent,
                            "code": v.code,
                            "path": v.path,
                            "detail": v.detail
                        }));
                    }
                    continue;
                }
            } else {
                all_violations.push(json!({
                    "agent": entry.agent,
                    "code": "MISSING_SCOPE_REPORT"
                }));
                continue;
            }
            if let Some(w) = wt {
                let copied = self
                    .copy_clean_files(&w.path, &candidate_wt.path, &entry.write_scope)
                    .unwrap_or_default();
                copied_files.extend(copied);
            }
        }

        let union_scope: Vec<String> = s0_opt
            .iter()
            .flat_map(|e| e.write_scope.iter().cloned())
            .collect();
        let cand_ident = restore_pinned_worktree(
            &candidate_wt.git_identity,
            &repo_path,
            &candidate_wt.path,
            "candidate",
        )
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let cand_git = create_safe_git(cand_ident)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let mut cand_opts = ScopeAuditOptions::new(&cand_git, &base_sha, &union_scope);
        cand_opts.worktree_path = Some(&candidate_wt.path);
        let candidate_scope = audit_worktree_scope(cand_opts).map_err(|e| {
            RunnerRefusal::new(
                "CANDIDATE_SCOPE_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;

        if !candidate_scope.ok {
            for v in &candidate_scope.violations {
                all_violations.push(json!({
                    "agent": "candidate",
                    "code": v.code,
                    "path": v.path,
                    "detail": v.detail
                }));
            }
        }

        let _ = cand_git.run(&["add", "-A"]);
        let diff = cand_git
            .run(&["diff", "--cached", "--binary"])
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let diff_sha = sha256_hex(diff.as_bytes());
        let scope_ok = all_violations.is_empty() && candidate_scope.ok;
        let mut commit_sha = None;

        if scope_ok && !diff.trim().is_empty() {
            let mut config = BTreeMap::new();
            config.insert("user.name".to_string(), "ORCHESTOR Engine".to_string());
            config.insert(
                "user.email".to_string(),
                "engine@orchestor.local".to_string(),
            );
            if cand_git
                .run_with_options(
                    &[
                        "commit",
                        "--no-gpg-sign",
                        "-m",
                        &format!("ORCHESTOR candidate {run_id} cycle {cycle}"),
                    ],
                    &GitRunOptions {
                        config,
                        ..Default::default()
                    },
                )
                .is_ok()
            {
                commit_sha = cand_git
                    .run(&["rev-parse", "--verify", "HEAD"])
                    .ok()
                    .map(|s| s.trim().to_string());
            }
        }

        let report = CandidateReport {
            cycle,
            base_sha,
            commit_sha: commit_sha.clone(),
            manifest_sha256: manifest_sha,
            diff_sha256: Some(diff_sha.clone()),
            files: copied_files,
            scope_ok,
            violations: all_violations,
            diff: diff.chars().take(12_000).collect(),
            worktree_path: Some(candidate_wt.worktree_path.to_string_lossy().to_string()),
        };

        self.update_run(run_id, |r| {
            r.candidates.push(report.clone());
        });
        self.emit_event(
            run_id,
            "candidate_created",
            json!({
                "cycle": cycle,
                "scope_ok": report.scope_ok,
                "commit_sha": report.commit_sha,
                "manifest_sha256": report.manifest_sha256,
                "diff_sha256": report.diff_sha256,
                "files": report.files,
                "violations": report.violations
            }),
        );

        Ok((report, Some(candidate_wt)))
    }

    fn load_template_at_base(
        &self,
        repo_path: &Path,
        base_sha: &str,
        spec: &TemplateS0,
    ) -> Result<Template, RunnerRefusal> {
        let identity = repository_identity(repo_path)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let git = create_safe_git(identity)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let bytes = git
            .run_bytes(
                &["show", &format!("{base_sha}:docs/{}", spec.path)],
                &GitRunOptions::default(),
            )
            .map_err(|e| {
                RunnerRefusal::new(
                    "MISSION_TEMPLATE_INVALID",
                    Some(json!({ "message": e.to_string() })),
                )
            })?;
        load_template_zip(&bytes).map_err(RunnerRefusal::from_contract)
    }

    fn build_template_candidate(
        &self,
        run_id: &str,
        template: &Template,
        output: &str,
        values: &Value,
    ) -> Result<(CandidateReport, ProvisionedWorktree), RunnerRefusal> {
        let (repo_path, base_sha, manifest_sha) = self.read_run(run_id, |r| {
            (
                PathBuf::from(&r.repo_path),
                r.base_sha.clone(),
                r.manifest_sha256.clone(),
            )
        });
        let disposable_root = repo_path.parent().unwrap_or(&repo_path);
        let worktree_root = disposable_root.join("worktrees");
        let _ = cleanup_worktree(&repo_path, &worktree_root, "candidate");
        let candidate_wt = provision_worktree(ProvisionWorktreeOptions {
            repo: &repo_path,
            disposable_root,
            worktree_root: &worktree_root,
            task_id: "candidate",
            base_sha: &base_sha,
            pinned: None,
        })
        .map_err(|e| {
            RunnerRefusal::new(
                "CANDIDATE_PROVISION_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;

        let output_path = candidate_wt.path.join(output);
        let mut files = Vec::new();
        if template.repo || template.salida.is_some() {
            let salida = template.salida.as_deref().unwrap_or("");
            for (path, content) in
                rendered_template_files(template, values).map_err(RunnerRefusal::from_contract)?
            {
                let destination = candidate_wt.path.join(salida).join(&path);
                if let Some(parent) = destination.parent() {
                    fs::create_dir_all(parent).map_err(|e| {
                        RunnerRefusal::new(
                            "CANDIDATE_WRITE_FAILED",
                            Some(json!({ "message": e.to_string() })),
                        )
                    })?;
                }
                fs::write(&destination, content).map_err(|e| {
                    RunnerRefusal::new(
                        "CANDIDATE_WRITE_FAILED",
                        Some(json!({ "message": e.to_string() })),
                    )
                })?;
                files.push(
                    destination
                        .strip_prefix(&candidate_wt.path)
                        .unwrap_or(&destination)
                        .to_string_lossy()
                        .to_string(),
                );
            }
        } else {
            let html = render_template(template, values).map_err(RunnerRefusal::from_contract)?;
            if let Some(parent) = output_path.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    RunnerRefusal::new(
                        "CANDIDATE_WRITE_FAILED",
                        Some(json!({ "message": e.to_string() })),
                    )
                })?;
            }
            fs::write(&output_path, html).map_err(|e| {
                RunnerRefusal::new(
                    "CANDIDATE_WRITE_FAILED",
                    Some(json!({ "message": e.to_string() })),
                )
            })?;
            files.push(output.to_string());
        }
        if let Some(license) = &template.license {
            let license_path = if template.repo || template.salida.is_some() {
                candidate_wt
                    .path
                    .join(template.salida.as_deref().unwrap_or(""))
            } else {
                output_path
                    .parent()
                    .unwrap_or(&candidate_wt.path)
                    .to_path_buf()
            }
            .join("LICENSE-ATRIBUCION.md");
            fs::write(&license_path, license).map_err(|e| {
                RunnerRefusal::new(
                    "CANDIDATE_WRITE_FAILED",
                    Some(json!({ "message": e.to_string() })),
                )
            })?;
            files.push(
                license_path
                    .strip_prefix(&candidate_wt.path)
                    .unwrap_or(&license_path)
                    .to_string_lossy()
                    .to_string(),
            );
        }

        let identity = restore_pinned_worktree(
            &candidate_wt.git_identity,
            &repo_path,
            &candidate_wt.path,
            "candidate",
        )
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let git = create_safe_git(identity)
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        git.run(&["add", "-A"])
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let diff = git
            .run(&["diff", "--cached", "--binary"])
            .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let mut config = BTreeMap::new();
        config.insert("user.name".to_string(), "ORCHESTOR Engine".to_string());
        config.insert(
            "user.email".to_string(),
            "engine@orchestor.local".to_string(),
        );
        git.run_with_options(
            &[
                "commit",
                "--no-gpg-sign",
                "-m",
                &format!("ORCHESTOR candidate {run_id} template"),
            ],
            &GitRunOptions {
                config,
                ..Default::default()
            },
        )
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let commit_sha = git
            .run(&["rev-parse", "--verify", "HEAD"])
            .ok()
            .map(|s| s.trim().to_string());
        let report = CandidateReport {
            cycle: 0,
            base_sha,
            commit_sha,
            manifest_sha256: manifest_sha,
            diff_sha256: Some(sha256_hex(diff.as_bytes())),
            files,
            scope_ok: true,
            violations: Vec::new(),
            diff: diff.chars().take(12_000).collect(),
            worktree_path: Some(candidate_wt.path.to_string_lossy().to_string()),
        };
        self.update_run(run_id, |r| r.candidates.push(report.clone()));
        self.emit_event(
            run_id,
            "candidate_created",
            serde_json::to_value(&report).unwrap_or(Value::Null),
        );
        Ok((report, candidate_wt))
    }

    fn verify_test_sandbox(
        &self,
        candidate_path: &Path,
        profile_path: &Path,
        tmp_dir: &Path,
        home_dir: Option<&Path>,
        cache_dir: Option<&Path>,
        cancel_flag: Arc<AtomicBool>,
    ) -> Value {
        let expected = test_canary_expected(candidate_path, tmp_dir, home_dir, cache_dir);
        let args = vec![
            "-f".to_string(),
            profile_path.to_string_lossy().to_string(),
            self.config.node_binary.to_string_lossy().to_string(),
            "-e".to_string(),
            test_canary_script().to_string(),
            candidate_path.to_string_lossy().to_string(),
            tmp_dir.to_string_lossy().to_string(),
            expected.credential_probe_path.clone().unwrap_or_default(),
            if expected.credential_probe_exists {
                "1".to_string()
            } else {
                "0".to_string()
            },
            expected.cache_dir.clone().unwrap_or_default(),
        ];

        let env = test_sandbox_env(Some(&base_env(&self.config.extra_env)), tmp_dir);
        let result = spawn_group(SpawnGroupOptions {
            executable: self.config.sandbox_exec_path.clone(),
            args,
            cwd: candidate_path.to_path_buf(),
            env,
            stdin_data: None,
            timeout_ms: 10_000,
            kill_grace_ms: self.config.kill_grace_ms,
            termination_confirm_ms: self.config.termination_confirm_ms,
            pipe_drain_timeout_ms: self.config.pipe_drain_timeout_ms,
            output_limit: OUTPUT_LIMIT,
            on_chunk: None,
            cancel_flag: Some(cancel_flag),
        });

        let parsed: Option<Value> = serde_json::from_str(result.stdout.trim()).ok();
        let actual_ok = parsed
            .as_ref()
            .and_then(Value::as_object)
            .map(|o| {
                o.get("repo_write_denied").and_then(Value::as_bool) == Some(true)
                    && o.get("network_denied").and_then(Value::as_bool) == Some(true)
                    && o.get("credential_read_denied").and_then(Value::as_bool) == Some(true)
                    && o.get("tmp_write_allowed").and_then(Value::as_bool) == Some(true)
                    && o.get("cache_write_allowed").and_then(Value::as_bool) == Some(true)
            })
            .unwrap_or(false);

        let ok = result.code == Some(0) && !result.timed_out && !result.cancelled && actual_ok;
        json!({
            "ok": ok,
            "exit_code": result.code,
            "expected": expected,
            "actual": parsed,
            "stderr": diagnostic_text(&result.stderr)
        })
    }

    pub fn run_tests(
        &self,
        run_id: &str,
        candidate_path: &Path,
        cycle: usize,
        cancel_flag: Arc<AtomicBool>,
    ) -> TestRunReceipt {
        let contract = self.read_run(run_id, |r| r.test_contract.clone());
        self.emit_event(
            run_id,
            "tests_started",
            json!({
                "cycle": cycle,
                "cwd": candidate_path.to_string_lossy(),
                "command": contract.command
            }),
        );

        let receipt = if is_executable_file(&self.config.sandbox_exec_path)
            && isolatable_test_contract(Some(&contract))
        {
            self.run_isolated_tests(run_id, candidate_path, cycle, &contract, cancel_flag)
        } else {
            TestRunReceipt {
                cycle,
                command: contract.command,
                ok: false,
                exit_code: None,
                signal: None,
                timed_out: false,
                cancelled: false,
                termination: "REFUSED".to_string(),
                duration_ms: 0,
                output: "SANDBOX_EXEC_MISSING: isolated test sandbox is mandatory".to_string(),
                isolated: false,
                sandbox_profile_sha256: None,
                canary: None,
            }
        };

        self.update_run(run_id, |r| {
            r.tests.push(receipt.clone());
        });
        self.emit_event(
            run_id,
            "tests_completed",
            json!({
                "cycle": cycle,
                "command": receipt.command,
                "ok": receipt.ok,
                "exit_code": receipt.exit_code,
                "timed_out": receipt.timed_out,
                "duration_ms": receipt.duration_ms,
                "isolated": receipt.isolated,
                "sandbox_profile_sha256": receipt.sandbox_profile_sha256,
                "canary": receipt.canary
            }),
        );
        receipt
    }

    fn run_isolated_tests(
        &self,
        run_id: &str,
        candidate_path: &Path,
        cycle: usize,
        contract: &TestContract,
        cancel_flag: Arc<AtomicBool>,
    ) -> TestRunReceipt {
        let state_root = self
            .config
            .evidence_dir
            .join(".test-sandbox")
            .join(run_id)
            .join(format!("cycle-{}", cycle));
        let tmp_dir = state_root.join("tmp");
        let _ = fs::create_dir_all(&tmp_dir);

        let home_dir = std::env::var("HOME").ok().map(PathBuf::from);
        let cache_dir = user_cache_dir(home_dir.as_deref());
        let profile_text = build_test_sandbox_profile(&TestSandboxOptions {
            worktree_path: candidate_path.to_path_buf(),
            tmp_dir: tmp_dir.clone(),
            home_dir: home_dir.clone(),
            cache_dir: cache_dir.clone(),
        });
        let profile_sha256 = sha256_hex(profile_text.as_bytes());
        let profile_path = state_root.join("test-seatbelt.sb");
        let _ = fs::write(&profile_path, &profile_text);

        let canary = self.verify_test_sandbox(
            candidate_path,
            &profile_path,
            &tmp_dir,
            home_dir.as_deref(),
            cache_dir.as_deref(),
            Arc::clone(&cancel_flag),
        );

        let canary_ok = canary.get("ok").and_then(Value::as_bool) == Some(true);
        self.emit_event(
            run_id,
            "sandbox_applied",
            json!({
                "target": "tests",
                "cycle": cycle,
                "command": contract.command,
                "profile_sha256": profile_sha256,
                "worktree_path": candidate_path.to_string_lossy(),
                "canary_ok": canary_ok
            }),
        );

        if !canary_ok {
            let _ = fs::remove_dir_all(&state_root);
            return TestRunReceipt {
                cycle,
                command: contract.command.clone(),
                ok: false,
                exit_code: canary
                    .get("exit_code")
                    .and_then(Value::as_i64)
                    .map(|x| x as i32),
                signal: None,
                timed_out: false,
                cancelled: false,
                termination: "SANDBOX_CANARY_FAILED".to_string(),
                duration_ms: 0,
                output: format!("Test sandbox canary failed: {}", canary),
                isolated: true,
                sandbox_profile_sha256: Some(profile_sha256),
                canary: Some(canary),
            };
        }

        let mut args = vec![
            "-f".to_string(),
            profile_path.to_string_lossy().to_string(),
            self.config.node_binary.to_string_lossy().to_string(),
        ];
        args.extend(contract.args.iter().cloned());

        let env = test_sandbox_env(Some(&base_env(&self.config.extra_env)), &tmp_dir);
        let timeout_ms = self.timeout_for(run_id, "test");

        let result = spawn_group(SpawnGroupOptions {
            executable: self.config.sandbox_exec_path.clone(),
            args,
            cwd: candidate_path.to_path_buf(),
            env,
            stdin_data: None,
            timeout_ms,
            kill_grace_ms: self.config.kill_grace_ms,
            termination_confirm_ms: self.config.termination_confirm_ms,
            pipe_drain_timeout_ms: self.config.pipe_drain_timeout_ms,
            output_limit: OUTPUT_LIMIT,
            on_chunk: None,
            cancel_flag: Some(cancel_flag),
        });

        let _ = fs::remove_dir_all(&state_root);
        let combined = format!("{}\n{}", result.stdout, result.stderr)
            .trim()
            .to_string();
        if !combined.is_empty() {
            self.emit_event(
                run_id,
                "test_output",
                json!({
                    "cycle": cycle,
                    "stream": "combined",
                    "text": combined.chars().take(4000).collect::<String>()
                }),
            );
        }

        TestRunReceipt {
            cycle,
            command: contract.command.clone(),
            ok: result.ok,
            exit_code: result.code,
            signal: result.signal,
            timed_out: result.timed_out,
            cancelled: result.cancelled,
            termination: result.termination,
            duration_ms: result.duration_ms,
            output: combined.chars().take(8000).collect(),
            isolated: true,
            sandbox_profile_sha256: Some(profile_sha256),
            canary: Some(canary),
        }
    }

    // ========================================================================
    // Mission Execution Loop (`execute_mission`)
    // ========================================================================

    fn execute_template_mission(
        &self,
        run_id: &str,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(), RunnerRefusal> {
        let (repo_path, base_sha, objective, supervisor_backend, spec) =
            self.read_run(run_id, |r| {
                (
                    PathBuf::from(&r.repo_path),
                    r.base_sha.clone(),
                    r.objective.clone(),
                    r.supervisor_backend.clone(),
                    r.template.clone(),
                )
            });
        let spec = spec.ok_or_else(|| RunnerRefusal::new("MISSION_TEMPLATE_INVALID", None))?;
        let template = self.load_template_at_base(&repo_path, &base_sha, &spec)?;
        let prompt = template_supervisor_prompt(&objective, &template);
        let schema = template_response_schema(&template);
        let (receipt, provider_result, response) = if supervisor_backend == "antigravity" {
            self.gravity_read_only(
                run_id,
                "supervisor",
                &repo_path,
                &prompt,
                Arc::clone(&cancel_flag),
            )?
        } else {
            self.claude_read_only(
                run_id,
                "supervisor",
                &repo_path,
                &prompt,
                &schema,
                &[],
                Arc::clone(&cancel_flag),
            )?
        };
        if !provider_result.ok {
            self.finish_mission_early(
                run_id,
                if cancel_flag.load(Ordering::SeqCst) {
                    "INTERRUPTED"
                } else {
                    "FAILED"
                },
                json!({ "reason": "TEMPLATE_PROVIDER_FAILED", "receipt_id": receipt.id }),
            );
            return Ok(());
        }
        let values: Value = match serde_json::from_str(&response) {
            Ok(values) => values,
            Err(_) => {
                self.finish_mission_early(
                    run_id,
                    "BLOCKED",
                    json!({ "reason": "MISSION_TEMPLATE_INVALID", "detail": "VALUES_JSON" }),
                );
                return Ok(());
            }
        };
        if let Err(err) = render_template(&template, &values) {
            self.finish_mission_early(
                run_id,
                "BLOCKED",
                json!({ "reason": err.code, "detail": err.detail }),
            );
            return Ok(());
        }
        let (candidate, candidate_wt) =
            self.build_template_candidate(run_id, &template, &spec.output, &values)?;
        let identity = restore_pinned_worktree(
            &candidate_wt.git_identity,
            &repo_path,
            &candidate_wt.path,
            "candidate",
        )
        .map_err(|e| RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() }))))?;
        let before = self.candidate_fingerprint(&identity);
        let tests = self.run_tests(run_id, &candidate_wt.path, 0, Arc::clone(&cancel_flag));
        let after_tests = self.candidate_fingerprint(&identity);
        let immutable = before.head_sha == after_tests.head_sha
            && before.status_sha256 == after_tests.status_sha256
            && after_tests.worktree_clean;
        let audit_prompt = format!(
            "Audit this rendered template candidate for objective: {objective}. Return only the required audit JSON.{}",
            template_audit_context(&template, &candidate_wt.path)
        );
        let (_audit_receipt, audit_result, audit_text) = if supervisor_backend == "antigravity" {
            self.gravity_read_only(
                run_id,
                "auditor",
                &candidate_wt.path,
                &audit_prompt,
                Arc::clone(&cancel_flag),
            )?
        } else {
            self.claude_read_only(
                run_id,
                "auditor",
                &candidate_wt.path,
                &audit_prompt,
                &audit_schema(),
                std::slice::from_ref(&candidate_wt.path),
                Arc::clone(&cancel_flag),
            )?
        };
        let verdict = if audit_result.ok {
            parse_audit_verdict(&audit_text).ok()
        } else {
            None
        };
        let audit_verdict = verdict.as_ref().map(|v| v.verdict.clone());
        let outcome = mission_verdict(&MissionVerdictInput {
            cancelled: cancel_flag.load(Ordering::SeqCst),
            candidate_built: true,
            scope_ok: candidate.scope_ok,
            tests_ran: true,
            tests_passed: tests.ok,
            audit_verdict: audit_verdict.clone(),
            unroutable_count: 0,
            candidate_immutable: immutable,
            non_empty_diff: candidate.commit_sha.is_some() && !candidate.diff.trim().is_empty(),
            ..Default::default()
        });
        self.update_run(run_id, |r| {
            r.audits.push(AuditReceipt {
                cycle: 0,
                verdict: audit_verdict.unwrap_or_else(|| "BLOCK".to_string()),
                raw_verdict: None,
                engine_override: None,
                summary: verdict
                    .map(|v| v.summary)
                    .unwrap_or_else(|| "Auditor rejected".to_string()),
                findings: Vec::new(),
                unroutable: Vec::new(),
                candidate_immutable: Some(immutable),
            });
        });
        let _ = cleanup_worktree(
            &repo_path,
            repo_path
                .parent()
                .unwrap_or(&repo_path)
                .join("worktrees")
                .as_path(),
            "candidate",
        );
        let status = outcome.status.clone();
        self.finish_mission_early(
            run_id,
            &status,
            serde_json::to_value(outcome).unwrap_or(Value::Null),
        );
        Ok(())
    }

    fn execute_mission(
        &self,
        run_id: &str,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(), RunnerRefusal> {
        let (
            mode,
            supervisor_backend,
            implementers,
            s0_list,
            repo_path,
            base_sha,
            objective,
            _project_name,
            max_repairs,
            max_invocations,
            invocation_timeout_ms,
            test_contract,
            template,
        ) = self.read_run(run_id, |r| {
            (
                r.mode.clone(),
                r.supervisor_backend.clone(),
                r.implementers.clone(),
                r.s0.clone().unwrap_or_default(),
                PathBuf::from(&r.repo_path),
                r.base_sha.clone(),
                r.objective.clone(),
                r.project_name.clone(),
                r.max_repairs,
                r.max_invocations,
                r.invocation_timeout_ms,
                r.test_contract.clone(),
                r.template.clone(),
            )
        });

        if template.is_some() {
            return self.execute_template_mission(run_id, cancel_flag);
        }

        self.emit_event(
            run_id,
            "run_started",
            json!({
                "run_id": run_id,
                "mode": mode,
                "supervisor_backend": supervisor_backend,
                "implementers": implementers,
                "base_sha": base_sha,
                "s0": s0_list,
                "limits": {
                    "max_repairs": max_repairs,
                    "max_provider_invocations": max_invocations,
                    "timeout_per_invocation_ms": invocation_timeout_ms,
                    "test_command": test_contract.command
                }
            }),
        );

        let mut worktrees: BTreeMap<String, ProvisionedWorktree> = BTreeMap::new();
        let mut candidate_wt: Option<ProvisionedWorktree> = None;

        let res = (|| -> Result<(), RunnerRefusal> {
            let repo_identity = repository_identity(&repo_path).map_err(|e| {
                RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
            })?;
            let git = create_safe_git(repo_identity).map_err(|e| {
                RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
            })?;

            let raw_files = git
                .run(&["ls-tree", "-r", "--name-only", &base_sha])
                .map_err(|e| {
                    RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
                })?;
            let mut repo_files: Vec<String> = raw_files
                .lines()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();
            repo_files.sort();
            repo_files.truncate(200);

            let context_paths = self
                .read_run(run_id, |r| r.context_file_paths.clone())
                .unwrap_or_default();
            let context_contents = self.load_context_files(&git, &base_sha, &context_paths)?;

            // 1. Supervisor read-only plan
            let sup_prompt = supervisor_prompt(&crate::mission::SupervisorPromptOptions {
                objective: &objective,
                assignments: &s0_list,
                files: &repo_files,
                acceptance: &test_contract.command,
                provider: &supervisor_backend,
                context_files: &context_contents,
            })
            .map_err(RunnerRefusal::from_contract)?;
            let sup_schema = supervisor_schema(&s0_list).map_err(RunnerRefusal::from_contract)?;
            let (sup_receipt, sup_res, sup_text) = if supervisor_backend == "antigravity" {
                self.gravity_read_only(
                    run_id,
                    "supervisor",
                    &repo_path,
                    &sup_prompt,
                    Arc::clone(&cancel_flag),
                )?
            } else {
                self.claude_read_only(
                    run_id,
                    "supervisor",
                    &repo_path,
                    &sup_prompt,
                    &sup_schema,
                    &[],
                    Arc::clone(&cancel_flag),
                )?
            };

            if !sup_res.ok {
                let status = if cancel_flag.load(Ordering::SeqCst) {
                    "INTERRUPTED"
                } else {
                    "FAILED"
                };
                self.finish_mission_early(
                    run_id,
                    status,
                    json!({
                        "status": status,
                        "reason": "SUPERVISOR_FAILED",
                        "exit_code": sup_res.code,
                        "timed_out": sup_res.timed_out
                    }),
                );
                return Ok(());
            }

            let parsed_plan = match parse_supervisor_plan(&sup_text, &s0_list) {
                Ok(p) => p,
                Err(err) => {
                    self.emit_event(
                        run_id,
                        "mission_plan_rejected",
                        json!({
                            "code": err.code,
                            "detail": err.detail,
                            "receipt_id": sup_receipt.id
                        }),
                    );
                    self.finish_mission_early(
                        run_id,
                        "BLOCKED",
                        json!({
                            "status": "BLOCKED",
                            "reason": err.code,
                            "detail": err.detail
                        }),
                    );
                    return Ok(());
                }
            };

            let computed_plan_sha = parsed_plan.plan_sha256.clone();
            self.update_run(run_id, |r| {
                r.plan = parsed_plan.plan.clone();
                r.plan_sha = Some(computed_plan_sha.clone());
            });
            self.emit_event(
                run_id,
                "mission_planned",
                json!({
                    "plan_sha": computed_plan_sha,
                    "assignments": parsed_plan.assignments
                }),
            );
            self.emit_event(
                run_id,
                "plan_created",
                json!({
                    "plan_sha": computed_plan_sha,
                    "assignments": parsed_plan.assignments
                }),
            );

            // 2. Provision per-implementer worktrees
            let disposable_root = repo_path.parent().unwrap_or(&repo_path);
            let worktree_root = disposable_root.join("worktrees");
            for entry in &s0_list {
                let wt = provision_agent_worktree(
                    &repo_path,
                    disposable_root,
                    &worktree_root,
                    &entry.id,
                    &entry.agent,
                    &base_sha,
                    None,
                )
                .map_err(|e| {
                    RunnerRefusal::new(
                        "WORKTREE_PROVISION_FAILED",
                        Some(json!({ "message": e.to_string() })),
                    )
                })?;
                self.emit_event(
                    run_id,
                    "worktree_created",
                    json!({
                        "agent": entry.agent,
                        "task_id": entry.id,
                        "worktree_path": wt.path.to_string_lossy(),
                        "base_sha": base_sha
                    }),
                );
                worktrees.insert(entry.agent.clone(), wt);
            }

            // 3. Initial implementation by each implementer
            let mut impl_results: BTreeMap<String, (InvocationReceipt, SpawnGroupResult)> =
                BTreeMap::new();
            for entry in &s0_list {
                let wt = worktrees.get(&entry.agent).unwrap();
                let task = parsed_plan.tasks_by_agent.get(&entry.agent).unwrap();
                let mut prompt = implementer_prompt(
                    &objective,
                    task,
                    &wt.path.to_string_lossy(),
                    &test_contract.command,
                    &context_contents,
                )
                .map_err(RunnerRefusal::from_contract)?;
                if let Some(traspaso) = self.read_run(run_id, |r| r.traspaso.clone()) {
                    prompt.push_str(&traspaso.instruccion());
                }
                let res = self.run_implementer(
                    run_id,
                    &entry.agent,
                    &entry.id,
                    1,
                    &wt.path,
                    &prompt,
                    Arc::clone(&cancel_flag),
                )?;
                impl_results.insert(entry.agent.clone(), res);
            }

            // 3b. Optional controlled failure-injection experiment hook
            let mut experiment_record: Option<Value> = None;
            let mut env_map = std::collections::HashMap::new();
            for (k, v) in std::env::vars() {
                env_map.insert(k, v);
            }
            for (k, v) in &self.config.extra_env {
                env_map.insert(k.clone(), v.clone());
            }
            if let Ok(Some(exp_cfg)) = experiment_from_env(&env_map) {
                let mutation = &exp_cfg.mutation;
                for (agent, wt) in &worktrees {
                    let target_file = wt.path.join(&mutation.file);
                    if target_file.exists() {
                        if let Ok(text) = fs::read_to_string(&target_file) {
                            if let Ok(mutated) = apply_mutation(mutation, &text) {
                                let _ = fs::write(&target_file, mutated);
                                let applied = json!({
                                    "file": mutation.file,
                                    "kind": mutation.kind,
                                    "agent": agent,
                                    "sha256": exp_cfg.mutation_sha256,
                                });
                                experiment_record = Some(applied.clone());
                                self.emit_event(run_id, "experiment_replayed", applied);
                                break;
                            }
                        }
                    }
                }
            }

            if cancel_flag.load(Ordering::SeqCst) {
                self.finish_mission_early(
                    run_id,
                    "INTERRUPTED",
                    json!({
                        "status": "INTERRUPTED",
                        "reason": "OPERATOR_CANCELLED",
                        "experiment": experiment_record
                    }),
                );
                return Ok(());
            }

            // 4. Audit scopes -> build candidate -> test -> audit -> repair loop
            let mut cycle = 0usize;
            let mut final_outcome: Option<Value> = None;
            let mut castor_consultations: Vec<CastorConsultation> = Vec::new();

            while cycle <= max_repairs {
                let mut scope_by_agent: BTreeMap<String, ScopeAuditReport> = BTreeMap::new();
                for entry in &s0_list {
                    let wt = worktrees.get(&entry.agent).unwrap();
                    let wt_name = wt
                        .path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&entry.id);
                    let sc = match restore_pinned_worktree(
                        &wt.git_identity,
                        &repo_path,
                        &wt.path,
                        wt_name,
                    )
                    .and_then(create_safe_git)
                    {
                        Ok(git) => {
                            let mut opts =
                                ScopeAuditOptions::new(&git, &base_sha, &entry.write_scope);
                            opts.worktree_path = Some(&wt.path);
                            audit_worktree_scope(opts).unwrap_or_else(|e| ScopeAuditReport {
                                schema: SCOPE_AUDIT_SCHEMA.to_string(),
                                ok: false,
                                base_sha: base_sha.clone(),
                                head_sha: base_sha.clone(),
                                object_format: "sha1".to_string(),
                                write_scope: entry.write_scope.clone(),
                                changed_files: Vec::new(),
                                changes: Vec::new(),
                                violations: vec![crate::scope_audit::ScopeViolation {
                                    code: e.code.clone(),
                                    path: "<worktree>".to_string(),
                                    detail: Some(e.to_string()),
                                }],
                                proves_isolation: false,
                            })
                        }
                        Err(e) => ScopeAuditReport {
                            schema: SCOPE_AUDIT_SCHEMA.to_string(),
                            ok: false,
                            base_sha: base_sha.clone(),
                            head_sha: base_sha.clone(),
                            object_format: "sha1".to_string(),
                            write_scope: entry.write_scope.clone(),
                            changed_files: Vec::new(),
                            changes: Vec::new(),
                            violations: vec![crate::scope_audit::ScopeViolation {
                                code: e.code.clone(),
                                path: "<worktree>".to_string(),
                                detail: Some(e.to_string()),
                            }],
                            proves_isolation: false,
                        },
                    };
                    scope_by_agent.insert(entry.agent.clone(), sc.clone());
                    let record = json!({
                        "cycle": cycle,
                        "agent": entry.agent,
                        "task_id": entry.id,
                        "ok": sc.ok,
                        "changed_files": sc.changed_files,
                        "violations": sc.violations
                    });
                    self.update_run(run_id, |r| {
                        r.scope_reports.push(record.clone());
                    });
                    self.emit_event(run_id, "scope_checked", record);
                }

                let (candidate, built_wt) =
                    self.build_candidate(run_id, cycle, &worktrees, &scope_by_agent)?;
                candidate_wt = built_wt;
                let cand_wt_ref = candidate_wt.as_ref().unwrap();

                let cand_ident = restore_pinned_worktree(
                    &cand_wt_ref.git_identity,
                    &repo_path,
                    &cand_wt_ref.path,
                    "candidate",
                )
                .map_err(|e| {
                    RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
                })?;
                let pre_verify_fp = self.candidate_fingerprint(&cand_ident);
                let test_result =
                    self.run_tests(run_id, &cand_wt_ref.path, cycle, Arc::clone(&cancel_flag));
                let post_test_fp = self.candidate_fingerprint(&cand_ident);
                let immutable_after_tests = post_test_fp.head_sha == pre_verify_fp.head_sha
                    && post_test_fp.status_sha256 == pre_verify_fp.status_sha256
                    && post_test_fp.worktree_clean;

                if cancel_flag.load(Ordering::SeqCst) {
                    final_outcome = Some(json!(mission_verdict(&MissionVerdictInput {
                        cancelled: true,
                        candidate_built: true,
                        scope_ok: candidate.scope_ok,
                        tests_ran: true,
                        tests_passed: test_result.ok,
                        audit_verdict: None,
                        unroutable_count: 0,
                        candidate_immutable: immutable_after_tests,
                        non_empty_diff: false,
                        ..Default::default()
                    })));
                    break;
                }

                // Engine-enforced scope gate: if any implementer violated write_scope,
                // do not spend an Auditor call — route repair directly to violating owners.
                let mut scope_findings: Vec<AuditFinding> = Vec::new();
                for entry in &s0_list {
                    if let Some(sc) = scope_by_agent.get(&entry.agent) {
                        if !sc.ok {
                            let msg = sc
                                .violations
                                .iter()
                                .map(|v| format!("{}:{}", v.code, v.path))
                                .collect::<Vec<_>>()
                                .join(", ");
                            scope_findings.push(AuditFinding {
                                file: entry.write_scope[0].clone(),
                                problem: format!(
                                    "Scope violation in {} worktree ({msg}). Revert unauthorized paths and edit only your write_scope.",
                                    entry.agent
                                ),
                                fix: "Revert unauthorized paths and edit only your write_scope.".to_string(),
                                severity: Some("high".to_string()),
                                message: Some(format!(
                                    "Scope violation in {} worktree ({msg}). Revert unauthorized paths and edit only your write_scope.",
                                    entry.agent
                                )),
                                agent: Some(entry.agent.clone()),
                            });
                        }
                    }
                }

                let mut parsed_audit: AuditVerdict;
                let raw_verdict: Option<String>;
                let mut engine_override: Option<String> = None;
                let mut immutable_after_audit = immutable_after_tests;

                if !scope_findings.is_empty() {
                    raw_verdict = Some("ENGINE_SCOPE_GATE".to_string());
                    engine_override = Some("ENGINE_SCOPE_VIOLATION_REPAIR".to_string());
                    parsed_audit = AuditVerdict {
                        verdict: "REPAIR".to_string(),
                        summary: "Engine scope gate: worktree scope violation detected; routing repair to violating implementer.".to_string(),
                        findings: scope_findings,
                        engine_reason: engine_override.clone(),
                    };
                } else {
                    let cand_files: Vec<crate::mission::CandidateFileEntry> = candidate
                        .files
                        .iter()
                        .map(|p| crate::mission::CandidateFileEntry {
                            path: p.clone(),
                            sha256: String::new(),
                            agent: None,
                        })
                        .collect();
                    let cand_prompt = crate::mission::AuditorPromptCandidate {
                        candidate_sha: candidate
                            .commit_sha
                            .as_deref()
                            .unwrap_or(&candidate.base_sha),
                        base_sha: &candidate.base_sha,
                        files: &cand_files,
                        scope_ok: candidate.scope_ok,
                        scope_violations: &candidate.violations,
                        diff: &candidate.diff,
                        diff_sha256: candidate.diff_sha256.as_deref().unwrap_or(""),
                    };
                    let test_summary = crate::mission::TestReportSummary {
                        command: test_result.command.clone(),
                        exit_code: test_result.exit_code,
                        ok: test_result.ok,
                        total: Some(1),
                        passed: if test_result.ok { Some(1) } else { Some(0) },
                        failed: if test_result.ok { Some(0) } else { Some(1) },
                        output: test_result.output.clone(),
                    };
                    let auditor_provider = if supervisor_backend == "antigravity" {
                        "Gravity Orquesta"
                    } else {
                        "Claude"
                    };
                    let aud_prompt = auditor_prompt(
                        &objective,
                        &parsed_plan,
                        &cand_prompt,
                        &test_summary,
                        auditor_provider,
                    );
                    let mut wt_paths: Vec<PathBuf> =
                        worktrees.values().map(|w| w.path.clone()).collect();
                    wt_paths.push(cand_wt_ref.path.clone());

                    let (aud_receipt, aud_res, aud_text) = if supervisor_backend == "antigravity" {
                        self.gravity_read_only(
                            run_id,
                            "auditor",
                            &cand_wt_ref.path,
                            &aud_prompt,
                            Arc::clone(&cancel_flag),
                        )?
                    } else {
                        self.claude_read_only(
                            run_id,
                            "auditor",
                            &cand_wt_ref.path,
                            &aud_prompt,
                            &audit_schema(),
                            &wt_paths,
                            Arc::clone(&cancel_flag),
                        )?
                    };

                    let post_audit_fp = self.candidate_fingerprint(&cand_ident);
                    immutable_after_audit = immutable_after_tests
                        && post_audit_fp.head_sha == pre_verify_fp.head_sha
                        && post_audit_fp.status_sha256 == pre_verify_fp.status_sha256
                        && post_audit_fp.worktree_clean;

                    if !aud_res.ok {
                        final_outcome = Some(json!(mission_verdict(&MissionVerdictInput {
                            cancelled: cancel_flag.load(Ordering::SeqCst),
                            candidate_built: true,
                            scope_ok: candidate.scope_ok,
                            tests_ran: true,
                            tests_passed: test_result.ok,
                            audit_verdict: None,
                            unroutable_count: 0,
                            candidate_immutable: immutable_after_audit,
                            non_empty_diff: candidate.commit_sha.is_some()
                                && !candidate.diff.trim().is_empty(),
                            ..Default::default()
                        })));
                        break;
                    }

                    parsed_audit = match parse_audit_verdict(&aud_text) {
                        Ok(v) => v,
                        Err(err) => {
                            self.emit_event(
                                run_id,
                                "audit_reply_rejected",
                                json!({
                                    "cycle": cycle,
                                    "code": err.code,
                                    "detail": err.detail,
                                    "receipt_id": aud_receipt.id
                                }),
                            );
                            final_outcome = Some(json!({
                                "status": "BLOCKED",
                                "reason": err.code,
                                "detail": err.detail
                            }));
                            break;
                        }
                    };

                    raw_verdict = Some(parsed_audit.verdict.clone());
                    if !test_result.ok && parsed_audit.verdict == "PASS" {
                        engine_override = Some("ENGINE_OVERRIDE_TESTS_FAILED".to_string());
                        let fallback_findings: Vec<AuditFinding> = if !parsed_audit
                            .findings
                            .is_empty()
                        {
                            parsed_audit.findings.clone()
                        } else {
                            s0_list
                                .iter()
                                .map(|entry| AuditFinding {
                                    file: entry.write_scope[0].clone(),
                                    problem: "Tests failed (`npm test` exited non-zero) despite auditor PASS; fix failing tests within your write_scope.".to_string(),
                                    fix: "fix failing tests within your write_scope.".to_string(),
                                    severity: Some("high".to_string()),
                                    message: Some("Tests failed (`npm test` exited non-zero) despite auditor PASS; fix failing tests within your write_scope.".to_string()),
                                    agent: Some(entry.agent.clone()),
                                })
                                .collect()
                        };
                        parsed_audit = AuditVerdict {
                            verdict: "REPAIR".to_string(),
                            summary: format!(
                                "{} [Engine override: tests failed]",
                                parsed_audit.summary
                            ),
                            findings: fallback_findings,
                            engine_reason: engine_override.clone(),
                        };
                    }
                }

                let routing = route_repairs(&parsed_audit.findings, &s0_list);
                let audit_record = AuditReceipt {
                    cycle,
                    verdict: parsed_audit.verdict.clone(),
                    raw_verdict,
                    engine_override,
                    summary: parsed_audit.summary.clone(),
                    findings: parsed_audit.findings.clone(),
                    unroutable: routing.unroutable.clone(),
                    candidate_immutable: Some(immutable_after_audit),
                };
                self.update_run(run_id, |r| {
                    r.audits.push(audit_record.clone());
                });
                self.emit_event(
                    run_id,
                    "audit_completed",
                    serde_json::to_value(&audit_record).unwrap_or(Value::Null),
                );

                let non_empty_diff =
                    candidate.commit_sha.is_some() && !candidate.diff.trim().is_empty();
                let current_verdict = mission_verdict(&MissionVerdictInput {
                    cancelled: cancel_flag.load(Ordering::SeqCst),
                    candidate_built: true,
                    scope_ok: candidate.scope_ok,
                    tests_ran: true,
                    tests_passed: test_result.ok,
                    audit_verdict: Some(parsed_audit.verdict.clone()),
                    unroutable_count: routing.unroutable.len(),
                    candidate_immutable: immutable_after_audit,
                    non_empty_diff,
                    ..Default::default()
                });

                if current_verdict.status == "VERIFIED"
                    || parsed_audit.verdict == "BLOCK"
                    || !routing.unroutable.is_empty()
                    || !immutable_after_audit
                    || (!non_empty_diff && candidate.scope_ok)
                {
                    final_outcome =
                        Some(serde_json::to_value(&current_verdict).unwrap_or(Value::Null));
                    break;
                }

                // Needs repair: check if we have repair cycles left
                if cycle >= max_repairs {
                    final_outcome =
                        Some(serde_json::to_value(&current_verdict).unwrap_or(Value::Null));
                    break;
                }

                cycle += 1;
                let mut targets: Vec<&S0Assignment> = s0_list
                    .iter()
                    .filter(|e| {
                        routing
                            .by_agent
                            .get(&e.agent)
                            .map(|f| !f.is_empty())
                            .unwrap_or(false)
                    })
                    .collect();
                if targets.is_empty() && !test_result.ok {
                    targets = s0_list.iter().collect();
                }
                if targets.is_empty() {
                    final_outcome =
                        Some(serde_json::to_value(&current_verdict).unwrap_or(Value::Null));
                    break;
                }

                // Castor Bridge Hook (Stage 3 integration point):
                // Consulted only when tests failed, scope is clean, candidate is immutable,
                // and no prior consultation in this run was added to the prompt.
                let mut castor_guide: Option<String> = None;
                let already_guided = castor_consultations.iter().any(|c| c.added_to_prompt);
                if !test_result.ok && candidate.scope_ok && immutable_after_audit && !already_guided
                {
                    if let Some(bridge) = &self.config.castor_bridge {
                        if let Some(mut consultation) =
                            bridge.consult(run_id, cycle + 1, &test_result.output)
                        {
                            consultation.cycle = cycle + 1;
                            consultation.agents = targets.iter().map(|t| t.agent.clone()).collect();
                            castor_guide = consultation.guide.clone();
                            let event_val = consultation.to_event_value();
                            castor_consultations.push(consultation);
                            self.emit_event(run_id, "castor_consulted", event_val);
                        }
                    }
                }

                for entry in targets {
                    let wt = worktrees.get(&entry.agent).unwrap();
                    let wt_name = wt
                        .path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(&entry.id);
                    let prev_scope = scope_by_agent.get(&entry.agent);
                    if prev_scope.map(|s| !s.ok).unwrap_or(false) {
                        let _ = restore_pinned_worktree(
                            &wt.git_identity,
                            &repo_path,
                            &wt.path,
                            wt_name,
                        );
                    }
                    let task = parsed_plan.tasks_by_agent.get(&entry.agent).unwrap();
                    let agent_findings = routing
                        .by_agent
                        .get(&entry.agent)
                        .cloned()
                        .unwrap_or_default();
                    let wt_ident =
                        restore_pinned_worktree(&wt.git_identity, &repo_path, &wt.path, wt_name)
                            .map_err(|e| {
                                RunnerRefusal::new(
                                    &e.code,
                                    Some(json!({ "message": e.to_string() })),
                                )
                            })?;
                    let wt_git = create_safe_git(wt_ident).map_err(|e| {
                        RunnerRefusal::new(&e.code, Some(json!({ "message": e.to_string() })))
                    })?;
                    let _wt_diff = wt_git.run(&["diff", &base_sha]).unwrap_or_default();
                    let test_report_summary = TestReportSummary {
                        command: test_result.command.clone(),
                        exit_code: test_result.exit_code,
                        ok: test_result.ok,
                        output: test_result.output.clone(),
                        ..Default::default()
                    };
                    let prompt = repair_prompt(
                        &objective,
                        task,
                        &agent_findings,
                        Some(&test_report_summary),
                        &test_contract.command,
                        castor_guide.as_deref().unwrap_or(""),
                        &context_contents,
                    )
                    .map_err(RunnerRefusal::from_contract)?;

                    self.emit_event(
                        run_id,
                        "repair_requested",
                        json!({
                            "cycle": cycle,
                            "agent": entry.agent,
                            "task_id": entry.id,
                            "findings": agent_findings
                        }),
                    );

                    let (rep_receipt, rep_res) = self.run_implementer(
                        run_id,
                        &entry.agent,
                        &entry.id,
                        (cycle + 1) as u32,
                        &wt.path,
                        &prompt,
                        Arc::clone(&cancel_flag),
                    )?;

                    let rep_ident =
                        restore_pinned_worktree(&wt.git_identity, &repo_path, &wt.path, wt_name)
                            .ok();
                    let rep_git = rep_ident.and_then(|id| create_safe_git(id).ok());
                    let rep_scope = rep_git.and_then(|git| {
                        let mut opts = ScopeAuditOptions::new(&git, &base_sha, &entry.write_scope);
                        opts.worktree_path = Some(&wt.path);
                        audit_worktree_scope(opts).ok()
                    });

                    self.update_run(run_id, |r| {
                        r.repairs.push(RepairReceipt {
                            cycle,
                            agent: entry.agent.clone(),
                            task_id: entry.id.clone(),
                            findings: agent_findings,
                            receipt_id: rep_receipt.id.clone(),
                            ok: rep_res.ok,
                            scope: rep_scope,
                        });
                    });
                }
            }

            let mut outcome = final_outcome.unwrap_or_else(|| {
                json!({
                    "status": "FAILED",
                    "reason": "UNKNOWN"
                })
            });
            let status_str = if cancel_flag.load(Ordering::SeqCst) {
                "INTERRUPTED".to_string()
            } else {
                outcome
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("FAILED")
                    .to_string()
            };

            if let Some(obj) = outcome.as_object_mut() {
                let (candidates, tests, audits, repairs, receipts, manifest_sha) =
                    self.read_run(run_id, |r| {
                        (
                            r.candidates.clone(),
                            r.tests.clone(),
                            r.audits.clone(),
                            r.repairs.clone(),
                            r.receipts.clone(),
                            r.manifest_sha256.clone(),
                        )
                    });
                obj.insert("cycles_executed".to_string(), json!(candidates.len()));
                obj.insert("repairs_executed".to_string(), json!(repairs.len()));
                obj.insert("invocations_used".to_string(), json!(receipts.len()));
                obj.insert(
                    "candidate_commit_sha".to_string(),
                    json!(candidates.last().and_then(|c| c.commit_sha.clone())),
                );
                obj.insert("manifest_sha256".to_string(), json!(manifest_sha));
                obj.insert(
                    "diff_sha256".to_string(),
                    json!(candidates.last().and_then(|c| c.diff_sha256.clone())),
                );
                obj.insert(
                    "last_test".to_string(),
                    serde_json::to_value(tests.last()).unwrap_or(Value::Null),
                );
                obj.insert(
                    "last_audit".to_string(),
                    serde_json::to_value(audits.last()).unwrap_or(Value::Null),
                );
                obj.insert(
                    "experiment".to_string(),
                    experiment_record.unwrap_or(Value::Null),
                );
                let fc_obj = if let Some(castor_cfg) = &self.config.fiber_castor_config {
                    Some(json!({
                        "config": castor_cfg,
                        "consultations": castor_consultations,
                    }))
                } else if !castor_consultations.is_empty() {
                    Some(json!({
                        "config": null,
                        "consultations": castor_consultations,
                    }))
                } else {
                    None
                };
                if let Some(ref fc) = fc_obj {
                    obj.insert("fiber_castor".to_string(), fc.clone());
                    obj.insert("castor".to_string(), json!(castor_consultations));
                }
            }

            self.finish_mission_early(run_id, &status_str, outcome);
            Ok(())
        })();

        // Always clean up agent and candidate worktrees
        let disposable_root = repo_path.parent().unwrap_or(&repo_path);
        let worktree_root = disposable_root.join("worktrees");
        for entry in &s0_list {
            let _ = cleanup_agent_worktree(&repo_path, &worktree_root, &entry.id, &entry.agent);
        }
        if candidate_wt.is_some() {
            let _ = cleanup_worktree(&repo_path, &worktree_root, "candidate");
        }

        res
    }

    fn finish_mission_early(&self, run_id: &str, status: &str, summary: Value) {
        self.update_run(run_id, |r| {
            r.status = status.to_string();
            r.finished_at = Some(now_iso8601());
            if let Some(fc) = summary.get("fiber_castor") {
                r.fiber_castor = Some(fc.clone());
            }
            r.summary = summary.clone();
        });
        self.emit_event(
            run_id,
            "run_finished",
            json!({
                "status": status,
                "summary": summary
            }),
        );
        let _ = self.write_evidence(run_id);
    }

    // ========================================================================
    // Single-Provider Mode (`execute_single`)
    // ========================================================================

    fn execute_single(
        &self,
        run_id: &str,
        cancel_flag: Arc<AtomicBool>,
    ) -> Result<(), RunnerRefusal> {
        let (provider, objective, repo_path, base_sha, timeout_ms) = self.read_run(run_id, |r| {
            (
                r.provider.clone().unwrap_or_else(|| "claude".to_string()),
                r.objective.clone(),
                PathBuf::from(&r.repo_path),
                r.base_sha.clone(),
                r.invocation_timeout_ms,
            )
        });

        self.emit_event(
            run_id,
            "run_started",
            json!({
                "run_id": run_id,
                "provider": provider,
                "base_sha": base_sha
            }),
        );

        let task_id = "task-1".to_string();
        let model = if provider == "codex" {
            self.config.models.codex_implementer.clone()
        } else {
            self.config.models.claude_implementer.clone()
        };
        let raw_plan = json!({
            "schema": PLAN_SCHEMA,
            "objective": objective,
            "disposable_only": true,
            "tasks": [{
                "id": task_id,
                "owner": provider,
                "write_scope": ["src/**", "tests/**"],
                "depends_on": [],
                "acceptance_criteria": [format!("Complete objective: {}", objective.chars().take(200).collect::<String>())],
                "provider": {
                    "name": provider,
                    "model": model,
                    "budget": {
                        "timeout_ms": timeout_ms,
                        "context_bytes": 262_144,
                        "output_bytes": 262_144
                    }
                },
                "verification_commands": [["npm", "test"]]
            }]
        });

        let plan = validate_plan(&raw_plan).map_err(RunnerRefusal::from_contract)?;
        let computed_plan_sha = plan_hash(&plan);
        self.update_run(run_id, |r| {
            r.plan = Some(plan.clone());
            r.plan_sha = Some(computed_plan_sha.clone());
        });
        self.emit_event(
            run_id,
            "plan_created",
            json!({
                "plan_sha": computed_plan_sha,
                "plan": plan
            }),
        );

        let disposable_root = repo_path.parent().unwrap_or(&repo_path);
        let worktree_root = disposable_root.join("worktrees");
        let mut provisioned_wt: Option<ProvisionedWorktree> = None;

        struct SingleDispatcher<'a> {
            runner: &'a LiveRunner,
            run_id: &'a str,
            repo_path: &'a Path,
            disposable_root: &'a Path,
            worktree_root: &'a Path,
            base_sha: &'a str,
            provider: &'a str,
            objective: &'a str,
            cancel_flag: Arc<AtomicBool>,
            provisioned_wt: &'a mut Option<ProvisionedWorktree>,
        }

        impl<'a> TaskDispatcher for SingleDispatcher<'a> {
            fn dispatch(
                &mut self,
                request: DispatchRequest,
                journal: &mut dyn FnMut(JournalRecord) -> Result<(), SchedulerError>,
            ) -> Result<DispatchResult, DispatchError> {
                journal(JournalRecord {
                    phase: "PREPARING".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: None,
                    cleanup_status: None,
                    terminal_outcome: None,
                    verification_status: None,
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                let wt = provision_worktree(ProvisionWorktreeOptions {
                    repo: self.repo_path,
                    disposable_root: self.disposable_root,
                    worktree_root: self.worktree_root,
                    task_id: &request.task.id,
                    base_sha: self.base_sha,
                    pinned: None,
                })
                .map_err(|e| DispatchError::with_code(&e.code, e.to_string()))?;

                self.runner.emit_event(
                    self.run_id,
                    "worktree_created",
                    json!({
                        "worktree_path": wt.path.to_string_lossy(),
                        "base_sha": self.base_sha
                    }),
                );
                *self.provisioned_wt = Some(wt.clone());

                journal(JournalRecord {
                    phase: "DISPATCHING".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: Some(now_iso8601()),
                    cleanup_status: None,
                    terminal_outcome: None,
                    verification_status: None,
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                journal(JournalRecord {
                    phase: "RUNNING".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: None,
                    cleanup_status: None,
                    terminal_outcome: None,
                    verification_status: None,
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                let context_paths = self
                    .runner
                    .read_run(self.run_id, |r| r.context_file_paths.clone())
                    .unwrap_or_default();
                let context_contents = if !context_paths.is_empty() {
                    let repo_identity = repository_identity(self.repo_path)
                        .map_err(|e| DispatchError::new(e.to_string()))?;
                    let git = create_safe_git(repo_identity)
                        .map_err(|e| DispatchError::new(e.to_string()))?;
                    self.runner
                        .load_context_files(&git, self.base_sha, &context_paths)
                        .map_err(|e| DispatchError::new(e.to_string()))?
                } else {
                    Vec::new()
                };
                let context_block = format_context_files_block(&context_contents);
                let mut prompt_lines = vec![
                    format!("Objective: {}", self.objective),
                    "You are running inside an isolated git worktree.".to_string(),
                    "Allowed write scope: src/** and tests/** only.".to_string(),
                    "Do not modify package.json, README.md, .gitignore, or .orchestor-disposable."
                        .to_string(),
                    "Keep changes minimal and make sure tests pass.".to_string(),
                ];
                if let Some(block) = context_block {
                    prompt_lines.push(block);
                }
                let prompt = prompt_lines.join("\n");

                let (_receipt, proc_res) = self
                    .runner
                    .run_implementer(
                        self.run_id,
                        self.provider,
                        &request.task.id,
                        request.attempt,
                        &wt.path,
                        &prompt,
                        Arc::clone(&self.cancel_flag),
                    )
                    .map_err(|e| DispatchError::with_code(&e.code, e.message))?;

                journal(JournalRecord {
                    phase: "RESULT_RECEIVED".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: None,
                    cleanup_status: None,
                    terminal_outcome: None,
                    verification_status: None,
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                journal(JournalRecord {
                    phase: "VERIFYING".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: None,
                    cleanup_status: None,
                    terminal_outcome: None,
                    verification_status: None,
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                let wt_name = wt
                    .path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&request.task.id);
                let wt_ident =
                    restore_pinned_worktree(&wt.git_identity, self.repo_path, &wt.path, wt_name)
                        .map_err(|e| DispatchError::with_code(&e.code, e.to_string()))?;
                let wt_git = create_safe_git(wt_ident.clone())
                    .map_err(|e| DispatchError::with_code(&e.code, e.to_string()))?;
                let mut opts =
                    ScopeAuditOptions::new(&wt_git, self.base_sha, &request.task.write_scope);
                opts.worktree_path = Some(&wt.path);
                let scope_report = audit_worktree_scope(opts)
                    .map_err(|e| DispatchError::with_code(&e.code, e.to_string()))?;

                let scope_val = serde_json::to_value(&scope_report).unwrap_or(Value::Null);
                self.runner.update_run(self.run_id, |r| {
                    r.scope_reports.push(scope_val.clone());
                });
                self.runner.emit_event(
                    self.run_id,
                    "scope_checked",
                    json!({
                        "ok": scope_report.ok,
                        "changed_files": scope_report.changed_files,
                        "violations": scope_report.violations
                    }),
                );

                let pre_test_fp = self.runner.candidate_fingerprint(&wt_ident);
                let test_report =
                    self.runner
                        .run_tests(self.run_id, &wt.path, 0, Arc::clone(&self.cancel_flag));
                let post_test_fp = self.runner.candidate_fingerprint(&wt_ident);
                let immutable_during_tests = post_test_fp.head_sha == pre_test_fp.head_sha
                    && post_test_fp.status_sha256 == pre_test_fp.status_sha256;

                let verified = proc_res.ok
                    && scope_report.ok
                    && test_report.ok
                    && immutable_during_tests
                    && !scope_report.changed_files.is_empty();

                let reason = if self.cancel_flag.load(Ordering::SeqCst) {
                    "CANCELLED".to_string()
                } else if !proc_res.ok {
                    if proc_res.timed_out {
                        "PROVIDER_TIMEOUT".to_string()
                    } else {
                        "PROVIDER_FAILED".to_string()
                    }
                } else if !scope_report.ok {
                    "SCOPE_VIOLATION".to_string()
                } else if scope_report.changed_files.is_empty() {
                    "EMPTY_CANDIDATE_DIFF".to_string()
                } else if !immutable_during_tests {
                    "CANDIDATE_MUTATED_DURING_VERIFICATION".to_string()
                } else if !test_report.ok {
                    "TESTS_FAILED".to_string()
                } else {
                    "VERIFIED".to_string()
                };

                journal(JournalRecord {
                    phase: "COMPLETED".to_string(),
                    execution_id: request.execution_id.clone(),
                    dispatch_timestamp: None,
                    cleanup_status: Some("PENDING_FINALLY".to_string()),
                    terminal_outcome: Some(if verified {
                        "COMPLETED".to_string()
                    } else {
                        "BLOCKED".to_string()
                    }),
                    verification_status: Some(reason.clone()),
                    recovery_classification: None,
                })
                .map_err(|e| DispatchError::new(e.to_string()))?;

                Ok(DispatchResult {
                    execution_id: Some(request.execution_id),
                    status: if verified {
                        "COMPLETED".to_string()
                    } else {
                        "FAILED".to_string()
                    },
                    verification: Some(VerificationOutcome {
                        ok: verified,
                        reason: Some(reason),
                        state: Some("CLEAN".to_string()),
                    }),
                })
            }
        }

        let run_id_for_ckpt = run_id.to_string();
        let mut scheduler = DagScheduler::new(SchedulerOptions {
            plan: plan.clone(),
            dispatcher: SingleDispatcher {
                runner: self,
                run_id,
                repo_path: &repo_path,
                disposable_root,
                worktree_root: &worktree_root,
                base_sha: &base_sha,
                provider: &provider,
                objective: &objective,
                cancel_flag: Arc::clone(&cancel_flag),
                provisioned_wt: &mut provisioned_wt,
            },
            requires_approval: Some(Box::new(|_| false)),
            retries: 0,
            state: None,
            checkpoint: None,
            simulated: false,
        })
        .map_err(|e| RunnerRefusal::new(&e.code(), None))?;

        let _ = scheduler.approve_plan(&PlanApproval {
            status: "APPROVED".to_string(),
            plan_sha: computed_plan_sha.clone(),
        });
        let execution_id = format!("{}:{}:1", run_id_for_ckpt, task_id);
        let _ = scheduler.approve_task(
            &task_id,
            &TaskApproval {
                status: "APPROVED".to_string(),
                plan_sha: computed_plan_sha,
                task_id: task_id.clone(),
                execution_id: Some(execution_id),
                operator_authorized: Some(true),
                session_id: Some(run_id_for_ckpt),
                base_sha: Some(base_sha.clone()),
                write_scope: Some(vec!["src/**".to_string(), "tests/**".to_string()]),
            },
        );

        let sched_res = scheduler.run();
        let state = scheduler.snapshot();
        drop(scheduler);

        if provisioned_wt.is_some() {
            let _ = cleanup_worktree(&repo_path, &worktree_root, &task_id);
        }
        self.update_run(run_id, |r| {
            r.scheduler_state = Some(state.clone());
        });
        self.emit_event(
            run_id,
            "scheduler_state",
            json!({
                "status": state.status,
                "tasks": state.tasks
            }),
        );

        let task_state = state.tasks.get(&task_id);
        let verification_reason = task_state
            .and_then(|t| t.journal.as_ref())
            .and_then(|j| j.verification_status.clone())
            .unwrap_or_else(|| "UNKNOWN".to_string());

        let final_status = if cancel_flag.load(Ordering::SeqCst) {
            "INTERRUPTED"
        } else if (state.status == "COMPLETED" || state.status == "WORKFLOW_COMPLETED")
            && verification_reason == "VERIFIED"
        {
            "VERIFIED"
        } else if verification_reason == "SCOPE_VIOLATION"
            || verification_reason == "CANDIDATE_MUTATED_DURING_VERIFICATION"
        {
            "BLOCKED"
        } else {
            "FAILED"
        };

        let (receipts_last, scope_last, test_last) = self.read_run(run_id, |r| {
            (
                r.receipts.last().cloned(),
                r.scope_reports.last().cloned(),
                r.tests.last().cloned(),
            )
        });

        let summary = json!({
            "status": final_status,
            "reason": verification_reason,
            "provider_receipt": receipts_last,
            "scope": scope_last,
            "test": test_last
        });

        self.finish_mission_early(run_id, final_status, summary);
        let _ = sched_res;
        Ok(())
    }

    pub fn write_evidence(&self, run_id: &str) -> Result<PathBuf, RunnerRefusal> {
        fs::create_dir_all(&self.config.evidence_dir).map_err(|e| {
            RunnerRefusal::new(
                "EVIDENCE_WRITE_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;
        let file_path = self.config.evidence_dir.join(format!("{run_id}.json"));
        let tmp_path = self
            .config
            .evidence_dir
            .join(format!("{run_id}.json.tmp-{}", std::process::id()));

        self.update_run(run_id, |r| {
            r.evidence_file = Some(file_path.to_string_lossy().to_string());
        });

        let payload = self.read_run(run_id, |r| {
            serde_json::to_string_pretty(r).unwrap_or_default()
        });

        fs::write(&tmp_path, format!("{payload}\n")).map_err(|e| {
            RunnerRefusal::new(
                "EVIDENCE_WRITE_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;
        let _ = set_private_permissions(&tmp_path, false);
        fs::rename(&tmp_path, &file_path).map_err(|e| {
            RunnerRefusal::new(
                "EVIDENCE_WRITE_FAILED",
                Some(json!({ "message": e.to_string() })),
            )
        })?;
        let _ = set_private_permissions(&file_path, false);
        Ok(file_path)
    }
}

/// The supervisor must see the mission objective (language, product, tone);
/// the template contract alone gives it nothing to base the texts on.
fn template_supervisor_prompt(objective: &str, template: &Template) -> String {
    format!(
        "Mission objective (write every text for it, in the language it asks for): {objective}\n\n{}",
        template_prompt(template)
    )
}

const AUDIT_CONTEXT_FILE_BYTES: usize = 24 * 1024;
const AUDIT_CONTEXT_TOTAL_BYTES: usize = 48 * 1024;

/// Extra audit prompt text for repo-mode templates: the rendered content of the
/// files that carry fields (the diff excerpt only covers the first files of a
/// large candidate) plus the rule that untouched template code is expected.
fn template_audit_context(template: &Template, candidate_root: &Path) -> String {
    if !template.repo || template.campos_en.is_empty() {
        return String::new();
    }
    let base = candidate_root.join(template.salida.as_deref().unwrap_or(""));
    let mut paths: Vec<&String> = template.campos_en.iter().collect();
    paths.sort();
    let mut out = String::from(
        "\n\nThis candidate is a repository template rendered as is: every file except the ones listed below is the original template code and is expected unchanged. Only the listed files contain filled fields. Judge only those fields. If they are adequate return PASS with an empty findings array; do not list minor style remarks or limits of your own tools.",
    );
    let mut total = 0usize;
    for path in paths {
        let Ok(bytes) = fs::read(base.join(path)) else {
            continue;
        };
        let room = AUDIT_CONTEXT_FILE_BYTES.min(AUDIT_CONTEXT_TOTAL_BYTES.saturating_sub(total));
        if room == 0 {
            break;
        }
        let slice = &bytes[..bytes.len().min(room)];
        total += slice.len();
        out.push_str(&format!(
            "\n\n--- {path} (rendered{}) ---\n{}",
            if bytes.len() > room {
                ", truncated"
            } else {
                ""
            },
            String::from_utf8_lossy(slice)
        ));
    }
    out
}

/// JSON Schema for the supervisor reply: strings for scalar fields, arrays of
/// string-only objects for list fields (`{{#lista}}` blocks).
fn template_response_schema(template: &Template) -> Value {
    let properties: Map<String, Value> = template
        .fields
        .iter()
        .map(|(name, field)| {
            let schema = match &field.item {
                Some(item) => {
                    let props: Map<String, Value> = item
                        .iter()
                        .map(|(key, f)| {
                            (key.clone(), json!({ "type": "string", "maxLength": f.max }))
                        })
                        .collect();
                    json!({
                        "type": "array",
                        "maxItems": field.max_items,
                        "items": {
                            "type": "object",
                            "properties": props,
                            "required": item.keys().collect::<Vec<_>>(),
                            "additionalProperties": false
                        }
                    })
                }
                None => json!({ "type": "string", "maxLength": field.max }),
            };
            (name.clone(), schema)
        })
        .collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": template.fields.keys().collect::<Vec<_>>(),
        "additionalProperties": false
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::thread;
    use std::time::{Duration, Instant};

    fn write_executable(path: &Path, content: &str) {
        fs::write(path, content).expect("write script");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod +x");
    }

    fn setup_fake_providers(scripts_dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
        let claude_path = scripts_dir.join("fake_claude.sh");
        let codex_path = scripts_dir.join("fake_codex.sh");
        let agy_path = scripts_dir.join("fake_agy.sh");

        let claude_script = r#"#!/bin/sh
ALL_ARGS="$*"
if echo "$ALL_ARGS" | grep -q "Template fields"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"titulo\":\"<x>\"}"}'
elif echo "$ALL_ARGS" | grep -q -i "Supervisor"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"assignments\":[{\"assignment_id\":\"task-sum\",\"instructions\":\"Implement sum in src/sum.js and test in tests/sum.test.js\"}],\"integration_notes\":\"Keep scope clean\"}"}'
elif echo "$ALL_ARGS" | grep -q -i "audit"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}'
else
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{}"}'
fi
exit 0
"#;

        let codex_script = r#"#!/bin/sh
SCENARIO="${FAKE_CODEX_SCENARIO:-verified}"

if [ "$SCENARIO" = "fail" ]; then
    echo "simulated provider crash" >&2
    exit 1
fi

if [ "$SCENARIO" = "timeout" ]; then
    sleep 10
    exit 0
fi

if [ "$SCENARIO" = "empty_diff" ]; then
    echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"No changes made"}}'
    echo '{"type":"turn.completed"}'
    exit 0
fi

mkdir -p src tests

if [ "$SCENARIO" = "tests_failed" ]; then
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

cat <<'EOF' > tests/sum.test.js
import test from 'node:test';
import assert from 'node:assert/strict';
import { sum } from '../src/sum.js';

test('sum adds numbers correctly', () => {
  assert.equal(sum(2, 3), 5);
});
EOF

if [ "$SCENARIO" = "scope_violation" ]; then
    echo "unauthorized content" > unauthorized_root_file.txt
fi

if [ "$SCENARIO" = "cancel_during_run" ]; then
    if [ -n "$FAKE_READY_FILE" ]; then
        echo "ready" > "$FAKE_READY_FILE"
    fi
    sleep 10
    exit 0
fi

echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Done"}}'
echo '{"type":"turn.completed"}'
exit 0
"#;

        let agy_script = r#"#!/bin/sh
echo '{"type":"init","session_id":"agy-test"}'
echo '{"type":"result","status":"SUCCESS"}'
exit 0
"#;

        write_executable(&claude_path, claude_script);
        write_executable(&codex_path, codex_script);
        write_executable(&agy_path, agy_script);
        (claude_path, codex_path, agy_path)
    }

    fn build_test_runner(
        root: &Path,
        extra_env: BTreeMap<String, String>,
        provider_timeouts: ProviderTimeoutConfig,
        sandbox_override: Option<PathBuf>,
    ) -> (LiveProjects, ProjectEntry, Arc<LiveRunner>) {
        let data_dir = root.join("data");
        let evidence_dir = root.join("evidence");
        let scripts_dir = root.join("scripts");
        fs::create_dir_all(&scripts_dir).expect("create scripts dir");

        let (claude, codex, agy) = setup_fake_providers(&scripts_dir);
        let node_bin = resolve_executable("node", None, &[])
            .path
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/opt/local/bin/node"));

        let mut config = LiveRunnerConfig {
            evidence_dir,
            claude_path: Some(claude),
            codex_path: Some(codex),
            agy_path: Some(agy),
            node_binary: node_bin,
            kill_grace_ms: 100,
            termination_confirm_ms: 200,
            pipe_drain_timeout_ms: 200,
            provider_timeouts,
            extra_env,
            ..Default::default()
        };
        if let Some(sb) = sandbox_override {
            config.sandbox_exec_path = sb;
        }

        let projects = LiveProjects::new(&data_dir).expect("create LiveProjects");
        let project = projects.create("runner-unit-proj").expect("create project");
        let runner = Arc::new(LiveRunner::new(config).expect("create LiveRunner"));
        (projects, project, runner)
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

    fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = zip.len() as u32;
            zip.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
            zip.extend(crc32(data).to_le_bytes());
            zip.extend((data.len() as u32).to_le_bytes());
            zip.extend((data.len() as u32).to_le_bytes());
            zip.extend((name.len() as u16).to_le_bytes());
            zip.extend(0u16.to_le_bytes());
            zip.extend(name.as_bytes());
            zip.extend(*data);
            central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
            central.extend(crc32(data).to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0; 8]);
            central.extend(0u32.to_le_bytes());
            central.extend(offset.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let offset = zip.len() as u32;
        zip.extend(&central);
        zip.extend(b"PK\x05\x06\0\0\0\0");
        zip.extend((entries.len() as u16).to_le_bytes());
        zip.extend((entries.len() as u16).to_le_bytes());
        zip.extend((central.len() as u32).to_le_bytes());
        zip.extend(offset.to_le_bytes());
        zip.extend(0u16.to_le_bytes());
        zip
    }

    fn commit_template(project: &ProjectEntry) -> String {
        commit_template_zip(
            project,
            stored_zip(&[
                ("index.html", b"<html><body><p>{{titulo}}</p></body></html>"),
                (
                    "plantilla.json",
                    br#"{"version":1,"campos":{"titulo":{"max":5}}}"#,
                ),
                ("LICENSE-ATRIBUCION.md", b"MIT attribution"),
            ]),
        )
    }

    fn commit_template_zip(project: &ProjectEntry, zip: Vec<u8>) -> String {
        let path = project.repo_path.join("docs/plantilla/demo.zip");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, zip).unwrap();
        let git = create_safe_git(repository_identity(&project.repo_path).unwrap()).unwrap();
        git.run(&["add", "docs/plantilla/demo.zip"]).unwrap();
        let mut config = BTreeMap::new();
        config.insert("user.name".to_string(), "Test".to_string());
        config.insert("user.email".to_string(), "test@example.invalid".to_string());
        git.run_with_options(
            &["commit", "-m", "Add template"],
            &GitRunOptions {
                config,
                ..Default::default()
            },
        )
        .unwrap();
        git.run(&["rev-parse", "HEAD"]).unwrap().trim().to_string()
    }

    #[test]
    fn single_happy_path_reaches_verified() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            BTreeMap::new(),
            ProviderTimeoutConfig::default(),
            None,
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some(
                        "Implement sum in src/sum.js and pass node --test.".to_string(),
                    ),
                    ..Default::default()
                },
            )
            .expect("single run should succeed");

        assert_eq!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("VERIFIED")
        );
        assert_eq!(evidence.receipts.len(), 1);
        assert!(evidence.receipts[0].ok);
        assert_eq!(evidence.tests.len(), 1);
        assert!(evidence.tests[0].ok);
    }

    #[test]
    fn single_provider_failure_records_provider_failed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut extra_env = BTreeMap::new();
        extra_env.insert("FAKE_CODEX_SCENARIO".to_string(), "fail".to_string());

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some("Trigger provider non-zero exit failure.".to_string()),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on provider failure");

        assert_eq!(evidence.status, "FAILED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("PROVIDER_FAILED")
        );
        assert_eq!(evidence.receipts.len(), 1);
        assert!(!evidence.receipts[0].ok);
        assert_eq!(evidence.receipts[0].exit_code, Some(1));
    }

    #[test]
    fn single_provider_timeout_records_provider_timeout() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut extra_env = BTreeMap::new();
        extra_env.insert("FAKE_CODEX_SCENARIO".to_string(), "timeout".to_string());

        let timeouts = ProviderTimeoutConfig {
            implementer_ms: Some(250),
            ..Default::default()
        };
        let (projects, project, runner) = build_test_runner(tmp.path(), extra_env, timeouts, None);

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some("Trigger strict provider timeout handling.".to_string()),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on provider timeout");

        assert_eq!(evidence.status, "FAILED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("PROVIDER_TIMEOUT")
        );
        assert_eq!(evidence.receipts.len(), 1);
        assert!(evidence.receipts[0].timed_out);
        assert!(!evidence.receipts[0].ok);
    }

    #[test]
    fn single_scope_violation_blocks_run() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut extra_env = BTreeMap::new();
        extra_env.insert(
            "FAKE_CODEX_SCENARIO".to_string(),
            "scope_violation".to_string(),
        );

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some("Detect out-of-scope file modification.".to_string()),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on scope violation");

        assert_eq!(evidence.status, "BLOCKED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("SCOPE_VIOLATION")
        );
        assert_eq!(
            evidence
                .scope_reports
                .first()
                .and_then(|r| r.get("ok"))
                .and_then(Value::as_bool),
            Some(false)
        );
    }

    #[test]
    fn single_empty_candidate_diff_fails() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut extra_env = BTreeMap::new();
        extra_env.insert("FAKE_CODEX_SCENARIO".to_string(), "empty_diff".to_string());

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some(
                        "Reject empty candidate diff when nothing changed.".to_string(),
                    ),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on empty diff");

        assert_eq!(evidence.status, "FAILED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("EMPTY_CANDIDATE_DIFF")
        );
    }

    #[test]
    fn single_candidate_mutated_during_verification_blocks_run() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mutating_sandbox = tmp.path().join("mutating_sandbox_exec.sh");
        // Delegates to /usr/bin/sandbox-exec, but when running the test suite (--test),
        // mutates the worktree on the host so pre_test_fp != post_test_fp.
        let wrapper_script = r#"#!/bin/sh
/usr/bin/sandbox-exec "$@"
STATUS=$?
case "$*" in
    *--test*)
        echo "// mutated during verification" > src/mutated_during_verify.js
        ;;
esac
exit $STATUS
"#;
        write_executable(&mutating_sandbox, wrapper_script);

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            BTreeMap::new(),
            ProviderTimeoutConfig::default(),
            Some(mutating_sandbox),
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some(
                        "Block candidate when worktree mutates during verification.".to_string(),
                    ),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on candidate mutation");

        assert_eq!(evidence.status, "BLOCKED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("CANDIDATE_MUTATED_DURING_VERIFICATION")
        );
    }

    #[test]
    fn single_failing_tests_records_tests_failed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let mut extra_env = BTreeMap::new();
        extra_env.insert(
            "FAKE_CODEX_SCENARIO".to_string(),
            "tests_failed".to_string(),
        );

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some("Fail verification when unit tests fail.".to_string()),
                    ..Default::default()
                },
            )
            .expect("run returns evidence on failing tests");

        assert_eq!(evidence.status, "FAILED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("TESTS_FAILED")
        );
        assert_eq!(evidence.tests.len(), 1);
        assert!(!evidence.tests[0].ok);
    }

    #[test]
    fn single_cancellation_during_run_is_interrupted_and_never_verified() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ready_file = tmp.path().join("provider_ready");
        let mut extra_env = BTreeMap::new();
        extra_env.insert(
            "FAKE_CODEX_SCENARIO".to_string(),
            "cancel_during_run".to_string(),
        );
        extra_env.insert(
            "FAKE_READY_FILE".to_string(),
            ready_file.to_string_lossy().to_string(),
        );

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let runner_for_cancel = Arc::clone(&runner);
        let ready_for_cancel = ready_file.clone();
        let cancel_thread = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if ready_for_cancel.exists() {
                    if let Some(active) = runner_for_cancel
                        .list()
                        .into_iter()
                        .find(|r| r.status == "RUNNING")
                    {
                        let _ = runner_for_cancel.cancel(&active.id);
                        return;
                    }
                }
                thread::sleep(Duration::from_millis(20));
            }
            panic!("provider did not become ready in time for cancellation");
        });

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("single".to_string()),
                    project_id: Some(project.id),
                    provider: Some("codex".to_string()),
                    objective: Some(
                        "Cancel active run mid-flight and ensure INTERRUPTED status.".to_string(),
                    ),
                    ..Default::default()
                },
            )
            .expect("cancelled run returns evidence");

        cancel_thread.join().expect("cancel thread");

        assert_eq!(evidence.status, "INTERRUPTED");
        assert_ne!(evidence.status, "VERIFIED");
        assert_eq!(
            evidence.summary.get("reason").and_then(Value::as_str),
            Some("CANCELLED")
        );
        assert_eq!(evidence.receipts.len(), 1);
        assert!(evidence.receipts[0].cancelled);
    }

    #[test]
    fn mission_cancellation_during_run_is_interrupted_and_never_verified() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ready_file = tmp.path().join("mission_provider_ready");
        let mut extra_env = BTreeMap::new();
        extra_env.insert(
            "FAKE_CODEX_SCENARIO".to_string(),
            "cancel_during_run".to_string(),
        );
        extra_env.insert(
            "FAKE_READY_FILE".to_string(),
            ready_file.to_string_lossy().to_string(),
        );

        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            extra_env,
            ProviderTimeoutConfig::default(),
            None,
        );

        let runner_for_cancel = Arc::clone(&runner);
        let ready_for_cancel = ready_file.clone();
        let cancel_thread = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            while Instant::now() < deadline {
                if ready_for_cancel.exists() {
                    if let Some(active) = runner_for_cancel
                        .list()
                        .into_iter()
                        .find(|r| r.status == "RUNNING")
                    {
                        let _ = runner_for_cancel.cancel(&active.id);
                        return;
                    }
                }
                thread::sleep(Duration::from_millis(20));
            }
            panic!("mission implementer did not become ready in time for cancellation");
        });

        let manifest = json!({
            "schema": "orchestor.e2e-manifest/v1",
            "name": "Mission Cancel Test",
            "mode": "mission",
            "objective": "Cancel mission during implementer run and verify INTERRUPTED.",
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
                "max_repairs": 1,
                "timeout_per_invocation_ms": 60000
            }
        });

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("mission".to_string()),
                    project_id: Some(project.id),
                    manifest: Some(manifest),
                    ..Default::default()
                },
            )
            .expect("cancelled mission returns evidence");

        cancel_thread.join().expect("cancel thread");

        assert_eq!(evidence.status, "INTERRUPTED");
        assert_ne!(evidence.status, "VERIFIED");
    }

    #[test]
    fn template_mission_renders_in_candidate_with_fake_providers() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let provider_sandbox = tmp.path().join("provider_sandbox.sh");
        write_executable(
            &provider_sandbox,
            r#"#!/bin/sh
case "$*" in
    *fake_claude.sh*)
        shift 2
        exec "$@"
        ;;
esac
exec /usr/bin/sandbox-exec "$@"
"#,
        );
        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            BTreeMap::new(),
            ProviderTimeoutConfig::default(),
            Some(provider_sandbox),
        );
        let base = commit_template(&project);
        let legacy_template = load_template_zip(
            &fs::read(project.repo_path.join("docs/plantilla/demo.zip")).unwrap(),
        )
        .expect("legacy template should load");
        render_template(&legacy_template, &json!({ "titulo": "x" }))
            .expect("legacy template should render");
        let manifest = json!({
            "schema": "orchestor.e2e-manifest/v1",
            "name": "Template render test",
            "mode": "mission",
            "objective": "Render a safe dashboard template into the candidate output.",
            "project": {
                "id": project.id,
                "repo": project.repo_path.to_string_lossy().to_string(),
                "base_commit": base,
                "test_command": "npm test (node --test)"
            },
            "implementers": ["codex"],
            "assignments": [{
                "id": "task-template",
                "agent": "codex",
                "write_scope": ["src/output.html"]
            }],
            "authorized_files": ["src/output.html"],
            "template": { "path": "plantilla/demo.zip", "output": "src/output.html" },
            "budget": {
                "max_provider_invocations": 3,
                "max_repairs": 0,
                "timeout_per_invocation_ms": 60000
            }
        });

        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("mission".to_string()),
                    project_id: Some(project.id),
                    manifest: Some(manifest),
                    ..Default::default()
                },
            )
            .expect("template mission should complete");

        assert_eq!(
            evidence.status, "VERIFIED",
            "{:?} {:?}",
            evidence.summary, evidence.tests
        );
        assert_eq!(evidence.receipts.len(), 2);
        assert_eq!(
            evidence.candidates[0].files,
            vec!["src/output.html", "src/LICENSE-ATRIBUCION.md"]
        );
        assert!(evidence.candidates[0].diff.contains("&lt;x&gt;"));
    }

    #[test]
    fn template_repo_mode_mission_renders_many_files_with_fake_providers() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let provider_sandbox = tmp.path().join("provider_sandbox.sh");
        write_executable(
            &provider_sandbox,
            r#"#!/bin/sh
case "$*" in
    *fake_claude.sh*)
        shift 2
        exec "$@"
        ;;
esac
exec /usr/bin/sandbox-exec "$@"
"#,
        );
        let (projects, project, runner) = build_test_runner(
            tmp.path(),
            BTreeMap::new(),
            ProviderTimeoutConfig::default(),
            Some(provider_sandbox),
        );
        let names: Vec<String> = (0..300).map(|i| format!("src/c{i}.tsx")).collect();
        let bodies: Vec<String> = (0..300)
            .map(|i| format!("export const C{i} = () => <div style={{{{ a: {i} }}}} />;\n"))
            .collect();
        let mut entries: Vec<(&str, &[u8])> = vec![
            ("src/app.ts", b"export const t = \"{{titulo}}\";\n"),
            (
                "plantilla.json",
                br#"{"version":1,"nombre":"repo","modo":"repo","campos_en":["src/app.ts"],"campos":{"titulo":{"max":5}}}"#,
            ),
            ("LICENSE-ATRIBUCION.md", b"MIT attribution"),
            (".gitignore", b"node_modules\n"),
        ];
        for (n, b) in names.iter().zip(&bodies) {
            entries.push((n.as_str(), b.as_bytes()));
        }
        let base = commit_template_zip(&project, stored_zip(&entries));
        let manifest = json!({
            "schema": "orchestor.e2e-manifest/v1",
            "name": "Template repo mode test",
            "mode": "mission",
            "objective": "Render a repo template into the candidate.",
            "project": {
                "id": project.id,
                "repo": project.repo_path.to_string_lossy().to_string(),
                "base_commit": base,
                "test_command": "npm test (node --test)"
            },
            "implementers": ["codex"],
            "assignments": [{
                "id": "task-template",
                "agent": "codex",
                "write_scope": ["src/app.ts"]
            }],
            "authorized_files": ["src/app.ts"],
            "template": { "path": "plantilla/demo.zip", "output": "src/app.ts" },
            "budget": {
                "max_provider_invocations": 3,
                "max_repairs": 0,
                "timeout_per_invocation_ms": 60000
            }
        });
        let evidence = runner
            .start(
                &projects,
                StartRunInput {
                    mode: Some("mission".to_string()),
                    project_id: Some(project.id),
                    manifest: Some(manifest),
                    ..Default::default()
                },
            )
            .expect("repo template mission should complete");
        assert_eq!(
            evidence.status, "VERIFIED",
            "{:?} {:?}",
            evidence.summary, evidence.tests
        );
        assert!(
            evidence.candidates[0].files.len() >= 302,
            "{:?}",
            evidence.candidates[0].files.len()
        );
        assert!(
            evidence.candidates[0].diff.contains("&lt;x&gt;")
                || evidence.candidates[0].diff.contains("<x>")
        );
    }

    #[test]
    fn template_schema_uses_arrays_for_list_fields() {
        let template = load_template_zip(&stored_zip(&[
            ("index.html", b"<ul>{{#items}}<li>{{nombre}}</li>{{/items}}</ul>{{x}}"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"x":{"max":7},"items":{"tipo":"lista","max_items":3,"item":{"nombre":{"max":9}}}}}"#,
            ),
        ]))
        .unwrap();
        let schema = template_response_schema(&template);
        assert_eq!(schema["properties"]["x"]["type"], "string");
        assert_eq!(schema["properties"]["items"]["type"], "array");
        assert_eq!(schema["properties"]["items"]["maxItems"], 3);
        assert_eq!(
            schema["properties"]["items"]["items"]["properties"]["nombre"]["maxLength"],
            9
        );
    }

    #[test]
    fn template_audit_context_includes_rendered_field_files() {
        let template = load_template_zip(&stored_zip(&[
            ("src/a.ts", b"export const t = \"{{x}}\";\n"),
            ("src/big.tsx", b"opaque"),
            ("LICENSE", b"MIT"),
            (
                "plantilla.json",
                br#"{"version":1,"modo":"repo","campos_en":["src/a.ts"],"campos":{"x":{"max":9}}}"#,
            ),
        ]))
        .unwrap();
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("src")).unwrap();
        fs::write(tmp.path().join("src/a.ts"), "export const t = \"hola\";\n").unwrap();
        let text = template_audit_context(&template, tmp.path());
        assert!(text.contains("--- src/a.ts (rendered) ---"));
        assert!(text.contains("export const t = \"hola\";"));
        assert!(!text.contains("opaque"));
        assert!(text.contains("empty findings"));
    }

    #[test]
    fn template_supervisor_prompt_includes_objective_and_fields() {
        let template = load_template_zip(&stored_zip(&[
            ("index.html", b"<p>{{x}}</p>"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"x":{"max":7,"descripcion":"d"}}}"#,
            ),
        ]))
        .unwrap();
        let prompt = template_supervisor_prompt("Tienda de cafe en espanol", &template);
        assert!(prompt.contains("Tienda de cafe en espanol"));
        assert!(prompt.contains("Template fields"));
    }
}
