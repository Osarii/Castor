import type { M0Execution } from "@/lib/api"
import type { AgentIdentity, BlockedErrorInfo, BudgetUsage, ExecutionOverviewData, GateCheck, HumanApprovalState, IntegrationReadiness, M0OperationState, ScopeReport, TaskNode, TimelineEvent } from "./types"

const unknownCapabilities = { headless: "unknown", structured_events: "unknown", structured_final_output: "unknown", working_directory_control: "unknown", workspace_write: "unknown", read_only_mode: "unknown", os_sandbox: "unknown", tool_allowlist: "unknown", pre_tool_hook: "unknown", cancellation: "unknown", usage_reporting: "unknown", session_resume: "unknown" } as const
const worker: AgentIdentity = { agent_id: "NOT_AVAILABLE", provider: "NOT_AVAILABLE", harness: "NOT_AVAILABLE", harness_version: null, binary_path: null, role: "worker", availability: "unknown", auth_status: "unknown", isolation_status: "UNCHECKED", capabilities: unknownCapabilities }
const states = new Set<M0OperationState>(["AWAITING_APPROVAL", "APPROVED", "WORKTREE_READY", "RUNNING", "AUDITING", "AWAITING_INTEGRATION_APPROVAL", "BLOCKED_RECOVERY", "FAILED", "CANCELLED"])
const status = (value: string): M0OperationState => states.has(value as M0OperationState) ? value as M0OperationState : "BLOCKED_RECOVERY"
const audit = (execution: M0Execution) => execution.events.findLast(event => event.kind === "AUDIT_COMPLETED")?.payload
const taskFor = (execution: M0Execution) => execution.plan.tasks.find(task => task.id === execution.task_id)
const elapsed = (events: M0Execution["events"]) => events.length > 1 ? Math.max(0, Date.parse(events.at(-1)!.at) - Date.parse(events[0].at)) : 0

export type M0DashboardData = { execution: ExecutionOverviewData; worker: AgentIdentity; events: TimelineEvent[]; tasks: TaskNode[]; gates: GateCheck[]; scopeReport: ScopeReport; budget: BudgetUsage; errorInfo: BlockedErrorInfo | null; approvalState: HumanApprovalState; integrationReadiness: IntegrationReadiness }

/** Maps only persisted M0 API fields; unknown operational facts remain explicit. */
export function adaptM0Execution(execution: M0Execution, sessionId: string, projectLabel: string): M0DashboardData {
  const task = taskFor(execution)
  const current = status(execution.status)
  const auditPayload = audit(execution) ?? {}
  const files = Array.isArray(auditPayload.files) ? auditPayload.files.filter((file): file is string => typeof file === "string") : []
  const checks = Array.isArray(auditPayload.checks) ? auditPayload.checks.filter((check): check is { argv?: string[]; outcome?: string; exit_code?: number | null } => Boolean(check) && typeof check === "object") : []
  const startedAt = execution.events[0]?.at ?? "NOT_AVAILABLE"
  const updatedAt = execution.events.at(-1)?.at ?? startedAt
  const budget = task?.provider.budget
  const gates = checks.map((check, index) => ({ id: `verification-${index + 1}`, name: Array.isArray(check.argv) ? check.argv.join(" ") : "NOT_AVAILABLE", status: check.outcome === "COMPLETED" ? "pass" as const : check.outcome === "SIMULATED_NOT_RUN" ? "skipped" as const : "fail" as const, command: Array.isArray(check.argv) ? check.argv.join(" ") : undefined, output_snippet: check.outcome ?? "NOT_AVAILABLE", exit_code: check.exit_code ?? undefined }))
  const failed = execution.events.findLast(event => event.kind === "EXECUTION_FAILED")
  return {
    execution: { execution_id: `${execution.plan_sha}:${execution.task_id}`, session_id: sessionId, project_label: projectLabel, status: current, active_phase: current, active_task_id: execution.task_id, attempt: 1, max_attempts: 1, worker, auditor: null, started_at: startedAt, updated_at: updatedAt, elapsed_ms: elapsed(execution.events), is_simulated: true },
    worker,
    events: [...execution.events].sort((a, b) => a.seq - b.seq).map(event => ({ event_id: `${execution.plan_sha}:${event.seq}`, seq: event.seq, ts: event.at, type: event.kind, actor: "supervisor", severity: event.status === "FAILED" ? "error" : event.status === "CANCELLED" ? "warning" : event.kind === "AUDIT_COMPLETED" ? "success" : "info", summary: `${event.kind} · ${event.status}`, payload: event.payload })),
    tasks: task ? [{ id: task.id, title: task.id, status: current, owner: task.owner, role: "worker", depends_on: task.depends_on, write_scope: task.write_scope, attempt: 1, max_attempts: 1, active_step: current === "AWAITING_INTEGRATION_APPROVAL" ? "approval" : current === "AUDITING" ? "audit" : current === "RUNNING" ? "execution" : current === "WORKTREE_READY" ? "worktree" : "context" }] : [],
    gates,
    scopeReport: { worktree_path: execution.worktree?.path ?? "NOT_AVAILABLE", branch: execution.worktree?.branch ?? "NOT_AVAILABLE", base_sha: execution.base_sha, head_sha: "NOT_AVAILABLE", allowed_scopes: task?.write_scope ?? [], files: files.map(path => ({ path, status: "unknown", additions: null, deletions: null, in_scope: task ? task.write_scope.some(scope => scope.endsWith("/**") ? path.startsWith(scope.slice(0, -2)) : path === scope) : false })), scope_violation_count: files.filter(path => task && !task.write_scope.some(scope => scope.endsWith("/**") ? path.startsWith(scope.slice(0, -2)) : path === scope)).length, total_additions: null, total_deletions: null },
    budget: { timeout_ms: budget?.timeout_ms ?? 0, elapsed_ms: elapsed(execution.events), context_bytes_limit: budget?.context_bytes ?? 0, context_bytes_used: 0, output_bytes_limit: budget?.output_bytes ?? 0, output_bytes_used: 0, provider_invocations: 0, is_simulated: true },
    errorInfo: failed ? { code: typeof failed.payload.code === "string" ? failed.payload.code : "EXECUTION_FAILED", reason: "infra_failure", message: "Simulated execution failed; no provider was invoked.", occurred_at: failed.at, recovery_options: [] } : null,
    approvalState: { required: current === "AWAITING_APPROVAL", phase: current === "AWAITING_INTEGRATION_APPROVAL" ? "INTEGRATION_APPROVAL" : "PLAN_APPROVAL", target_id: execution.task_id, plan_hash: execution.plan_sha, base_sha: execution.base_sha, operator_code_required: false, status: execution.authorization ? "APPROVED" : "PENDING" },
    integrationReadiness: { target_branch: "NOT_AVAILABLE", integration_branch: execution.worktree?.branch ?? "NOT_AVAILABLE", base_matches_current: false, base_sha: execution.base_sha, current_sha: "NOT_AVAILABLE", clean_worktree: false, gates_passed: gates.length > 0 && gates.every(gate => gate.status === "pass"), audit_approved: false, scope_intact: files.length > 0 && files.every(file => task?.write_scope.some(scope => scope.endsWith("/**") ? file.startsWith(scope.slice(0, -2)) : file === scope)), no_merge_conflicts: false, dry_run_success: false, verdict: "PENDING_VERIFICATION", blockers: ["NOT_VERIFIED: no independent audit", "NOT_AVAILABLE: integration dry run", "Automatic integration is disabled"] },
  }
}
