import type { RunEvent } from "@/lib/api"
import { toAgentEvents } from "@/lib/project-insights/mission-control-events.js"
import { runInsights, type RunInsights } from "@/lib/project-insights/run-insights.js"
import type { M0DashboardData } from "./m0-api-adapter"
import type { AgentCapabilities, AgentIdentity, AuditReport, GateCheck, M0OperationState, ScopeFileChange, TaskNode, TimelineEvent } from "./types"

// Maps the LiveRunner's real SSE events (provenance RUNTIME) onto the existing Mission Control
// components. Nothing is invented: a fact the runtime did not report stays "unknown" or NOT_AVAILABLE,
// and is_simulated is false only because every event came from the runner itself.

type Assignment = { agent: string; write_scope: string[] }
type Executable = { path: string; sha256: string }
export type LiveAgentRow = { agent: string; role: string; provider: string; state: string; phase: string | null; last_action: string; last_at: string | null; invocations: number; write_scope: string[]; worktree: string | null }
/** `insights`: phase durations and the per-agent Markdown summary, computed by the vendored project modules from the same runtime events. */
export type LiveRunView = M0DashboardData & { auditor: AgentIdentity | null; auditReport: AuditReport | null; agents: LiveAgentRow[]; mode: string; provenance: "RUNTIME"; finalStatus: string | null; insights: RunInsights }

const str = (value: unknown): string | null => typeof value === "string" ? value : null
const num = (value: unknown): number | null => typeof value === "number" && Number.isFinite(value) ? value : null
const arr = <T>(value: unknown): T[] => Array.isArray(value) ? value as T[] : []
const obj = (value: unknown): Record<string, unknown> => value && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : {}

/** Engine refusal as "CODE — REASON — property path(s)", e.g. SUPERVISOR_PLAN_INVALID — UNEXPECTED_KEYS — assignments[0].write_scope_note */
export function refusalText(error: unknown, detail: unknown): string | null {
  const code = str(error); if (!code) return null
  const d = obj(detail); const keys = arr<unknown>(d.keys).filter((key): key is string => typeof key === "string")
  return [code, str(d.reason), keys.length ? keys.join(", ") : str(d.path)].filter(Boolean).join(" — ")
}

const VENDOR: Record<string, { provider: string; harness: string }> = {
  claude: { provider: "anthropic", harness: "claude-code" },
  codex: { provider: "openai", harness: "codex-cli" },
  antigravity: { provider: "google", harness: "antigravity-cli" },
}
// Capabilities are stated only where the runner enforces or observes them.
const capabilities = (agent: string, role: string): AgentCapabilities => ({
  headless: true, structured_events: agent === "antigravity" || agent === "codex" ? true : "unknown", structured_final_output: role !== "implementer" ? true : "unknown",
  working_directory_control: true, workspace_write: role === "implementer", read_only_mode: role === "supervisor" || role === "auditor",
  os_sandbox: agent === "antigravity" ? true : agent === "codex" ? "unknown" : false, tool_allowlist: role !== "implementer" ? true : "unknown",
  pre_tool_hook: "unknown", cancellation: true, usage_reporting: agent === "antigravity" ? true : "unknown", session_resume: false,
})

function identity(agent: string, role: "worker" | "auditor" | "supervisor", runtimeRole: string, executables: Record<string, Executable>, executionId: string): AgentIdentity {
  const vendor = VENDOR[agent] ?? { provider: agent, harness: agent }
  const exe = executables[agent]
  return { agent_id: `${agent}:${runtimeRole}`, provider: vendor.provider, harness: vendor.harness, harness_version: null, binary_path: exe?.path ?? null, role, availability: exe ? "available" : "unknown",
    auth_status: "unknown", isolation_status: agent === "antigravity" ? "VERIFIED" : "UNCHECKED", capabilities: capabilities(agent, runtimeRole), execution_id: executionId, model_hint: exe ? `sha256 ${exe.sha256.slice(0, 12)}` : undefined }
}

const LABELS: Record<string, string> = {
  run_started: "RUN_STARTED", plan_created: "PLAN_SEALED", mission_planned: "PLAN_SEALED", mission_plan_rejected: "PLAN_REJECTED", worktree_created: "WORKTREE_CREATED",
  provider_started: "EXECUTION_STARTED", provider_completed: "EXECUTION_COMPLETED", provider_failed: "EXECUTION_FAILED", audit_reply_rejected: "AUDIT_REPLY_REJECTED", provider_state: "AGENT_STATE", sandbox_applied: "SANDBOX_APPLIED",
  scope_checked: "SCOPE_AUDITED", candidate_created: "SNAPSHOT_COMMITTED", tests_started: "GATE_STARTED", tests_completed: "GATE_COMPLETED", audit_completed: "AUDIT_COMPLETED",
  repair_requested: "FIX_REQUESTED", scheduler_state: "TASK_STATUS_CHANGED", run_finished: "RUN_FINISHED",
}

function summarize(event: RunEvent): { summary: string; severity: TimelineEvent["severity"]; actor: string } {
  const agent = str(event.agent) ?? str(event.provider) ?? "engine"
  const role = str(event.role)
  const actor = role ? `agent:${agent}/${role}` : event.type === "run_finished" || event.type === "candidate_created" || event.type.startsWith("tests") || event.type === "scope_checked" ? "supervisor" : `agent:${agent}`
  switch (event.type) {
    case "provider_started": return { summary: `${agent} ${role ?? ""} · ${str(event.phase) ?? ""} (invocation ${num(event.invocation) ?? num(event.provider_invocations) ?? "?"}${num(event.invocation_budget) ? `/${event.invocation_budget}` : ""})`, severity: "info", actor }
    case "provider_completed": return { summary: `${agent} ${str(event.phase) ?? ""} completed (exit ${num(event.exit_code) ?? 0})`, severity: "success", actor }
    case "provider_failed": return { summary: `${agent} ${str(event.phase) ?? ""} failed: ${str(event.error) ?? "unknown"}`, severity: "error", actor }
    case "provider_state": return { summary: `${agent} state ${str(event.state) ?? "?"}${event.step_type ? ` · ${event.step_type}` : ""}${event.final ? " (final)" : ""}`, severity: event.state === "COMPLETED" || event.state === "RUNNING" ? "info" : "warning", actor }
    case "mission_planned": return { summary: `Supervisor plan: ${arr<Assignment>(event.assignments).map(a => `${a.agent} → ${a.write_scope.join(", ")}`).join(" | ")}`, severity: "success", actor: `agent:${str(event.provider) ?? "claude"}/supervisor` }
    case "scope_checked": return { summary: `Scope ${event.ok ? "clean" : "VIOLATION"} for ${agent}: ${arr<{ path: string }>(event.changed_files).map(f => f.path).join(", ") || "no changes"}`, severity: event.ok ? "success" : "error", actor }
    case "candidate_created": return { summary: `Candidate ${str(event.candidate_sha)?.slice(0, 12) ?? "?"} (cycle ${num(event.cycle) ?? 0}) · ${arr(event.files).length} files`, severity: event.scope_ok ? "success" : "warning", actor }
    case "tests_completed": return { summary: `npm test ${str(event.phase) ?? ""}: exit ${num(event.exit_code) ?? "?"} · ${num(event.passed) ?? "?"}/${num(event.total) ?? "?"} passed`, severity: event.exit_code === 0 ? "success" : "error", actor }
    case "audit_completed": return { summary: `Audit ${str(event.verdict) ?? "?"} by ${str(event.provider) ?? "?"} on ${str(event.candidate_sha)?.slice(0, 12) ?? "?"}${event.immutable === false ? " · CANDIDATE CHANGED" : ""}`, severity: event.verdict === "PASS" ? "success" : event.verdict === "REPAIR" ? "warning" : "error", actor: `agent:${str(event.provider) ?? "claude"}/auditor` }
    case "mission_plan_rejected": return { summary: refusalText(event.error, event.detail) ?? "Plan rejected", severity: "error", actor: `agent:${str(event.provider) ?? "claude"}/supervisor` }
    case "audit_reply_rejected": return { summary: refusalText(event.error, event.detail) ?? "Audit reply rejected", severity: "error", actor: `agent:${str(event.provider) ?? "claude"}/auditor` }
    case "repair_requested": return { summary: `Repair cycle ${num(event.cycle) ?? "?"}: ${Object.entries(obj(event.routes)).map(([a, n]) => `${a} (${n})`).join(", ")}`, severity: "warning", actor }
    case "run_finished": return { summary: `Run ${str(event.status) ?? "?"}${str(obj(event.result).mission_reason) ? ` · ${obj(event.result).mission_reason}` : ""}`, severity: event.status === "VERIFIED" ? "success" : event.status === "CANCELLED" ? "warning" : "error", actor }
    default: return { summary: event.type, severity: "neutral", actor }
  }
}

const finalState = (status: string | null): M0OperationState | null =>
  status === "VERIFIED" ? "AWAITING_INTEGRATION_APPROVAL" : status === "FAILED" ? "FAILED" : status === "CANCELLED" ? "CANCELLED" : status === "BLOCKED" ? "BLOCKED_RECOVERY" : null

export function isMissionRun(events: RunEvent[]): boolean {
  return events.some(event => event.type === "run_started" && (event.mode === "mission" || event.mode === "gravity-codex"))
}

/** Builds the Mission Control view of one live run from its SSE events. */
export function adaptLiveRun(events: RunEvent[], { runId, sessionId, projectLabel, operatorCodeRequired = true }: { runId: string; sessionId: string; projectLabel: string; operatorCodeRequired?: boolean }): LiveRunView {
  const sorted = [...events].sort((a, b) => a.id - b.id)
  const started = sorted.find(event => event.type === "run_started")
  const finished = sorted.findLast(event => event.type === "run_finished")
  const plan = obj(sorted.find(event => event.type === "plan_created"))
  const executables = obj(plan.executables) as Record<string, Executable>
  const assignments = arr<Assignment>(sorted.findLast(event => event.type === "mission_planned")?.assignments)
  const maxRepairs = num(plan.max_repairs) ?? 0
  const at = (event?: RunEvent) => str(event?.at)
  const startedAt = at(started) ?? at(sorted[0]) ?? "NOT_AVAILABLE"
  const updatedAt = at(sorted.at(-1)) ?? startedAt
  const elapsed = Number.isFinite(Date.parse(updatedAt) - Date.parse(startedAt)) ? Math.max(0, Date.parse(updatedAt) - Date.parse(startedAt)) : 0
  const providerStarts = sorted.filter(event => event.type === "provider_started")
  const lastStart = providerStarts.at(-1)
  const lastEnd = sorted.findLast(event => event.type === "provider_completed" || event.type === "provider_failed")
  const running = lastStart && (!lastEnd || lastEnd.id < lastStart.id) && !finished
  const status: M0OperationState = finalState(str(finished?.status)) ?? (running && lastStart?.role === "auditor" ? "AUDITING" : providerStarts.length ? "RUNNING" : sorted.some(e => e.type === "worktree_created") ? "WORKTREE_READY" : "APPROVED")

  // Per-agent rows: who is active, on what, in which state, and what it last did.
  const rows = new Map<string, LiveAgentRow>()
  const row = (agent: string, role: string) => {
    const key = `${agent}/${role}`
    if (!rows.has(key)) rows.set(key, { agent, role, provider: VENDOR[agent]?.provider ?? agent, state: "PENDING", phase: null, last_action: "—", last_at: null, invocations: 0, write_scope: assignments.find(a => a.agent === agent)?.write_scope ?? [], worktree: null })
    return rows.get(key)!
  }
  row(str(started?.mode) === "gravity-codex" ? "antigravity" : "claude", "supervisor")
  for (const assignment of assignments) row(assignment.agent, "implementer")
  for (const event of sorted) {
    const agent = str(event.agent) ?? str(event.provider); const role = str(event.role)
    if (event.type === "worktree_created" && agent) { const r = row(agent, "implementer"); r.worktree = str(event.worktree_path); r.write_scope = arr<string>(event.write_scope) }
    if (!agent || !role) continue
    const r = row(agent, role); const { summary } = summarize(event)
    if (event.type === "provider_started") { r.state = "RUNNING"; r.phase = str(event.phase); r.invocations++ }
    if (event.type === "provider_state" && str(event.state)) r.state = str(event.state)!
    if (event.type === "provider_completed") r.state = "COMPLETED"
    if (event.type === "provider_failed") r.state = "FAILED"
    if (event.type === "audit_completed") r.state = str(event.verdict) ?? r.state
    r.last_action = summary; r.last_at = at(event)
  }
  if (finished) for (const r of rows.values()) if (r.state === "RUNNING") r.state = str(finished.status) === "CANCELLED" ? "CANCELED" : "INTERRUPTED"

  const lastImplementer = providerStarts.findLast(event => event.role === "implementer")
  const workerAgent = str(lastImplementer?.agent) ?? assignments[0]?.agent ?? str(started?.provider) ?? "NOT_AVAILABLE"
  const worker = identity(workerAgent, "worker", "implementer", executables, runId)
  const auditorAgent = str(started?.mode) === "gravity-codex" ? "antigravity" : "claude"
  const audits = sorted.filter(event => event.type === "audit_completed")
  const lastAudit = audits.at(-1)
  const auditor = audits.length || providerStarts.some(event => event.role === "auditor") ? identity(auditorAgent, "auditor", "auditor", executables, runId) : null

  const tasks: TaskNode[] = [
    ...assignments.map(assignment => {
      const r = rows.get(`${assignment.agent}/implementer`)!
      return { id: `${assignment.agent}-implementation`, title: `${assignment.agent}: ${assignment.write_scope.join(", ")}`, status: r.state === "FAILED" ? "FAILED" as const : r.state === "COMPLETED" ? "COMPLETED" as const : r.state === "RUNNING" ? "RUNNING" as const : "PENDING" as const,
        owner: assignment.agent, role: "worker" as const, depends_on: ["supervisor-plan"], write_scope: assignment.write_scope, attempt: Math.max(1, r.invocations), max_attempts: 1 + maxRepairs, active_step: r.state === "RUNNING" ? "execution" as const : undefined }
    }),
    ...(auditor ? [{ id: "independent-audit", title: `${auditorAgent === "antigravity" ? "Gravity" : "Claude"} Auditor · ${audits.length} verdict(s)`, status: lastAudit ? (lastAudit.verdict === "PASS" ? "COMPLETED" as const : lastAudit.verdict === "BLOCK" ? "FAILED" as const : "AUDITING" as const) : "AUDITING" as const,
      owner: auditorAgent, role: "auditor" as const, depends_on: assignments.map(a => `${a.agent}-implementation`), write_scope: [], attempt: Math.max(1, audits.length), max_attempts: 1 + maxRepairs, active_step: "audit" as const }] : []),
  ]

  const gates: GateCheck[] = sorted.filter(event => event.type === "tests_completed").map((event, index) => ({
    id: `npm-test-${index + 1}`, name: `npm test · ${str(event.phase) ?? ""}`, status: event.exit_code === 0 && (num(event.failed) ?? 0) === 0 && (num(event.total) ?? 0) > 0 ? "pass" : "fail",
    command: "npm test", exit_code: num(event.exit_code) ?? undefined, output_snippet: `${num(event.passed) ?? "?"}/${num(event.total) ?? "?"} passed · termination ${str(event.termination) ?? "?"}`, error_summary: event.exit_code === 0 ? undefined : str(event.output)?.slice(-400) ?? undefined }))

  const candidate = sorted.findLast(event => event.type === "candidate_created")
  const candidateFiles = arr<{ path: string; sha256: string; agent: string }>(candidate?.files)
  const changeKinds = new Map<string, string>()
  for (const event of sorted.filter(e => e.type === "scope_checked")) for (const change of arr<{ path: string; change: string }>(event.changed_files)) changeKinds.set(change.path, change.change)
  const allowed = assignments.flatMap(a => a.write_scope)
  const violations = arr<{ path: string }>(candidate?.scope_violations)
  const files: ScopeFileChange[] = [
    ...candidateFiles.map(file => ({ path: file.path, status: (changeKinds.get(file.path) === "added" ? "added" : changeKinds.get(file.path) === "modified" ? "modified" : "unknown") as ScopeFileChange["status"], additions: null, deletions: null, in_scope: allowed.includes(file.path) })),
    ...violations.filter(v => !candidateFiles.some(f => f.path === v.path)).map(v => ({ path: v.path, status: "unknown" as const, additions: null, deletions: null, in_scope: false })),
  ]
  const baseSha = str(sorted.find(event => event.type === "worktree_created")?.base_sha) ?? "NOT_AVAILABLE"

  const auditReport: AuditReport | null = lastAudit ? {
    auditor_id: `${auditorAgent}:auditor`, worker_id: assignments.map(a => a.agent).join("+") || workerAgent,
    decision: lastAudit.verdict === "PASS" ? "APPROVE" : lastAudit.verdict === "REPAIR" || lastAudit.verdict === "BLOCK" ? "REJECT" : "INVALID",
    independence_verified: lastAudit.provider === auditorAgent && !assignments.some(a => a.agent === auditorAgent), tamper_detected: lastAudit.immutable === false, criteria_results: [],
    issues: arr<{ file: string; problem: string }>(lastAudit.findings).map((finding, index) => ({ id: `finding-${index + 1}`, severity: lastAudit.verdict === "BLOCK" ? "critical" : "major", description: finding.problem, file: finding.file })),
    raw_verdict_summary: `${str(lastAudit.verdict)}${str(lastAudit.engine_reason) ? ` (${lastAudit.engine_reason})` : ""} on candidate ${str(lastAudit.candidate_sha) ?? "?"}`, completed_at: at(lastAudit) ?? undefined, artifact_sha: str(lastAudit.candidate_sha) ?? undefined,
  } : null

  const result = obj(finished?.result)
  const failure = sorted.findLast(event => event.type === "provider_failed")
  const errorText = str(result.error) ?? str(failure?.error)
  const refusal = refusalText(result.error, result.error_detail) ?? (() => { const rejected = sorted.findLast(event => event.type === "mission_plan_rejected" || event.type === "audit_reply_rejected"); return rejected ? refusalText(rejected.error, rejected.detail) : null })()
  const reason = str(result.mission_reason)
  const errorInfo = (finished && finished.status !== "VERIFIED") || failure ? {
    code: reason ?? errorText ?? str(finished?.status) ?? "PROVIDER_FAILED",
    reason: reason === "SCOPE_VIOLATION" ? "scope_violation" : reason?.startsWith("AUDIT") || errorText?.startsWith("AUDIT") ? "audit_rejected" : errorText?.startsWith("SUPERVISOR_PLAN") || errorText?.startsWith("MISSION_JSON") ? "plan_rejected" : reason === "TESTS_FAILED" ? "gate_failed" : errorText?.includes("BUDGET") ? "budget_exhausted" : "infra_failure",
    message: refusal ?? errorText ?? reason ?? "Run did not verify.", occurred_at: at(finished) ?? at(failure) ?? updatedAt, exit_code: num(failure?.exit_code) ?? undefined, stderr_snippet: str(failure?.output_tail) ?? undefined, recovery_options: [],
  } : null

  const timeline: TimelineEvent[] = sorted.map(event => { const { summary, severity, actor } = summarize(event); return { event_id: `${runId}:${event.id}`, seq: event.id, ts: at(event) ?? updatedAt, type: LABELS[event.type] ?? event.type.toUpperCase(), actor, severity, summary, payload: event as Record<string, unknown> } })
  const verified = finished?.status === "VERIFIED"
  return {
    mode: str(started?.mode) ?? "single", provenance: "RUNTIME", finalStatus: str(finished?.status),
    execution: { execution_id: runId, session_id: sessionId, project_label: projectLabel, status, active_phase: running ? `${str(lastStart?.agent) ?? "?"} · ${str(lastStart?.phase) ?? "?"}` : status, active_task_id: running ? `${str(lastStart?.agent)}-${str(lastStart?.role)}` : null,
      attempt: Math.max(1, audits.length), max_attempts: 1 + maxRepairs, worker, auditor, started_at: startedAt, updated_at: updatedAt, elapsed_ms: elapsed, is_simulated: false },
    worker, auditor, auditReport, agents: [...rows.values()], insights: runInsights(toAgentEvents(sorted)), events: timeline, tasks, gates,
    scopeReport: { worktree_path: str(candidate?.worktree_path) ?? "NOT_AVAILABLE", branch: str(candidate?.branch) ?? "NOT_AVAILABLE", base_sha: baseSha, head_sha: str(candidate?.candidate_sha) ?? "NOT_AVAILABLE", allowed_scopes: allowed, files, scope_violation_count: violations.length, total_additions: null, total_deletions: null },
    budget: { timeout_ms: 900_000, elapsed_ms: elapsed, context_bytes_limit: 0, context_bytes_used: 0, output_bytes_limit: 8_000_000, output_bytes_used: 0, provider_invocations: providerStarts.length, is_simulated: false },
    errorInfo,
    approvalState: { required: false, phase: verified ? "INTEGRATION_APPROVAL" : "NONE", target_id: runId, base_sha: baseSha, operator_code_required: operatorCodeRequired, status: verified ? "PENDING" : "APPROVED" },
    integrationReadiness: { target_branch: "NOT_AVAILABLE", integration_branch: str(candidate?.branch) ?? "NOT_AVAILABLE", base_matches_current: false, base_sha: baseSha, current_sha: str(candidate?.candidate_sha) ?? "NOT_AVAILABLE", clean_worktree: candidate?.scope_ok === true,
      gates_passed: gates.length > 0 && gates.at(-1)!.status === "pass", audit_approved: lastAudit?.verdict === "PASS" && lastAudit.immutable === true, scope_intact: candidate?.scope_ok === true, no_merge_conflicts: false, dry_run_success: false,
      verdict: verified ? "PENDING_VERIFICATION" : finished ? "BLOCKED" : "PENDING_VERIFICATION", blockers: ["Automatic integration is disabled: the candidate stays on its branch for human review", ...(verified ? [] : [refusal ?? reason ?? errorText ?? "Run not finished"])] },
  }
}
