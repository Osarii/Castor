import { describe, expect, test, vi } from "vitest"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { ChatPanel, deriveWorkflowStage, extractEvidence } from "./panels"
import type { RunEvent } from "@/lib/api"

describe("deriveWorkflowStage", () => {
  test("derives states correctly through the lifecycle", () => {
    expect(deriveWorkflowStage([])).toBeNull()

    const events: RunEvent[] = [{ id: 1, type: "run_started", provider: "codex" }]
    expect(deriveWorkflowStage(events)).toBe("RUN_CREATED")

    events.push({ id: 2, type: "plan_created" })
    expect(deriveWorkflowStage(events)).toBe("PLANNING")

    events.push({ id: 3, type: "provider_started", phase: "implementation", provider: "codex" })
    expect(deriveWorkflowStage(events)).toBe("IMPLEMENTING")

    events.push({ id: 4, type: "tests_started", phase: "implementation" })
    expect(deriveWorkflowStage(events)).toBe("TESTING")

    events.push({ id: 5, type: "provider_started", phase: "audit", provider: "claude" })
    expect(deriveWorkflowStage(events)).toBe("AUDITING")

    events.push({ id: 6, type: "audit_completed", verdict: "FAIL", findings: [{ file: "src/params.js" }] })
    expect(deriveWorkflowStage(events)).toBe("AUDITING")

    events.push({ id: 7, type: "provider_started", phase: "correction", provider: "codex" })
    expect(deriveWorkflowStage(events)).toBe("REPAIRING")

    events.push({ id: 8, type: "tests_started", phase: "final" })
    expect(deriveWorkflowStage(events)).toBe("VERIFYING")

    events.push({ id: 9, type: "run_finished", status: "VERIFIED" })
    expect(deriveWorkflowStage(events)).toBe("COMPLETED")
  })

  test("derives FAILED and CANCELLED terminal states", () => {
    expect(deriveWorkflowStage([{ id: 1, type: "run_finished", status: "FAILED" }])).toBe("FAILED")
    expect(deriveWorkflowStage([{ id: 1, type: "run_finished", status: "CANCELLED" }])).toBe("CANCELLED")
  })
})

describe("extractEvidence", () => {
  test("distinguishes approved Git changes from temporary scope violations", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex", provider_invocations: 1 },
      { id: 2, type: "provider_started", phase: "correction", provider_invocations: 2 },
      {
        id: 3,
        type: "run_finished",
        status: "VERIFIED",
        result: {
          implementer: "codex",
          auditor: "claude",
          provider_invocations: 3,
          changed_files: ["src/params.js"],
          scope_violations: [".serena/config.json"],
          audit_passed: true,
          corrections: [{ cycle: 1 }],
          tests: { final: { exit_code: 0, passed: 5, total: 5 } },
        },
      },
    ]

    const evidence = extractEvidence(events, "codex")
    expect(evidence.stage).toBe("COMPLETED")
    expect(evidence.implementer).toBe("codex")
    expect(evidence.auditor).toBe("claude")
    expect(evidence.invocations).toBe(3)
    expect(evidence.testExitCode).toBe(0)
    expect(evidence.testSummary).toBe("5/5 pasadas (exit 0)")
    expect(evidence.auditVerdict).toBe("PASS")
    expect(evidence.changedFiles).toEqual(["src/params.js"])
    expect(evidence.scopeViolations).toEqual([".serena/config.json"])
    expect(evidence.repairCount).toBe(1)
    expect(evidence.finalOutcome).toBe("VERIFIED")
  })
})

describe("ChatPanel interaction and states", () => {
  test("disables textarea while sending and clears draft immediately on submit", async () => {
    const user = userEvent.setup()
    let resolveSend: (val: boolean) => void = () => {}
    const sendPromise = new Promise<boolean>((res) => { resolveSend = res })
    const onSend = vi.fn().mockImplementation(() => sendPromise)

    const { rerender } = render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={onSend}
        sending={false}
        error={null}
        runEvents={[]}
        onCancel={vi.fn()}
        provider="codex"
        onProviderChange={vi.fn()}
      />
    )

    const textarea = screen.getByLabelText("Mensaje para ORCHESTOR")
    const submitBtn = screen.getByRole("button", { name: "Enviar mensaje" })

    await user.type(textarea, "Build feature XYZ")
    expect(textarea).toHaveValue("Build feature XYZ")

    await user.click(submitBtn)
    expect(onSend).toHaveBeenCalledWith("Build feature XYZ")
    // Draft cleared immediately
    expect(textarea).toHaveValue("")

    // When sending prop turns true
    rerender(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={onSend}
        sending={true}
        error={null}
        runEvents={[]}
        onCancel={vi.fn()}
        provider="codex"
        onProviderChange={vi.fn()}
      />
    )
    expect(textarea).toBeDisabled()
    expect(submitBtn).toBeDisabled()

    // Resolve send as true
    resolveSend(true)
  })

  test("renders evidence card when run events are present", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "provider_started", phase: "implementation", provider: "codex" },
    ]

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={true}
        error={null}
        runEvents={events}
        onCancel={vi.fn()}
        provider="codex"
        onProviderChange={vi.fn()}
      />
    )

    expect(screen.getByText("IMPLEMENTING")).toBeInTheDocument()
    expect(screen.getByText("Implementador")).toBeInTheDocument()
    expect(screen.getByText("Auditor")).toBeInTheDocument()
    expect(screen.getByLabelText("Evidencia y progreso del flujo")).toBeInTheDocument()
  })

  test("shows the provider selector only for the single-provider mode", () => {
    const props = { messages: [], objectives: [], onSend: vi.fn(), sending: false, error: null, runEvents: [] }
    const { rerender } = render(<ChatPanel {...props} mode="gravity-codex" />)
    expect(screen.queryByLabelText("Proveedor (modo de un proveedor)")).not.toBeInTheDocument()
    expect(screen.getByText("Flujo: Gravity planifica y audita · Codex implementa")).toBeInTheDocument()

    rerender(<ChatPanel {...props} mode="single" />)
    expect(screen.getByLabelText("Proveedor (modo de un proveedor)")).toBeInTheDocument()
  })
})
