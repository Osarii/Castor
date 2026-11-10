import { createElement } from "react"
import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import type { RunEvent } from "@/lib/api"
import { M0ObservabilityDashboard } from "./index"
import { adaptLiveRun, isMissionRun, refusalText } from "./live-run-adapter"

// Event shapes exactly as server/live-runner.mjs emits them for a mission run.
const at = (second: number) => `2026-10-18T12:00:${String(second).padStart(2, "0")}.000Z`
const base = "a".repeat(40), candidate = "b".repeat(40)
function missionEvents(): RunEvent[] {
  const list: Array<Record<string, unknown>> = [
    { type: "run_started", run_id: "run-1", project_id: "project-1", provider: "mission", mode: "mission", provenance: "RUNTIME", invocation_budget: 10 },
    { type: "plan_created", schema: "orchestor.plan/v2", mode: "mission", supervisor: "claude", implementers: ["codex", "antigravity"], auditor: "claude", max_repairs: 2, invocation_budget: 10,
      executables: { claude: { path: "/bin/claude", sha256: "c".repeat(64) }, codex: { path: "/bin/codex", sha256: "d".repeat(64) }, antigravity: { path: "/data/tools/agy/agy-fa85", sha256: "e".repeat(64) } } },
    { type: "worktree_created", repository_root: "/repo", worktree_path: "/wt/base", base_sha: base, branch: "task/t" },
    { type: "provider_started", provider: "claude", role: "supervisor", agent: "claude", phase: "planning", invocation: 1, invocation_budget: 10 },
    { type: "provider_completed", provider: "claude", role: "supervisor", agent: "claude", phase: "planning", exit_code: 0 },
    { type: "mission_planned", role: "supervisor", plan_sha256: "f".repeat(64), assignments: [{ agent: "codex", write_scope: ["src/sum.js"] }, { agent: "antigravity", write_scope: ["tests/sum.test.js"] }], integration_notes: "n" },
    { type: "worktree_created", agent: "codex", worktree_path: "/wt/codex", base_sha: base, branch: "task/t-codex", write_scope: ["src/sum.js"] },
    { type: "worktree_created", agent: "antigravity", worktree_path: "/wt/agy", base_sha: base, branch: "task/t-antigravity", write_scope: ["tests/sum.test.js"] },
    { type: "provider_started", provider: "codex", role: "implementer", agent: "codex", phase: "implementation", invocation: 2, invocation_budget: 10 },
    { type: "provider_completed", provider: "codex", role: "implementer", agent: "codex", phase: "implementation", exit_code: 0 },
    { type: "scope_checked", agent: "codex", phase: "implementation", ok: true, changed_files: [{ path: "src/sum.js", change: "added", sha256: "1".repeat(64), in_scope: true }], violations: [] },
    { type: "sandbox_applied", agent: "antigravity", phase: "implementation", profile_sha256: "2".repeat(64), keychain_cli: true, worktree: "/wt/agy" },
    { type: "provider_started", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", invocation: 3, invocation_budget: 10 },
    { type: "provider_state", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", state: "RUNNING", step_type: "init" },
    { type: "provider_state", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", state: "COMPLETED", final: true, conversation_id: "conv-1" },
    { type: "provider_completed", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", exit_code: 0 },
    { type: "scope_checked", agent: "antigravity", phase: "implementation", ok: true, changed_files: [{ path: "tests/sum.test.js", change: "added", sha256: "3".repeat(64), in_scope: true }], violations: [] },
    { type: "candidate_created", cycle: 0, candidate_sha: candidate, branch: "task/t-candidate-0", worktree_path: "/wt/candidate", files: [{ path: "src/sum.js", sha256: "1".repeat(64), agent: "codex" }, { path: "tests/sum.test.js", sha256: "3".repeat(64), agent: "antigravity" }], manifest_sha256: "4".repeat(64), diff_sha256: "5".repeat(64), scope_ok: true, scope_violations: [] },
    { type: "tests_started", phase: "candidate-0", command: "npm test", cwd: "/wt/candidate" },
    { type: "tests_completed", phase: "candidate-0", command: "npm test", cwd: "/wt/candidate", exit_code: 0, termination: "CONFIRMED", total: 1, passed: 1, failed: 0, output: "# pass 1" },
    { type: "provider_started", provider: "claude", role: "auditor", agent: "claude", phase: "audit-0", invocation: 4, invocation_budget: 10 },
  ]
  return list.map((event, index) => ({ id: index + 1, at: at(index), ...event }) as unknown as RunEvent)
}
const finish = (events: RunEvent[], extra: Array<Record<string, unknown>>) => [...events, ...extra.map((event, index) => ({ id: events.length + index + 1, at: at(events.length + index), ...event }) as unknown as RunEvent)]
const options = { runId: "run-1", sessionId: "session-1", projectLabel: "Disposable" }

describe("live run adapter (real runtime events → Mission Control)", () => {
  it("shows an in-flight audit as AUDITING with real provenance and per-agent state", () => {
    const view = adaptLiveRun(missionEvents(), options)
    expect(isMissionRun(missionEvents())).toBe(true)
    expect(view.execution.is_simulated).toBe(false)
    expect(view.budget.is_simulated).toBe(false)
    expect(view.provenance).toBe("RUNTIME")
    expect(view.execution.status).toBe("AUDITING")
    expect(view.execution.active_phase).toBe("claude · audit-0")
    expect(view.budget.provider_invocations).toBe(4)
    const agents = Object.fromEntries(view.agents.map(agent => [`${agent.agent}/${agent.role}`, agent]))
    expect(agents["claude/supervisor"].state).toBe("COMPLETED")
    expect(agents["codex/implementer"]).toMatchObject({ state: "COMPLETED", write_scope: ["src/sum.js"], worktree: "/wt/codex", invocations: 1 })
    expect(agents["antigravity/implementer"].state).toBe("COMPLETED")
    expect(agents["claude/auditor"].state).toBe("RUNNING")
    expect(view.worker.binary_path).toBe("/data/tools/agy/agy-fa85")
    expect(view.scopeReport).toMatchObject({ head_sha: candidate, base_sha: base, scope_violation_count: 0, allowed_scopes: ["src/sum.js", "tests/sum.test.js"] })
    expect(view.scopeReport.files.map(file => [file.path, file.status, file.in_scope])).toEqual([["src/sum.js", "added", true], ["tests/sum.test.js", "added", true]])
    expect(view.gates).toHaveLength(1); expect(view.gates[0].status).toBe("pass")
    expect(view.auditReport).toBeNull()
  })

  it("a VERIFIED mission awaits human integration; the audit is independent and on the immutable candidate", () => {
    const view = adaptLiveRun(finish(missionEvents(), [
      { type: "provider_completed", provider: "claude", role: "auditor", agent: "claude", phase: "audit-0", exit_code: 0 },
      { type: "audit_completed", provider: "claude", role: "auditor", cycle: 0, verdict: "PASS", findings: [], engine_reason: null, candidate_sha: candidate, immutable: true, scope_violations: [] },
      { type: "run_finished", status: "VERIFIED", result: { mission_status: "VERIFIED", mission_reason: "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED" }, provider_invocations: 4 },
    ]), options)
    expect(view.execution.status).toBe("AWAITING_INTEGRATION_APPROVAL")
    expect(view.finalStatus).toBe("VERIFIED")
    expect(view.auditReport).toMatchObject({ decision: "APPROVE", independence_verified: true, tamper_detected: false, artifact_sha: candidate })
    expect(view.integrationReadiness).toMatchObject({ audit_approved: true, gates_passed: true, scope_intact: true, dry_run_success: false })
    expect(view.errorInfo).toBeNull()
    expect(view.tasks.map(task => [task.id, task.status])).toEqual([["codex-implementation", "COMPLETED"], ["antigravity-implementation", "COMPLETED"], ["independent-audit", "COMPLETED"]])
  })

  it("labels Gravity as the independent auditor for Gravity → Codex runs", () => {
    const events = missionEvents().map(event => event.type === "run_started" ? { ...event, mode: "gravity-codex" }
      : event.type === "mission_planned" ? { ...event, assignments: [{ agent: "codex", write_scope: ["src/sum.js"] }] } : event)
    const view = adaptLiveRun(finish(events, [
      { type: "provider_completed", provider: "antigravity", role: "auditor", agent: "antigravity", phase: "audit-0", exit_code: 0 },
      { type: "audit_completed", provider: "antigravity", role: "auditor", cycle: 0, verdict: "PASS", findings: [], candidate_sha: candidate, immutable: true, scope_violations: [] },
      { type: "run_finished", status: "VERIFIED", result: { mission_status: "VERIFIED" }, provider_invocations: 4 },
    ]), { ...options, operatorCodeRequired: false })
    expect(view.auditor?.agent_id).toBe("antigravity:auditor")
    expect(view.approvalState.operator_code_required).toBe(false)
    expect(view.tasks.at(-1)).toMatchObject({ title: "Gravity Auditor · 1 verdict(s)", owner: "antigravity", status: "COMPLETED" })
    expect(view.auditReport).toMatchObject({ auditor_id: "antigravity:auditor", independence_verified: true })
  })

  it("a BLOCKED mission surfaces the engine reason; a changed candidate is reported as tampering", () => {
    const view = adaptLiveRun(finish(missionEvents(), [
      { type: "audit_completed", provider: "claude", role: "auditor", cycle: 0, verdict: "BLOCK", findings: [], engine_reason: "CANDIDATE_CHANGED_DURING_AUDIT", candidate_sha: candidate, immutable: false, scope_violations: [] },
      { type: "run_finished", status: "BLOCKED", result: { mission_status: "BLOCKED", mission_reason: "CANDIDATE_NOT_IMMUTABLE" }, provider_invocations: 4 },
    ]), options)
    expect(view.execution.status).toBe("BLOCKED_RECOVERY")
    expect(view.auditReport).toMatchObject({ decision: "REJECT", tamper_detected: true })
    expect(view.errorInfo).toMatchObject({ code: "CANDIDATE_NOT_IMMUTABLE" })
    expect(view.integrationReadiness.verdict).toBe("BLOCKED")
  })

  it("a provider failure is reported with its exit code and output, and running agents end INTERRUPTED", () => {
    const events = missionEvents().slice(0, 13)
    const view = adaptLiveRun(finish(events, [
      { type: "provider_failed", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", error: "antigravity implementation ERROR", exit_code: 1, output_tail: "Please sign in" },
      { type: "run_finished", status: "FAILED", result: { error: "antigravity implementation ERROR", mission_status: "FAILED" }, provider_invocations: 3 },
    ]), options)
    expect(view.execution.status).toBe("FAILED")
    expect(view.errorInfo).toMatchObject({ code: "antigravity implementation ERROR", exit_code: 1, stderr_snippet: "Please sign in" })
    expect(view.agents.find(agent => agent.agent === "antigravity")?.state).toBe("FAILED")
  })

  it("single-provider runs are not mission runs, and the dashboard renders real runs without the SIMULATED banner", () => {
    expect(isMissionRun([{ id: 1, type: "run_started", mode: "single" }])).toBe(false)
    const view = adaptLiveRun(missionEvents(), options)
    render(createElement(M0ObservabilityDashboard, { execution: view.execution, worker: view.worker, auditor: view.auditor, events: view.events, tasks: view.tasks, gates: view.gates, auditReport: view.auditReport,
      scopeReport: view.scopeReport, budget: view.budget, errorInfo: view.errorInfo, approvalState: view.approvalState, integrationReadiness: view.integrationReadiness }))
    expect(screen.queryByText(/SIMULATED EXECUTION/)).toBeNull()
    expect(screen.getAllByText(/antigravity/i).length).toBeGreaterThan(0)
  })

  it("a rejected Supervisor plan shows the exact engine cause in the timeline, the error and the blockers (run 7d958fb2 shape)", () => {
    const detail = { reason: "UNEXPECTED_KEYS", path: "assignments[0]", keys: ["assignments[0].write_scope_note"], missing: [] }
    const events = finish(missionEvents().slice(0, 5), [
      { type: "mission_plan_rejected", error: "SUPERVISOR_PLAN_INVALID", reason: "UNEXPECTED_KEYS", detail, reply: { response_type: "json", extracted_from: "result", length: 3446, content_sha256: "5".repeat(64), head: "{", tail: "}" } },
      { type: "run_finished", status: "FAILED", result: { error: "SUPERVISOR_PLAN_INVALID", error_detail: detail, mission_status: "FAILED" }, provider_invocations: 1 },
    ])
    const view = adaptLiveRun(events, options)
    const expected = "SUPERVISOR_PLAN_INVALID — UNEXPECTED_KEYS — assignments[0].write_scope_note"
    expect(view.events.find(event => event.type === "PLAN_REJECTED")?.summary).toBe(expected)
    expect(view.errorInfo).toMatchObject({ code: "SUPERVISOR_PLAN_INVALID", reason: "plan_rejected", message: expected })
    expect(view.integrationReadiness.blockers).toContain(expected)
    expect(view.execution.status).toBe("FAILED")
    expect(view.budget.provider_invocations).toBe(1)
    expect(refusalText("AUDIT_JSON_INVALID", { reason: "TOO_LONG", path: "findings" })).toBe("AUDIT_JSON_INVALID — TOO_LONG — findings")
    expect(refusalText(null, {})).toBeNull()
  })

  it("derives phase durations and the per-agent Markdown summary from the same runtime events (vendored project modules)", () => {
    const running = adaptLiveRun(missionEvents(), options).insights
    expect(running.agents).toEqual(["claude/supervisor", "codex/implementer", "antigravity/implementer", "claude/auditor"])
    // The auditor turn is still open: no duration yet, but it is in the summary as running.
    expect(running.durations).toEqual([
      { agent: "claude/supervisor", phase: "planning", state: "completed", ms: 1000 },
      { agent: "codex/implementer", phase: "implementation", state: "completed", ms: 1000 },
      { agent: "antigravity/implementer", phase: "implementation", state: "completed", ms: 3000 },
    ])
    expect(running.markdown.split("\n").at(-1)).toBe("| claude/auditor | 1 | 0 | 0 | running |")
    const done = adaptLiveRun(finish(missionEvents(), [
      { type: "provider_completed", provider: "claude", role: "auditor", agent: "claude", phase: "audit-0", exit_code: 0 },
      { type: "run_finished", status: "VERIFIED", result: { mission_status: "VERIFIED" }, provider_invocations: 4 },
    ]), options).insights
    expect(done.durations.at(-1)).toEqual({ agent: "claude/auditor", phase: "audit-0", state: "completed", ms: 1000 })
    expect(done.markdown).toBe([
      "| agent | invoked | completed | failed | last |",
      "| --- | --- | --- | --- | --- |",
      "| claude/supervisor | 1 | 1 | 0 | completed |",
      "| codex/implementer | 1 | 1 | 0 | completed |",
      "| antigravity/implementer | 1 | 1 | 0 | completed |",
      "| claude/auditor | 1 | 1 | 0 | completed |",
    ].join("\n"))
    const failed = adaptLiveRun(finish(missionEvents().slice(0, 13), [
      { type: "provider_failed", provider: "antigravity", role: "implementer", agent: "antigravity", phase: "implementation", error: "antigravity implementation ERROR", exit_code: 1 },
    ]), options).insights
    expect(failed.durations.at(-1)).toEqual({ agent: "antigravity/implementer", phase: "implementation", state: "failed", ms: 1000 })
    expect(failed.markdown).toContain("| antigravity/implementer | 1 | 0 | 1 | failed |")
  })

  it("the dashboard footer states RUNTIME provenance and the real invocation count; fixture wording only for simulated data", () => {
    const view = adaptLiveRun(missionEvents(), options)
    const props = { execution: view.execution, worker: view.worker, auditor: view.auditor, events: view.events, tasks: view.tasks, gates: view.gates, auditReport: view.auditReport,
      scopeReport: view.scopeReport, budget: view.budget, errorInfo: view.errorInfo, approvalState: view.approvalState, integrationReadiness: view.integrationReadiness }
    const real = render(createElement(M0ObservabilityDashboard, props))
    expect(screen.getByTestId("dashboard-provenance").textContent).toBe("Provenance RUNTIME · 4 real provider invocations")
    expect(screen.queryByText(/Fixture Mode/)).toBeNull()
    expect(screen.queryByText(/Local Engine Checkpoint/)).toBeNull()
    real.unmount()
    render(createElement(M0ObservabilityDashboard, { ...props, execution: { ...view.execution, is_simulated: true }, budget: { ...view.budget, provider_invocations: 0, is_simulated: true } }))
    expect(screen.getByTestId("dashboard-provenance").textContent).toBe("Zero Real Invocations In Fixture Mode")
  })
})
