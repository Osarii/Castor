// Explicitly simulated and deterministic fixtures for ORCHESTOR M0 Live Operations Observability.
// DISCLAIMER: ALL DATA HERE IS IDENTIFIED AS "DEMO / SIMULATED".
// Provider invocations are 0. No real model or API provider is contacted.

import type {
  AuditReport,
  BlockedErrorInfo,
  BudgetUsage,
  ExecutionOverviewData,
  GateCheck,
  HumanApprovalState,
  IntegrationReadiness,
  M0OperationState,
  ScopeReport,
  TaskNode,
  TimelineEvent,
} from "../types"

export const SIMULATED_WORKER_AGENT = {
  agent_id: "codex-local-worker",
  provider: "openai",
  harness: "codex-cli",
  harness_version: "v0.4.1",
  binary_path: "/usr/local/bin/codex",
  role: "worker" as const,
  availability: "available" as const,
  auth_status: "ok" as const,
  isolation_status: "VERIFIED" as const,
  pid: 41829,
  execution_id: "exec_01JBMX92Z842M",
  model_hint: "gpt-4o-deterministic-harness",
  capabilities: {
    headless: true as const,
    structured_events: true as const,
    structured_final_output: true as const,
    working_directory_control: true as const,
    workspace_write: true as const,
    read_only_mode: true as const,
    os_sandbox: true as const,
    tool_allowlist: true as const,
    pre_tool_hook: true as const,
    cancellation: true as const,
    usage_reporting: true as const,
    session_resume: false as const,
  },
}

export const SIMULATED_AUDITOR_AGENT = {
  agent_id: "claude-code-auditor",
  provider: "anthropic",
  harness: "claude-code",
  harness_version: "v1.0.8",
  binary_path: "/usr/local/bin/claude",
  role: "auditor" as const,
  availability: "available" as const,
  auth_status: "ok" as const,
  isolation_status: "VERIFIED" as const,
  pid: 41834,
  execution_id: "exec_01JBMX99A990M",
  model_hint: "claude-3-7-sonnet-audit",
  capabilities: {
    headless: true as const,
    structured_events: true as const,
    structured_final_output: true as const,
    working_directory_control: true as const,
    workspace_write: false as const, // Auditor runs in read-only mode!
    read_only_mode: true as const,
    os_sandbox: true as const,
    tool_allowlist: true as const,
    pre_tool_hook: true as const,
    cancellation: true as const,
    usage_reporting: true as const,
    session_resume: false as const,
  },
}

export const SIMULATED_TASKS: TaskNode[] = [
  {
    id: "task-01-core-types",
    title: "Define strict IDL types and event models",
    status: "COMPLETED",
    owner: "codex-local-worker",
    role: "worker",
    depends_on: [],
    write_scope: ["frontend/src/components/m0-observability/types.ts"],
    attempt: 1,
    max_attempts: 3,
    active_step: "approval",
    duration_ms: 12400,
    commit_sha: "4f9a8c12e8b0",
  },
  {
    id: "task-02-observability-ui",
    title: "Build developer console components & timeline",
    status: "RUNNING",
    owner: "codex-local-worker",
    role: "worker",
    depends_on: ["task-01-core-types"],
    write_scope: ["frontend/src/components/m0-observability/**"],
    attempt: 1,
    max_attempts: 3,
    active_step: "execution",
    duration_ms: 28400,
  },
  {
    id: "task-03-independent-audit",
    title: "Verify acceptance criteria and scope boundaries",
    status: "PENDING",
    owner: "claude-code-auditor",
    role: "auditor",
    depends_on: ["task-02-observability-ui"],
    write_scope: [],
    attempt: 1,
    max_attempts: 3,
    active_step: "worktree",
  },
]

export const SIMULATED_GATES: GateCheck[] = [
  {
    id: "gate-01-tsc",
    name: "TypeScript Compiler Verification (tsc --noEmit)",
    status: "pass",
    duration_ms: 2840,
    command: "npm run typecheck",
    output_snippet: "> tsc -p tsconfig.json\nChecked 28 files. Zero syntax or type errors found.",
    exit_code: 0,
  },
  {
    id: "gate-02-vitest",
    name: "Vitest Component & Route Suite",
    status: "pass",
    duration_ms: 3920,
    command: "npm test",
    output_snippet: "Test Files 4 passed (4)\nTests 32 passed (32)\nDuration: 3.92s\nZero regressions.",
    exit_code: 0,
  },
  {
    id: "gate-03-scope",
    name: "Git Worktree Scope Boundary Verification",
    status: "pass",
    duration_ms: 410,
    command: "node scripts/verify-scope.mjs --contract task-02",
    output_snippet: "Checked 8 changed files.\nAll 8 files reside strictly within frontend/src/components/m0-observability/**.\nScope violation count: 0.",
    exit_code: 0,
  },
]

export const SIMULATED_AUDIT_REPORT: AuditReport = {
  auditor_id: "claude-code-auditor",
  worker_id: "codex-local-worker",
  decision: "APPROVE",
  independence_verified: true,
  tamper_detected: false,
  raw_verdict_summary:
    "Auditor examined snapshot 8c2d7fa. All 10 required operational observability components are created with strict TypeScript props. Worker identity is cleanly separated from auditor. Zero files outside permitted ownership were touched.",
  completed_at: "2026-10-15T20:50:00Z",
  artifact_sha: "a931ef827dc014b9",
  criteria_results: [
    {
      id: "ac-01",
      criterion: "All 10 M0 observability components implemented with typed props",
      passed: true,
      evidence: "Verified components exist in frontend/src/components/m0-observability/",
      verified_by: "claude-code-auditor",
    },
    {
      id: "ac-02",
      criterion: "Zero file changes outside permitted frontend ownership boundaries",
      passed: true,
      evidence: "Git status confirms changes isolated to frontend/src/components/m0-observability/**",
      verified_by: "claude-code-auditor",
    },
    {
      id: "ac-03",
      criterion: "Independence constraint workerAgent !== auditorAgent satisfied",
      passed: true,
      evidence: "codex-local-worker (OpenAI) checked by claude-code-auditor (Anthropic)",
      verified_by: "claude-code-auditor",
    },
    {
      id: "ac-04",
      criterion: "Dark graphite developer aesthetic without oversized cards or fake metrics",
      passed: true,
      evidence: "Compact, high-density telemetry matching operations console design",
      verified_by: "claude-code-auditor",
    },
  ],
  issues: [],
}

export const SIMULATED_SCOPE_REPORT: ScopeReport = {
  worktree_path: "/Users/osariii/Documents/ORCHESTOR_M0_ANTIGRAVITY/.worktrees/m0-task-02",
  branch: "feature/m0-automation-ux",
  base_sha: "399378b2a1abb2a553636c460d6b43a395494a6c",
  head_sha: "8c2d7fa10b9821ef4",
  allowed_scopes: [
    "frontend/src/components/m0-observability/**",
    "frontend/m0-preview/**",
  ],
  scope_violation_count: 0,
  total_additions: 1248,
  total_deletions: 0,
  files: [
    {
      path: "frontend/src/components/m0-observability/types.ts",
      status: "added",
      additions: 198,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/constants.ts",
      status: "added",
      additions: 112,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/ExecutionOverview.tsx",
      status: "added",
      additions: 164,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/AgentIdentityCard.tsx",
      status: "added",
      additions: 182,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/LiveEventTimeline.tsx",
      status: "added",
      additions: 210,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/TaskProgressBoard.tsx",
      status: "added",
      additions: 176,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/VerificationResults.tsx",
      status: "added",
      additions: 245,
      deletions: 0,
      in_scope: true,
    },
    {
      path: "frontend/src/components/m0-observability/ChangedFilesScope.tsx",
      status: "added",
      additions: 161,
      deletions: 0,
      in_scope: true,
    },
  ],
}

export const SIMULATED_BUDGET: BudgetUsage = {
  timeout_ms: 120_000,
  elapsed_ms: 38_420,
  context_bytes_limit: 64_000,
  context_bytes_used: 18_420,
  output_bytes_limit: 32_000,
  output_bytes_used: 6_840,
  token_budget: {
    prompt_tokens: 3_820,
    completion_tokens: 1_210,
    total_tokens: 5_030,
    limit_tokens: 24_000,
  },
  cost_usd_cents: 0,
  provider_invocations: 0, // Invariant: exactly 0 for simulated/fixture mode!
  is_simulated: true,
}

export const SIMULATED_EVENTS: TimelineEvent[] = [
  {
    event_id: "ev_01JBM0100A",
    seq: 1,
    ts: "2026-10-15T20:45:00Z",
    type: "PROJECT_REGISTERED",
    actor: "supervisor",
    severity: "info",
    summary: "Project registered from local registry at /Users/osariii/Documents/ORCHESTOR_M0_ANTIGRAVITY",
    payload: { repo: "ORCHESTOR", branch: "feature/m0-automation-ux", base_sha: "399378b2" },
  },
  {
    event_id: "ev_01JBM0100B",
    seq: 2,
    ts: "2026-10-15T20:45:10Z",
    type: "PLAN_SEALED",
    actor: "human",
    severity: "success",
    summary: "Plan v2 sealed by human operator. Bound phrase: I_APPROVE_ORCHESTOR_PLAN",
    payload: { plan_sha: "7a918f029c", approver: "local-operator", tasks_count: 3 },
  },
  {
    event_id: "ev_01JBM0100C",
    seq: 3,
    ts: "2026-10-15T20:45:15Z",
    type: "WORKTREE_CREATED",
    actor: "supervisor",
    severity: "info",
    summary: "Created isolated git worktree at .worktrees/m0-task-02",
    payload: { path: ".worktrees/m0-task-02", branch: "feature/m0-automation-ux" },
    duration_ms: 450,
  },
  {
    event_id: "ev_01JBM0100D",
    seq: 4,
    ts: "2026-10-15T20:45:18Z",
    type: "CONTEXT_PACKAGE_BUILT",
    actor: "supervisor",
    severity: "info",
    summary: "Context package assembled (18,420 bytes) with task contracts and rules",
    payload: { package_bytes: 18420, files_included: 6 },
    duration_ms: 180,
  },
  {
    event_id: "ev_01JBM0100E",
    seq: 5,
    ts: "2026-10-15T20:45:20Z",
    type: "EXECUTION_STARTED",
    actor: "agent:codex-local-worker",
    severity: "info",
    summary: "Worker agent spawned in sandboxed worktree with timeout 120,000ms",
    payload: { harness: "codex-cli", timeout_ms: 120000, pid: 41829 },
  },
  {
    event_id: "ev_01JBM0100F",
    seq: 6,
    ts: "2026-10-15T20:45:48Z",
    type: "SNAPSHOT_COMMITTED",
    actor: "agent:codex-local-worker",
    severity: "success",
    summary: "Snapshot commit 8c2d7fa captured: 8 files changed (+1,248 / -0)",
    payload: { commit_sha: "8c2d7fa10b9821ef4", files_changed: 8 },
    duration_ms: 620,
    artifact_sha: "8c2d7fa10b9821ef4",
  },
  {
    event_id: "ev_01JBM0100G",
    seq: 7,
    ts: "2026-10-15T20:45:50Z",
    type: "GATE_COMPLETED",
    actor: "supervisor",
    severity: "success",
    summary: "All 3 deterministic gates passed (tsc, vitest, scope boundary)",
    payload: { gates_passed: 3, total_gates: 3, duration_ms: 7170 },
    duration_ms: 7170,
  },
  {
    event_id: "ev_01JBM0100H",
    seq: 8,
    ts: "2026-10-15T20:45:58Z",
    type: "AUDIT_STARTED",
    actor: "agent:claude-code-auditor",
    severity: "info",
    summary: "Independent auditor started evaluation in read-only sandbox",
    payload: { auditor: "claude-code-auditor", target_commit: "8c2d7fa" },
  },
  {
    event_id: "ev_01JBM0100I",
    seq: 9,
    ts: "2026-10-15T20:46:12Z",
    type: "AUDIT_COMPLETED",
    actor: "agent:claude-code-auditor",
    severity: "success",
    summary: "Auditor verdict: APPROVE (4/4 criteria passed, zero tamper detected)",
    payload: { verdict: "APPROVE", criteria_passed: 4, issues_count: 0 },
    duration_ms: 14200,
    artifact_sha: "a931ef827dc014b9",
  },
]

export const SIMULATED_APPROVAL_STATE: HumanApprovalState = {
  required: true,
  phase: "INTEGRATION_APPROVAL",
  target_id: "wave-01-integration",
  plan_hash: "7a918f029c412b18",
  base_sha: "399378b2a1abb2a553636c460d6b43a395494a6c",
  expected_phrase: "I_APPROVE_ORCHESTOR_PLAN",
  operator_code_required: false,
  status: "PENDING",
}

export const SIMULATED_INTEGRATION_READINESS: IntegrationReadiness = {
  target_branch: "feature/m0-automation-ux",
  integration_branch: "worktree/m0-task-02",
  base_matches_current: true,
  base_sha: "399378b2a1abb2a553636c460d6b43a395494a6c",
  current_sha: "8c2d7fa10b9821ef4",
  clean_worktree: true,
  gates_passed: true,
  audit_approved: true,
  scope_intact: true,
  no_merge_conflicts: true,
  dry_run_success: true,
  verdict: "READY",
  blockers: [],
}

export const SIMULATED_BLOCKED_ERROR: BlockedErrorInfo = {
  code: "ORCH_ERR_BUDGET_EXHAUSTED",
  reason: "budget_exhausted",
  message:
    "Worker execution exceeded allotted wall-clock timeout of 120,000ms while waiting for sub-process child socket.",
  occurred_at: "2026-10-15T20:47:00Z",
  exit_code: 124,
  stderr_snippet:
    "CommandBroker: Execution timed out after 120000ms.\nSIGTERM sent to pid 41829.\nWorktree preserved at .worktrees/m0-task-02 for operator inspection.",
  recovery_options: [
    {
      action: "retry_attempt",
      label: "Retry Attempt with Same Scope",
    },
    {
      action: "new_budget",
      label: "Grant Extended Timeout (+60s)",
    },
    {
      action: "reassign_worker",
      label: "Reassign to Fallback Agent",
    },
    {
      action: "cancel",
      label: "Abort Task & Purge Worktree",
      destructive: true,
    },
  ],
}

export const SIMULATED_EXECUTION_OVERVIEW: ExecutionOverviewData = {
  execution_id: "exec_01JBMX92Z842M",
  session_id: "orch_sess_8f2910ba",
  project_label: "ORCHESTOR M0 Live Automation",
  status: "RUNNING",
  active_phase: "Phase M0 - Core Observability",
  active_task_id: "task-02-observability-ui",
  attempt: 1,
  max_attempts: 3,
  worker: SIMULATED_WORKER_AGENT,
  auditor: SIMULATED_AUDITOR_AGENT,
  started_at: "2026-10-15T20:45:00Z",
  updated_at: "2026-10-15T20:46:12Z",
  elapsed_ms: 38420,
  is_simulated: true,
}

// Map helper to easily test all 9 states in interactive previews
export function getSimulatedStateFixture(state: M0OperationState) {
  const overview = { ...SIMULATED_EXECUTION_OVERVIEW, status: state }
  let errorInfo: BlockedErrorInfo | null = null
  let approval = { ...SIMULATED_APPROVAL_STATE }
  let readiness = { ...SIMULATED_INTEGRATION_READINESS }

  if (state === "AWAITING_APPROVAL") {
    approval = { ...approval, status: "PENDING", phase: "PLAN_APPROVAL" }
    readiness = { ...readiness, verdict: "PENDING_VERIFICATION" }
  } else if (state === "APPROVED") {
    approval = { ...approval, status: "APPROVED", approved_at: "2026-10-15T20:45:10Z", approved_by: "local-operator" }
  } else if (state === "BLOCKED_RECOVERY") {
    errorInfo = SIMULATED_BLOCKED_ERROR
    readiness = {
      ...readiness,
      verdict: "BLOCKED",
      blockers: ["Worker execution timed out before gate pass", "Scope reconciliation pending"],
    }
  } else if (state === "FAILED") {
    errorInfo = {
      ...SIMULATED_BLOCKED_ERROR,
      code: "ORCH_ERR_INFRA_CRASH",
      reason: "infra_failure",
      message: "Isolated worktree branch lock failure: unable to resolve target tree reference.",
    }
    readiness = { ...readiness, verdict: "BLOCKED", blockers: ["Fatal infra crash in worktree"] }
  } else if (state === "CANCELLED") {
    approval = { ...approval, status: "REJECTED" }
    readiness = { ...readiness, verdict: "BLOCKED", blockers: ["Execution cancelled by operator"] }
  } else if (state === "AWAITING_INTEGRATION_APPROVAL") {
    approval = { ...approval, status: "PENDING", phase: "INTEGRATION_APPROVAL" }
    readiness = { ...readiness, verdict: "READY" }
  }

  return { overview, errorInfo, approval, readiness }
}
