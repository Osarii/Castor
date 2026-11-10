use crate::contracts::{plan_hash, validate_plan, validate_plan_struct, ContractError, Plan, PlanTask};
use crate::dag::validate_dag;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use thiserror::Error;

pub const SCHEDULER_SCHEMA: &str = "orchestor.scheduler/v1";

const TERMINAL_STATUSES: &[&str] = &["COMPLETED", "BLOCKED", "ESCALATED", "BLOCKED_RECOVERY"];
const UNCERTAIN_STATUSES: &[&str] = &["DISPATCHED", "RUNNING", "VERIFYING"];
const JOURNAL_PHASES: &[&str] = &[
    "AUTHORIZED",
    "PREPARING",
    "DISPATCHING",
    "RUNNING",
    "RESULT_RECEIVED",
    "VERIFYING",
    "COMPLETED",
];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchedulerError {
    #[error("{0}")]
    Contract(#[from] ContractError),
    #[error("ORCH_M0D_{0}")]
    Scheduler(String),
    #[error("SCHEDULER_CHECKPOINT_FAILED")]
    CheckpointFailed(String),
}

impl SchedulerError {
    pub fn code(&self) -> String {
        match self {
            Self::Contract(e) => e.code.clone(),
            Self::Scheduler(c) => format!("ORCH_M0D_{c}"),
            Self::CheckpointFailed(_) => "SCHEDULER_CHECKPOINT_FAILED".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanApproval {
    pub status: String,
    pub plan_sha: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskApproval {
    pub status: String,
    pub plan_sha: String,
    pub task_id: String,
    pub execution_id: Option<String>,
    #[serde(default)]
    pub operator_authorized: Option<bool>,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub base_sha: Option<String>,
    #[serde(default)]
    pub write_scope: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalRecord {
    pub phase: String,
    pub execution_id: String,
    #[serde(default)]
    pub dispatch_timestamp: Option<String>,
    #[serde(default)]
    pub cleanup_status: Option<String>,
    #[serde(default)]
    pub terminal_outcome: Option<String>,
    #[serde(default)]
    pub verification_status: Option<String>,
    #[serde(default)]
    pub recovery_classification: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRuntimeState {
    pub status: String,
    pub attempts: u32,
    pub execution_id: Option<String>,
    pub approval: Option<TaskApproval>,
    #[serde(default)]
    pub journal: Option<JournalRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerEvent {
    pub sequence: u64,
    pub kind: String,
    pub task_id: Option<String>,
    pub execution_id: Option<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerState {
    pub schema: String,
    pub plan_sha: String,
    pub status: String,
    pub sequence: u64,
    pub events: Vec<SchedulerEvent>,
    pub tasks: BTreeMap<String, TaskRuntimeState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationOutcome {
    pub ok: bool,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispatchResult {
    #[serde(default)]
    pub execution_id: Option<String>,
    pub status: String,
    #[serde(default)]
    pub verification: Option<VerificationOutcome>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchError {
    pub code: Option<String>,
    pub message: String,
}

impl DispatchError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            code: None,
            message: message.into(),
        }
    }

    pub fn with_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: Some(code.into()),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DispatchRequest {
    pub task: PlanTask,
    pub execution_id: String,
    pub attempt: u32,
    pub approval: Option<TaskApproval>,
}

pub trait TaskDispatcher {
    fn dispatch(
        &mut self,
        request: DispatchRequest,
        journal: &mut dyn FnMut(JournalRecord) -> Result<(), SchedulerError>,
    ) -> Result<DispatchResult, DispatchError>;
}

pub type ApprovalPolicy = Box<dyn Fn(&PlanTask) -> bool + Send>;
pub type CheckpointHook = Box<dyn FnMut(SchedulerState) -> Result<(), String> + Send>;

pub struct SchedulerOptions<D> {
    pub plan: Plan,
    pub dispatcher: D,
    pub requires_approval: Option<ApprovalPolicy>,
    pub retries: u32,
    pub state: Option<SchedulerState>,
    pub checkpoint: Option<CheckpointHook>,
    pub simulated: bool,
}

impl<D> SchedulerOptions<D> {
    pub fn new(plan: Plan, dispatcher: D) -> Self {
        Self {
            plan,
            dispatcher,
            requires_approval: None,
            retries: 0,
            state: None,
            checkpoint: None,
            simulated: false,
        }
    }
}

pub fn approved_execution_identity(execution_id: &str, task_id: &str, attempt: u32) -> bool {
    let parts: Vec<&str> = execution_id.split(':').collect();
    if parts.len() != 3 {
        return false;
    }
    let valid_session = !parts[0].is_empty()
        && parts[0]
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    valid_session && parts[1] == task_id && parts[2] == attempt.to_string()
}

/// Deterministic in-memory DAG scheduler (port of `src/m0-dag-scheduler.mjs`).
pub struct DagScheduler<D> {
    plan: Plan,
    pub dispatcher: D,
    requires_approval: ApprovalPolicy,
    retries: u32,
    checkpoint: CheckpointHook,
    simulated: bool,
    state: SchedulerState,
}

impl<D: TaskDispatcher> DagScheduler<D> {
    pub fn new(options: SchedulerOptions<D>) -> Result<Self, SchedulerError> {
        let plan = validate_plan_struct(&options.plan)?;
        validate_dag(&plan)?;
        if options.retries > 10 {
            return Err(SchedulerError::Scheduler("OPTIONS".to_string()));
        }
        let plan_sha = plan_hash(&plan);
        let initial_state = options
            .state
            .unwrap_or_else(|| Self::build_initial_state(&plan, &plan_sha));
        if initial_state.plan_sha != plan_sha {
            return Err(SchedulerError::Scheduler("STATE_PLAN_MISMATCH".to_string()));
        }

        let mut scheduler = Self {
            plan,
            dispatcher: options.dispatcher,
            requires_approval: options
                .requires_approval
                .unwrap_or_else(|| Box::new(|_| false)),
            retries: options.retries,
            checkpoint: options.checkpoint.unwrap_or_else(|| Box::new(|_| Ok(()))),
            simulated: options.simulated,
            state: initial_state,
        };
        scheduler.recover_uncertain_work()?;
        Ok(scheduler)
    }

    pub fn from_json(
        plan_value: &Value,
        dispatcher: D,
    ) -> Result<Self, SchedulerError> {
        let plan = validate_plan(plan_value)?;
        Self::new(SchedulerOptions::new(plan, dispatcher))
    }

    fn build_initial_state(plan: &Plan, plan_sha: &str) -> SchedulerState {
        let mut tasks = BTreeMap::new();
        for task in &plan.tasks {
            tasks.insert(
                task.id.clone(),
                TaskRuntimeState {
                    status: "PENDING".to_string(),
                    attempts: 0,
                    execution_id: None,
                    approval: None,
                    journal: None,
                },
            );
        }
        SchedulerState {
            schema: SCHEDULER_SCHEMA.to_string(),
            plan_sha: plan_sha.to_string(),
            status: "PLAN_PENDING".to_string(),
            sequence: 0,
            events: Vec::new(),
            tasks,
        }
    }

    pub fn snapshot(&self) -> SchedulerState {
        self.state.clone()
    }

    fn call_checkpoint(&mut self) -> Result<(), SchedulerError> {
        let snap = self.snapshot();
        (self.checkpoint)(snap).map_err(SchedulerError::CheckpointFailed)
    }

    fn event(
        &mut self,
        kind: &str,
        task_id: Option<&str>,
        payload: Value,
    ) -> Result<SchedulerEvent, SchedulerError> {
        self.state.sequence += 1;
        let execution_id = task_id
            .and_then(|id| self.state.tasks.get(id))
            .and_then(|t| t.execution_id.clone());
        let record = SchedulerEvent {
            sequence: self.state.sequence,
            kind: kind.to_string(),
            task_id: task_id.map(ToString::to_string),
            execution_id,
            payload,
        };
        self.state.events.push(record.clone());
        if self.state.events.len() > 128 {
            let excess = self.state.events.len() - 128;
            self.state.events.drain(0..excess);
        }
        self.call_checkpoint()?;
        Ok(record)
    }

    pub fn approve_plan(&mut self, approval: &PlanApproval) -> Result<SchedulerState, SchedulerError> {
        if self.state.status != "PLAN_PENDING"
            || approval.status != "APPROVED"
            || approval.plan_sha != self.state.plan_sha
        {
            return Err(SchedulerError::Scheduler("STALE_APPROVAL".to_string()));
        }
        self.state.status = "PLAN_APPROVED".to_string();
        self.call_checkpoint()?;
        Ok(self.snapshot())
    }

    pub fn approve_task(
        &mut self,
        task_id: &str,
        approval: &TaskApproval,
    ) -> Result<SchedulerState, SchedulerError> {
        let task = self.find_task(task_id)?;
        let current = self
            .state
            .tasks
            .get(task_id)
            .ok_or_else(|| SchedulerError::Scheduler("TASK_UNKNOWN".to_string()))?;
        let expected_attempt = current.attempts + 1;
        let exec_id_ok = approval
            .execution_id
            .as_deref()
            .map(|eid| approved_execution_identity(eid, &task.id, expected_attempt))
            .unwrap_or(false);
        if current.status != "AWAITING_APPROVAL"
            || approval.status != "APPROVED"
            || approval.plan_sha != self.state.plan_sha
            || approval.task_id != task.id
            || !exec_id_ok
        {
            return Err(SchedulerError::Scheduler("STALE_APPROVAL".to_string()));
        }
        if let Some(current_mut) = self.state.tasks.get_mut(task_id) {
            current_mut.approval = Some(approval.clone());
            current_mut.status = "PENDING".to_string();
        }
        if self.state.status == "BLOCKED" {
            self.state.status = "PLAN_APPROVED".to_string();
        }
        self.call_checkpoint()?;
        Ok(self.snapshot())
    }

    pub fn run(&mut self) -> Result<SchedulerState, SchedulerError> {
        if self.state.status == "PLAN_PENDING" {
            return Err(SchedulerError::Scheduler(
                "PLAN_APPROVAL_REQUIRED".to_string(),
            ));
        }
        if self.state.status == "WORKFLOW_COMPLETED"
            || self.state.status == "WORKFLOW_SIMULATION_COMPLETED"
        {
            return Ok(self.snapshot());
        }
        if self
            .state
            .tasks
            .values()
            .any(|task| task.status == "BLOCKED_RECOVERY")
        {
            self.state.status = "BLOCKED".to_string();
            self.call_checkpoint()?;
            return Ok(self.snapshot());
        }

        self.state.status = "PLAN_APPROVED".to_string();
        self.call_checkpoint()?;

        loop {
            let Some(task) = self.next_ready_task() else {
                break;
            };
            let has_approval = self
                .state
                .tasks
                .get(&task.id)
                .and_then(|t| t.approval.as_ref())
                .is_some();
            if (self.requires_approval)(&task) && !has_approval {
                if let Some(t) = self.state.tasks.get_mut(&task.id) {
                    t.status = "AWAITING_APPROVAL".to_string();
                }
                self.event(
                    "TASK_BLOCKED",
                    Some(&task.id),
                    json!({ "reason": "HUMAN_APPROVAL_REQUIRED" }),
                )?;
                continue;
            }
            self.dispatch_task(&task)?;
        }

        let all_completed = self
            .state
            .tasks
            .values()
            .all(|task| task.status == "COMPLETED");
        let any_blocked_or_waiting = self.state.tasks.values().any(|task| {
            TERMINAL_STATUSES.contains(&task.status.as_str())
                || task.status == "AWAITING_APPROVAL"
        });

        if all_completed {
            let done_kind = if self.simulated {
                "WORKFLOW_SIMULATION_COMPLETED"
            } else {
                "WORKFLOW_COMPLETED"
            };
            self.state.status = done_kind.to_string();
            let last_task_id = self.plan.tasks.last().map(|t| t.id.clone());
            self.event(done_kind, last_task_id.as_deref(), json!({}))?;
        } else if any_blocked_or_waiting {
            self.state.status = "BLOCKED".to_string();
            self.call_checkpoint()?;
        }

        Ok(self.snapshot())
    }

    pub fn next_ready_task(&self) -> Option<PlanTask> {
        self.plan
            .tasks
            .iter()
            .find(|task| {
                self.state
                    .tasks
                    .get(&task.id)
                    .map(|t| t.status == "PENDING")
                    .unwrap_or(false)
                    && task.depends_on.iter().all(|dep_id| {
                        self.state
                            .tasks
                            .get(dep_id)
                            .map(|t| t.status == "COMPLETED")
                            .unwrap_or(false)
                    })
            })
            .cloned()
    }

    fn dispatch_task(&mut self, task: &PlanTask) -> Result<(), SchedulerError> {
        let (execution_id, attempt, approval_clone) = {
            let current = self
                .state
                .tasks
                .get_mut(&task.id)
                .ok_or_else(|| SchedulerError::Scheduler("TASK_UNKNOWN".to_string()))?;
            current.attempts += 1;
            let eid = current
                .approval
                .as_ref()
                .and_then(|a| a.execution_id.clone())
                .unwrap_or_else(|| format!("{}:{}", task.id, current.attempts));
            current.execution_id = Some(eid.clone());
            current.status = "READY".to_string();
            (eid, current.attempts, current.approval.clone())
        };
        self.event("TASK_READY", Some(&task.id), json!({}))?;

        if let Some(current) = self.state.tasks.get_mut(&task.id) {
            current.status = "DISPATCHED".to_string();
        }
        self.event("TASK_DISPATCHED", Some(&task.id), json!({}))?;

        if let Some(current) = self.state.tasks.get_mut(&task.id) {
            current.status = "RUNNING".to_string();
        }
        self.event("TASK_RUNNING", Some(&task.id), json!({}))?;

        let req = DispatchRequest {
            task: task.clone(),
            execution_id: execution_id.clone(),
            attempt,
            approval: approval_clone,
        };

        let mut pending_journal_entries: Vec<JournalRecord> = Vec::new();
        let mut journal_err: Option<SchedulerError> = None;

        // First validate journal updates live against current task state while dispatching
        let current_exec_id = execution_id.clone();
        let mut initial_journal = self
            .state
            .tasks
            .get(&task.id)
            .and_then(|t| t.journal.clone());

        let dispatch_outcome = self.dispatcher.dispatch(req, &mut |record| {
            if !JOURNAL_PHASES.contains(&record.phase.as_str())
                || record.execution_id != current_exec_id
            {
                let err = SchedulerError::Scheduler("JOURNAL_INVALID".to_string());
                journal_err = Some(err.clone());
                return Err(err);
            }
            if initial_journal
                .as_ref()
                .map(|j| j.phase == "COMPLETED")
                .unwrap_or(false)
            {
                let err = SchedulerError::Scheduler("JOURNAL_TERMINAL".to_string());
                journal_err = Some(err.clone());
                return Err(err);
            }
            let merged = JournalRecord {
                dispatch_timestamp: initial_journal
                    .as_ref()
                    .and_then(|j| j.dispatch_timestamp.clone())
                    .or_else(|| record.dispatch_timestamp.clone()),
                ..record
            };
            initial_journal = Some(merged.clone());
            pending_journal_entries.push(merged);
            Ok(())
        });

        for entry in pending_journal_entries {
            let phase = entry.phase.clone();
            let recovery = entry.recovery_classification.clone();
            if let Some(current) = self.state.tasks.get_mut(&task.id) {
                current.journal = Some(entry);
            }
            if let Err(cp_err) = self.event(
                "TASK_JOURNAL",
                Some(&task.id),
                json!({ "phase": phase, "recovery": recovery }),
            ) {
                return self.execution_failed(
                    &task.id,
                    "DISPATCH_ERROR",
                    Some(DispatchError::with_code(
                        "SCHEDULER_CHECKPOINT_FAILED",
                        cp_err.to_string(),
                    )),
                );
            }
        }

        if let Some(j_err) = journal_err {
            return self.execution_failed(
                &task.id,
                "DISPATCH_ERROR",
                Some(DispatchError::with_code(j_err.code(), j_err.to_string())),
            );
        }

        let result = match dispatch_outcome {
            Ok(res) => res,
            Err(err) => return self.execution_failed(&task.id, "DISPATCH_ERROR", Some(err)),
        };

        if let Some(ref res_eid) = result.execution_id {
            if res_eid != &execution_id {
                return self.execution_failed(&task.id, "EXECUTION_ID_MISMATCH", None);
            }
        }

        match result.status.as_str() {
            "UNAUTHORIZED" => {
                if let Some(current) = self.state.tasks.get_mut(&task.id) {
                    current.status = "BLOCKED".to_string();
                }
                self.event(
                    "TASK_BLOCKED",
                    Some(&task.id),
                    json!({ "reason": "UNAUTHORIZED" }),
                )?;
                return Ok(());
            }
            "CANCELLED" => {
                if let Some(current) = self.state.tasks.get_mut(&task.id) {
                    current.status = "BLOCKED".to_string();
                }
                self.event(
                    "TASK_BLOCKED",
                    Some(&task.id),
                    json!({ "reason": "CANCELLED" }),
                )?;
                return Ok(());
            }
            "RECOVERY_REQUIRED" => {
                if let Some(current) = self.state.tasks.get_mut(&task.id) {
                    current.status = "BLOCKED_RECOVERY".to_string();
                }
                self.event(
                    "TASK_BLOCKED",
                    Some(&task.id),
                    json!({ "reason": "RECOVERY_REQUIRED" }),
                )?;
                return Ok(());
            }
            "COMPLETED" => {}
            other => {
                return self.execution_failed(&task.id, other, None);
            }
        }

        if let Some(current) = self.state.tasks.get_mut(&task.id) {
            current.status = "VERIFYING".to_string();
        }
        self.event("TASK_VERIFYING", Some(&task.id), json!({}))?;

        let ver_ok = result
            .verification
            .as_ref()
            .map(|v| v.ok)
            .unwrap_or(false);
        if !ver_ok {
            let reason = result
                .verification
                .as_ref()
                .and_then(|v| v.reason.clone())
                .unwrap_or_else(|| "VERIFICATION_FAILED".to_string());
            if let Some(current) = self.state.tasks.get_mut(&task.id) {
                current.status = "BLOCKED".to_string();
            }
            self.event(
                "VERIFICATION_FAILED",
                Some(&task.id),
                json!({ "reason": reason }),
            )?;
            return Ok(());
        }

        let trusted_state = result
            .verification
            .as_ref()
            .and_then(|v| v.state.as_deref())
            == Some("VERIFIED_BY_TRUSTED_MECHANISM");
        if trusted_state {
            let journal_durable = self
                .state
                .tasks
                .get(&task.id)
                .and_then(|t| t.journal.as_ref())
                .map(|j| {
                    j.phase == "COMPLETED"
                        && j.cleanup_status.as_deref() == Some("CONFIRMED")
                        && j.terminal_outcome.as_deref() == Some("COMPLETED")
                        && j.verification_status.as_deref()
                            == Some("VERIFIED_BY_TRUSTED_MECHANISM")
                })
                .unwrap_or(false);
            if !journal_durable {
                if let Some(current) = self.state.tasks.get_mut(&task.id) {
                    current.status = "BLOCKED_RECOVERY".to_string();
                }
                self.event(
                    "TASK_BLOCKED",
                    Some(&task.id),
                    json!({ "reason": "TRUSTED_TERMINAL_NOT_DURABLE" }),
                )?;
                return Ok(());
            }
        }

        if let Some(current) = self.state.tasks.get_mut(&task.id) {
            current.status = "COMPLETED".to_string();
        }
        let completed_event = if self.simulated {
            "SIMULATED_TASK_COMPLETED"
        } else {
            "TASK_COMPLETED"
        };
        self.event(completed_event, Some(&task.id), json!({}))?;
        self.event("NEXT_TASK_READY", Some(&task.id), json!({}))?;
        Ok(())
    }

    fn execution_failed(
        &mut self,
        task_id: &str,
        reason: &str,
        detail: Option<DispatchError>,
    ) -> Result<(), SchedulerError> {
        let journal_completed = self
            .state
            .tasks
            .get(task_id)
            .and_then(|t| t.journal.as_ref())
            .map(|j| j.phase == "COMPLETED")
            .unwrap_or(false);
        let is_checkpoint_err = reason == "DISPATCH_ERROR"
            && detail.as_ref().and_then(|d| d.code.as_deref())
                == Some("SCHEDULER_CHECKPOINT_FAILED");

        let detail_json = detail
            .as_ref()
            .map(|d| json!(d.code.clone().unwrap_or_else(|| d.message.clone())))
            .unwrap_or(Value::Null);

        if journal_completed || is_checkpoint_err {
            if let Some(current) = self.state.tasks.get_mut(task_id) {
                current.status = "BLOCKED_RECOVERY".to_string();
            }
            self.event(
                "TASK_BLOCKED",
                Some(task_id),
                json!({ "reason": "PERSISTENCE_FAILURE", "detail": detail_json }),
            )?;
            return Ok(());
        }

        let attempts = self
            .state
            .tasks
            .get(task_id)
            .map(|t| t.attempts)
            .unwrap_or(1);
        if attempts <= self.retries {
            if let Some(current) = self.state.tasks.get_mut(task_id) {
                current.status = "PENDING".to_string();
            }
            self.event(
                "TASK_BLOCKED",
                Some(task_id),
                json!({ "reason": reason, "detail": detail_json, "retrying": true }),
            )?;
            return Ok(());
        }

        if let Some(current) = self.state.tasks.get_mut(task_id) {
            current.status = "ESCALATED".to_string();
        }
        self.event(
            "TASK_BLOCKED",
            Some(task_id),
            json!({ "reason": reason, "detail": detail_json, "escalated": true }),
        )?;
        Ok(())
    }

    fn recover_uncertain_work(&mut self) -> Result<(), SchedulerError> {
        let task_ids: Vec<String> = self.plan.tasks.iter().map(|t| t.id.clone()).collect();
        for task_id in task_ids {
            let Some(current) = self.state.tasks.get(&task_id) else {
                return Err(SchedulerError::Scheduler("STATE_INVALID".to_string()));
            };
            let is_uncertain = UNCERTAIN_STATUSES.contains(&current.status.as_str())
                || current
                    .journal
                    .as_ref()
                    .map(|j| j.phase != "COMPLETED")
                    .unwrap_or(false);
            if is_uncertain {
                let reason = current
                    .journal
                    .as_ref()
                    .and_then(|j| j.recovery_classification.clone())
                    .unwrap_or_else(|| "UNCERTAIN_EXECUTION_RECOVERY".to_string());
                if let Some(current_mut) = self.state.tasks.get_mut(&task_id) {
                    current_mut.status = "BLOCKED_RECOVERY".to_string();
                }
                self.event("TASK_BLOCKED", Some(&task_id), json!({ "reason": reason }))?;
            }
        }
        Ok(())
    }

    fn find_task(&self, task_id: &str) -> Result<PlanTask, SchedulerError> {
        self.plan
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .cloned()
            .ok_or_else(|| SchedulerError::Scheduler("TASK_UNKNOWN".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{ProviderBudget, ProviderSpec};
    use std::collections::HashMap;

    fn make_task(id: &str, depends_on: &[&str]) -> PlanTask {
        PlanTask {
            id: id.to_string(),
            owner: format!("owner-{id}"),
            write_scope: vec![format!("src/{id}/**")],
            depends_on: depends_on.iter().map(|s| (*s).to_string()).collect(),
            acceptance_criteria: vec![
                "The task completes through the fake dispatcher.".to_string()
            ],
            provider: ProviderSpec {
                name: "codex".to_string(),
                model: "fake-only".to_string(),
                budget: ProviderBudget {
                    timeout_ms: 1_000,
                    context_bytes: 1_024,
                    output_bytes: 1_024,
                },
            },
            verification_commands: vec![vec!["node".to_string(), "--version".to_string()]],
        }
    }

    fn make_plan(tasks: Vec<PlanTask>) -> Plan {
        Plan {
            schema: "orchestor.plan/v2".to_string(),
            objective: "Schedule an approved deterministic disposable workflow.".to_string(),
            disposable_only: true,
            tasks,
        }
    }

    #[derive(Default)]
    struct FakeDispatcher {
        calls: Vec<DispatchRequest>,
        outcomes: HashMap<String, DispatchResult>,
    }

    impl FakeDispatcher {
        fn with_outcomes(outcomes: HashMap<String, DispatchResult>) -> Self {
            Self {
                calls: Vec::new(),
                outcomes,
            }
        }
    }

    impl TaskDispatcher for FakeDispatcher {
        fn dispatch(
            &mut self,
            request: DispatchRequest,
            _journal: &mut dyn FnMut(JournalRecord) -> Result<(), SchedulerError>,
        ) -> Result<DispatchResult, DispatchError> {
            let task_id = request.task.id.clone();
            let exec_id = request.execution_id.clone();
            self.calls.push(request);
            if let Some(outcome) = self.outcomes.get(&task_id) {
                Ok(outcome.clone())
            } else {
                Ok(DispatchResult {
                    execution_id: Some(exec_id),
                    status: "COMPLETED".to_string(),
                    verification: Some(VerificationOutcome {
                        ok: true,
                        reason: None,
                        state: None,
                    }),
                })
            }
        }
    }

    fn start_scheduler(
        tasks: Vec<PlanTask>,
        dispatcher: FakeDispatcher,
        requires_approval: Option<ApprovalPolicy>,
        retries: u32,
    ) -> DagScheduler<FakeDispatcher> {
        let mut opts = SchedulerOptions::new(make_plan(tasks), dispatcher);
        opts.requires_approval = requires_approval;
        opts.retries = retries;
        let mut sched = DagScheduler::new(opts).expect("valid scheduler");
        let plan_sha = sched.snapshot().plan_sha;
        sched
            .approve_plan(&PlanApproval {
                status: "APPROVED".to_string(),
                plan_sha,
            })
            .expect("approve plan");
        sched
    }

    #[test]
    fn sequential_dag_completes_automatically_after_plan_approval() {
        let mut sched = start_scheduler(
            vec![
                make_task("first", &[]),
                make_task("second", &["first"]),
                make_task("third", &["second"]),
            ],
            FakeDispatcher::default(),
            None,
            0,
        );
        let done = sched.run().expect("run");
        let call_ids: Vec<&str> = sched
            .dispatcher
            .calls
            .iter()
            .map(|c| c.task.id.as_str())
            .collect();
        assert_eq!(call_ids, vec!["first", "second", "third"]);
        assert_eq!(done.status, "WORKFLOW_COMPLETED");
        assert!(done.events.iter().any(|e| e.kind == "WORKFLOW_COMPLETED"));
    }

    #[test]
    fn independent_tasks_use_plan_order_deterministically() {
        let mut sched = start_scheduler(
            vec![
                make_task("bravo", &[]),
                make_task("alpha", &[]),
                make_task("charlie", &[]),
            ],
            FakeDispatcher::default(),
            None,
            0,
        );
        sched.run().expect("run");
        let call_ids: Vec<&str> = sched
            .dispatcher
            .calls
            .iter()
            .map(|c| c.task.id.as_str())
            .collect();
        assert_eq!(call_ids, vec!["bravo", "alpha", "charlie"]);
    }

    #[test]
    fn an_unsatisfied_dependency_is_never_dispatched() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[]), make_task("second", &["first"])],
            FakeDispatcher::default(),
            Some(Box::new(|task| task.id == "first")),
            0,
        );
        let state = sched.run().expect("run");
        assert_eq!(state.tasks["first"].status, "AWAITING_APPROVAL");
        assert_eq!(state.tasks["second"].status, "PENDING");
        assert_eq!(sched.dispatcher.calls.len(), 0);
    }

    #[test]
    fn dependency_cycles_are_rejected_before_a_dispatcher_can_run() {
        let dispatcher = FakeDispatcher::default();
        let res = DagScheduler::new(SchedulerOptions::new(
            make_plan(vec![
                make_task("first", &["second"]),
                make_task("second", &["first"]),
            ]),
            dispatcher,
        ));
        let err = match res {
            Ok(_) => panic!("cycle should fail"),
            Err(e) => e,
        };
        assert_eq!(err.code(), "ORCH_M05B1_DEPENDENCY_CYCLE");
    }

    #[test]
    fn failed_verification_blocks_the_workflow_without_a_second_dispatch() {
        let dispatcher = FakeDispatcher::with_outcomes(HashMap::from([(
            "first".to_string(),
            DispatchResult {
                execution_id: None,
                status: "COMPLETED".to_string(),
                verification: Some(VerificationOutcome {
                    ok: false,
                    reason: Some("test_failed".to_string()),
                    state: None,
                }),
            },
        )]));
        let mut sched = start_scheduler(
            vec![make_task("first", &[]), make_task("second", &["first"])],
            dispatcher,
            None,
            0,
        );
        let state = sched.run().expect("run");
        assert_eq!(state.status, "BLOCKED");
        assert_eq!(state.tasks["first"].status, "BLOCKED");
        assert_eq!(sched.dispatcher.calls.len(), 1);
        assert!(state.events.iter().any(|e| e.kind == "VERIFICATION_FAILED"));
    }

    #[test]
    fn stale_authorization_stops_before_dispatch() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[])],
            FakeDispatcher::default(),
            Some(Box::new(|_| true)),
            0,
        );
        sched.run().expect("run");
        let err = sched
            .approve_task(
                "first",
                &TaskApproval {
                    status: "APPROVED".to_string(),
                    plan_sha: "stale".to_string(),
                    task_id: "first".to_string(),
                    execution_id: None,
                    operator_authorized: None,
                    session_id: None,
                    base_sha: None,
                    write_scope: None,
                },
            )
            .expect_err("stale approval should fail");
        assert_eq!(err.code(), "ORCH_M0D_STALE_APPROVAL");
        assert_eq!(sched.dispatcher.calls.len(), 0);
    }

    #[test]
    fn a_completed_task_is_never_dispatched_twice() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[])],
            FakeDispatcher::default(),
            None,
            0,
        );
        sched.run().expect("run 1");
        sched.run().expect("run 2");
        assert_eq!(sched.dispatcher.calls.len(), 1);
    }

    #[test]
    fn interrupted_execution_restores_as_blocked_recovery_and_is_never_retried() {
        let first = start_scheduler(
            vec![make_task("first", &[])],
            FakeDispatcher::default(),
            None,
            0,
        );
        let mut state = first.snapshot();
        state.tasks.insert(
            "first".to_string(),
            TaskRuntimeState {
                status: "RUNNING".to_string(),
                attempts: 1,
                execution_id: Some("first:1".to_string()),
                approval: None,
                journal: None,
            },
        );
        let mut opts = SchedulerOptions::new(
            make_plan(vec![make_task("first", &[])]),
            FakeDispatcher::default(),
        );
        opts.state = Some(state);
        let mut restored = DagScheduler::new(opts).expect("restore");
        let done = restored.run().expect("run restored");
        assert_eq!(done.tasks["first"].status, "BLOCKED_RECOVERY");
        assert_eq!(restored.dispatcher.calls.len(), 0);
    }

    #[test]
    fn restart_recovery_preserves_completed_work_and_continues_the_next_safe_task() {
        let first = start_scheduler(
            vec![make_task("first", &[]), make_task("second", &["first"])],
            FakeDispatcher::default(),
            None,
            0,
        );
        let mut state = first.snapshot();
        state.tasks.insert(
            "first".to_string(),
            TaskRuntimeState {
                status: "COMPLETED".to_string(),
                attempts: 1,
                execution_id: Some("first:1".to_string()),
                approval: None,
                journal: None,
            },
        );
        let mut opts = SchedulerOptions::new(
            make_plan(vec![
                make_task("first", &[]),
                make_task("second", &["first"]),
            ]),
            FakeDispatcher::default(),
        );
        opts.state = Some(state);
        let mut restored = DagScheduler::new(opts).expect("restore");
        restored.run().expect("run restored");
        let call_ids: Vec<&str> = restored
            .dispatcher
            .calls
            .iter()
            .map(|c| c.task.id.as_str())
            .collect();
        assert_eq!(call_ids, vec!["second"]);
    }

    #[test]
    fn tasks_needing_human_approval_pause_then_dispatch_the_approved_execution_identity() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[]), make_task("second", &["first"])],
            FakeDispatcher::default(),
            Some(Box::new(|task| task.id == "first")),
            0,
        );
        sched.run().expect("first run");
        let approval = TaskApproval {
            status: "APPROVED".to_string(),
            plan_sha: sched.snapshot().plan_sha,
            task_id: "first".to_string(),
            execution_id: Some("session-1:first:1".to_string()),
            operator_authorized: None,
            session_id: None,
            base_sha: None,
            write_scope: None,
        };
        sched.approve_task("first", &approval).expect("approve task");
        let done = sched.run().expect("second run");
        assert_eq!(done.status, "WORKFLOW_COMPLETED");
        let call_ids: Vec<&str> = sched
            .dispatcher
            .calls
            .iter()
            .map(|c| c.task.id.as_str())
            .collect();
        assert_eq!(call_ids, vec!["first", "second"]);
        assert_eq!(
            sched.dispatcher.calls[0].execution_id,
            "session-1:first:1"
        );
    }

    #[test]
    fn an_approval_cannot_name_a_different_task_or_attempt_execution() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[])],
            FakeDispatcher::default(),
            Some(Box::new(|_| true)),
            0,
        );
        sched.run().expect("run");
        let plan_sha = sched.snapshot().plan_sha;
        for execution_id in ["session-1:other:1", "session-1:first:2"] {
            let err = sched
                .approve_task(
                    "first",
                    &TaskApproval {
                        status: "APPROVED".to_string(),
                        plan_sha: plan_sha.clone(),
                        task_id: "first".to_string(),
                        execution_id: Some(execution_id.to_string()),
                        operator_authorized: None,
                        session_id: None,
                        base_sha: None,
                        write_scope: None,
                    },
                )
                .expect_err("bad execution_id should fail");
            assert_eq!(err.code(), "ORCH_M0D_STALE_APPROVAL");
        }
        assert_eq!(sched.dispatcher.calls.len(), 0);
    }

    #[test]
    fn retry_is_bounded_and_disabled_by_default() {
        let dispatcher = FakeDispatcher::with_outcomes(HashMap::from([(
            "first".to_string(),
            DispatchResult {
                execution_id: None,
                status: "FAILED".to_string(),
                verification: None,
            },
        )]));
        let mut sched = start_scheduler(vec![make_task("first", &[])], dispatcher, None, 1);
        let state = sched.run().expect("run");
        assert_eq!(sched.dispatcher.calls.len(), 2);
        assert_eq!(state.tasks["first"].status, "ESCALATED");
    }

    #[test]
    fn the_scheduler_invokes_only_its_injected_fake_dispatcher() {
        let mut sched = start_scheduler(
            vec![make_task("first", &[])],
            FakeDispatcher::default(),
            None,
            0,
        );
        sched.run().expect("run");
        assert_eq!(sched.dispatcher.calls.len(), 1);
        assert_eq!(sched.dispatcher.calls[0].task.provider.model, "fake-only");
    }
}
