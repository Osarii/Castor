// Strict TypeScript types for ORCHESTOR M0 Live Operations Observability Interface.
// Follows docs/architecture/PHASE_STATE_MACHINE.md, EVENT_MODEL.md, and AGENT_CONTRACT.md.

export type M0OperationState =
  | "AWAITING_APPROVAL"
  | "APPROVED"
  | "WORKTREE_READY"
  | "RUNNING"
  | "AUDITING"
  | "AWAITING_INTEGRATION_APPROVAL"
  | "BLOCKED_RECOVERY"
  | "FAILED"
  | "CANCELLED"

export type AgentRole = "worker" | "auditor" | "planner" | "supervisor"

export type TriState = true | false | "unknown"

export interface AgentCapabilities {
  headless: TriState
  structured_events: TriState
  structured_final_output: TriState
  working_directory_control: TriState
  workspace_write: TriState
  read_only_mode: TriState
  os_sandbox: TriState
  tool_allowlist: TriState
  pre_tool_hook: TriState
  cancellation: TriState
  usage_reporting: TriState
  session_resume: TriState
}

export interface AgentIdentity {
  agent_id: string
  provider: "openai" | "anthropic" | "google" | string
  harness: "codex-cli" | "claude-code" | string
  harness_version: string | null
  binary_path: string | null
  role: AgentRole
  availability: "available" | "not_installed" | "unauthenticated" | "rate_limited" | "disabled" | "unknown"
  auth_status: "ok" | "required" | "expired" | "unknown"
  isolation_status: "VERIFIED" | "ISOLATION_UNAVAILABLE" | "UNCHECKED"
  capabilities: AgentCapabilities
  pid?: number
  execution_id?: string
  model_hint?: string
}

export type TimelineEventSeverity = "info" | "success" | "warning" | "error" | "neutral"

export interface TimelineEvent {
  event_id: string
  seq: number
  ts: string
  type:
    | "PROJECT_REGISTERED"
    | "PLAN_SEALED"
    | "TASK_STATUS_CHANGED"
    | "AGENT_DETECTED"
    | "WORKTREE_CREATED"
    | "CONTEXT_PACKAGE_BUILT"
    | "EXECUTION_STARTED"
    | "EXECUTION_COMPLETED"
    | "SNAPSHOT_COMMITTED"
    | "GATE_STARTED"
    | "GATE_COMPLETED"
    | "AUDIT_STARTED"
    | "AUDIT_COMPLETED"
    | "FIX_REQUESTED"
    | "PHASE_ESCALATED"
    | "HUMAN_DECISION_RECORDED"
    | "COMMAND_DENIED"
    | "INTEGRATION_MERGED"
    | "WORKTREE_REMOVED"
    | string
  actor: "supervisor" | "human" | `agent:${string}` | string
  severity: TimelineEventSeverity
  summary: string
  details?: string
  payload?: Record<string, unknown>
  duration_ms?: number
  artifact_path?: string
  artifact_sha?: string
}

export type TaskLifecycleStep =
  | "worktree"
  | "context"
  | "execution"
  | "gates"
  | "audit"
  | "approval"

export interface TaskNode {
  id: string
  title: string
  status: M0OperationState | "PENDING" | "COMPLETED"
  owner: string
  role: "worker" | "auditor"
  depends_on: string[]
  write_scope: string[]
  attempt: number
  max_attempts: number
  active_step?: TaskLifecycleStep
  duration_ms?: number
  commit_sha?: string
  failure_reason?: string
}

export interface GateCheck {
  id: string
  name: string
  status: "pass" | "fail" | "running" | "skipped"
  duration_ms?: number
  command?: string
  output_snippet?: string
  exit_code?: number
  error_summary?: string
}

export interface AcceptanceCriterionResult {
  id: string
  criterion: string
  passed: boolean
  evidence?: string
  verified_by?: string
}

export interface AuditIssue {
  id: string
  severity: "critical" | "major" | "minor"
  description: string
  file?: string
  line?: number
  fingerprint?: string
}

export interface AuditReport {
  auditor_id: string
  worker_id: string
  decision: "APPROVE" | "REJECT" | "INVALID" | "PENDING"
  independence_verified: boolean // workerAgent !== auditorAgent
  tamper_detected: boolean
  criteria_results: AcceptanceCriterionResult[]
  issues: AuditIssue[]
  raw_verdict_summary: string
  completed_at?: string
  artifact_sha?: string
}

export interface ScopeFileChange {
  path: string
  status: "added" | "modified" | "deleted" | "renamed" | "unknown"
  additions: number | null
  deletions: number | null
  in_scope: boolean // adheres to write_scope contract
}

export interface ScopeReport {
  worktree_path: string
  branch: string
  base_sha: string
  head_sha: string
  allowed_scopes: string[]
  files: ScopeFileChange[]
  scope_violation_count: number
  total_additions: number | null
  total_deletions: number | null
}

export interface BudgetUsage {
  timeout_ms: number
  elapsed_ms: number
  context_bytes_limit: number
  context_bytes_used: number
  output_bytes_limit: number
  output_bytes_used: number
  token_budget?: {
    prompt_tokens: number
    completion_tokens: number
    total_tokens: number
    limit_tokens: number
  }
  cost_usd_cents?: number
  provider_invocations: number // explicit: 0 for simulated/fixture
  is_simulated?: boolean
}

export interface BlockedErrorInfo {
  code: string
  reason:
    | "budget_exhausted"
    | "gate_failed"
    | "audit_rejected"
    | "scope_violation"
    | "independence_unavailable"
    | "auth_required"
    | "rate_limited"
    | "infra_failure"
    | "human_rejection"
    | string
  message: string
  occurred_at: string
  exit_code?: number
  stderr_snippet?: string
  recovery_options: Array<{
    action: "retry_attempt" | "new_budget" | "reassign_worker" | "override_approve" | "cancel"
    label: string
    destructive?: boolean
  }>
}

export interface HumanApprovalState {
  required: boolean
  phase: "PLAN_APPROVAL" | "INTEGRATION_APPROVAL" | "OVERRIDE_DECISION" | "NONE"
  target_id: string
  plan_hash?: string
  base_sha?: string
  expected_phrase?: string
  operator_code_required?: boolean
  approved_by?: string
  approved_at?: string
  rationale?: string
  status: "PENDING" | "APPROVED" | "REJECTED" | "EXPIRED"
}

export interface IntegrationReadiness {
  target_branch: string
  integration_branch: string
  base_matches_current: boolean
  base_sha: string
  current_sha: string
  clean_worktree: boolean
  gates_passed: boolean
  audit_approved: boolean
  scope_intact: boolean
  no_merge_conflicts: boolean
  dry_run_success: boolean
  verdict: "READY" | "BLOCKED" | "PENDING_VERIFICATION"
  blockers: string[]
}

export interface ExecutionOverviewData {
  execution_id: string
  session_id: string
  project_label: string
  status: M0OperationState
  active_phase: string
  active_task_id: string | null
  attempt: number
  max_attempts: number
  worker: AgentIdentity
  auditor: AgentIdentity | null
  started_at: string
  updated_at: string
  elapsed_ms: number
  is_simulated: boolean
}
