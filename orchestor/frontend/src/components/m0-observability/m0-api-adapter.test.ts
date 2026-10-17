import { render, screen } from "@testing-library/react"
import { createElement } from "react"
import { describe, expect, it } from "vitest"
import { adaptM0Execution } from "./m0-api-adapter"
import { M0ObservabilityDashboard } from "./M0ObservabilityDashboard"

const execution = {
  mode: "SIMULATED" as const,
  status: "AWAITING_INTEGRATION_APPROVAL",
  plan_sha: "a".repeat(64),
  base_sha: "b".repeat(40),
  task_id: "task-1",
  authorization: { used_at: "2026-10-15T12:00:01.000Z" },
  plan: { tasks: [{ id: "task-1", owner: "operator", depends_on: [], write_scope: ["src/**"], acceptance_criteria: [], verification_commands: [["npm", "test"]], provider: { name: "codex" as const, model: "declared", budget: { timeout_ms: 1000, context_bytes: 2000, output_bytes: 3000 } } }] },
  worktree: null,
  events: [
    { seq: 2, at: "2026-10-15T12:00:01.000Z", kind: "APPROVED", status: "APPROVED", payload: { simulation: "SIMULATED" } },
    { seq: 1, at: "2026-10-15T12:00:00.000Z", kind: "PLAN_VALID", status: "AWAITING_APPROVAL", payload: { simulation: "SIMULATED" } },
    { seq: 3, at: "2026-10-15T12:00:02.000Z", kind: "AUDIT_COMPLETED", status: "AWAITING_INTEGRATION_APPROVAL", payload: { files: ["src/example.ts"], checks: [{ argv: ["npm", "test"], outcome: "SIMULATED_NOT_RUN", exit_code: null }], simulation: "SIMULATED" } },
  ],
}

describe("M0 API dashboard adapter", () => {
  it("maps persisted simulated state without provider or audit fabrication", () => {
    const result = adaptM0Execution(execution, "session-1", "Disposable project")
    expect(result.events.map(event => event.seq)).toEqual([1, 2, 3])
    expect(result.execution.is_simulated).toBe(true)
    expect(result.worker.agent_id).toBe("NOT_AVAILABLE")
    expect(result.gates[0].status).toBe("skipped")
    expect(result.scopeReport.files[0]).toMatchObject({ path: "src/example.ts", status: "unknown", additions: null })
    expect(result.integrationReadiness.verdict).toBe("PENDING_VERIFICATION")
  })

  it("keeps unavailable optional data explicit", () => {
    const result = adaptM0Execution({ ...execution, worktree: null, events: execution.events.slice(0, 2) }, "session-1", "Disposable project")
    expect(result.scopeReport.worktree_path).toBe("NOT_AVAILABLE")
    expect(result.gates).toEqual([])
    expect(result.budget.provider_invocations).toBe(0)
  })

  it("does not expose unsupported retry, merge, or rejection controls", () => {
    const data = adaptM0Execution(execution, "session-1", "Disposable project")
    render(createElement(M0ObservabilityDashboard, { ...data, auditor: null, auditReport: null, interactiveStateSelector: false }))
    expect(screen.queryByRole("button", { name: /retry run|simulate merge|execute supervisor integration|reject/i })).not.toBeInTheDocument()
  })
})
