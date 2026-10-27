import { describe, expect, test, vi } from "vitest"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { ChatPanel, deriveWorkflowStage, extractEvidence, phasedPlanRejection } from "./panels"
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
  test("F11B labels test network from the engine events", () => {
    const base = [{ id: 1, type: "run_started", mode: "phased" }] as RunEvent[]
    expect(extractEvidence([...base, { id: 2, type: "tests_started", test_network: "none" }], "codex").testNetwork).toBe("none")
    expect(extractEvidence([...base, { id: 2, type: "tests_started", test_network: "unix" }, { id: 3, type: "tests_completed", test_network: "unix", exit_code: 0 }], "codex").testNetwork).toBe("unix")
  })
  test("F8A: phased planning and phase events count every CLI invocation and name planned implementers", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", mode: "phased" },
      { id: 2, type: "provider_started", role: "supervisor", phase: "phased-planning", provider: "claude", invocation: 1 },
      { id: 3, type: "phased_plan_proposed", phases: [{ assignments: [{ agent: "antigravity" }], limits: { max_provider_invocations: 2 } }] },
      { id: 4, type: "provider_started", role: "supervisor", phase: "phase-supervisor", provider: "claude", invocation: 2 },
      { id: 5, type: "phase_completed", provider_invocations: 1 },
      { id: 6, type: "run_finished", status: "FAILED", result: { mode: "phased", implementer: "phased", planning_invocations: 1, phase_invocations: 1 } },
    ] as RunEvent[]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.implementer).toBe("antigravity")
    expect(evidence.invocations).toBe(2)
  })

  test("F8A: phased failure before a proposal stays por planificar", () => {
    const events = [{ id: 1, type: "run_started", mode: "phased" }, { id: 2, type: "run_finished", status: "FAILED", result: { mode: "phased", implementer: "phased" } }] as RunEvent[]
    expect(extractEvidence(events, "codex").implementer).toBe("por planificar")
  })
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
  test("F13 phased composer shows the objective length and the API's human rejection", async () => {
    const user = userEvent.setup()
    render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false}
      error={{ code: "OBJECTIVE_TOO_LONG", message: "La orden supera el máximo de 1200 caracteres." } as any} mode="phased" />)
    await user.type(screen.getByRole("textbox", { name: "Mensaje para ORCHESTOR" }), "Una orden")
    expect(screen.getByText("9/1200 caracteres")).toBeInTheDocument()
    expect(screen.getByText(/La orden supera el máximo de 1200 caracteres/)).toBeInTheDocument()
  })
  test("F11B shows the accepted test network mode", () => {
    const { rerender } = render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased"
      runEvents={[{ id: 1, type: "run_started", mode: "phased" }, { id: 2, type: "tests_started", phase: "phase-1", test_network: "unix" }] as RunEvent[]} />)
    expect(screen.getByText("pruebas: solo sockets locales")).toBeInTheDocument()
    rerender(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased"
      runEvents={[{ id: 1, type: "run_started", mode: "phased" }, { id: 2, type: "tests_started", phase: "phase-1", test_network: "none" }] as RunEvent[]} />)
    expect(screen.getByText("pruebas: sin red")).toBeInTheDocument()
  })
  test("F8A: failed planning shows authentication reason, skipped steps and formatted plan event", () => {
    render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased"
      runEvents={[
        { id: 1, type: "run_started", mode: "phased" },
        { id: 2, type: "provider_started", provider: "claude", role: "supervisor", phase: "phased-planning", invocation: 1 },
        { id: 3, type: "provider_failed", provider: "claude", role: "supervisor", code: "PROVIDER_AUTH_FAILED", error: "PROVIDER_AUTH_FAILED: Claude no tiene sesión válida" },
        { id: 4, type: "run_finished", status: "FAILED", result: { mode: "phased", mission_reason: "PROVIDER_AUTH_FAILED: Claude no tiene sesión válida", planning_invocations: 1, phase_invocations: 0 } },
      ] as RunEvent[]} />)
    expect(screen.getByText("por planificar", { selector: "span.font-semibold" })).toBeInTheDocument()
    expect(screen.getAllByText("no se ejecutó")).toHaveLength(2)
    expect(screen.getByText("1", { selector: "span" })).toBeInTheDocument()
    expect(screen.getByText(/plan rechazado · PROVIDER_AUTH_FAILED: Claude no tiene sesión válida/)).toBeInTheDocument()
  })

  test("F8A: proposed plan log includes phase count, planned invocations and short SHA", () => {
    render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased" runEvents={[
      { id: 1, type: "run_started", mode: "phased" },
      { id: 2, type: "phased_plan_proposed", plan_sha256: "12345678abcdef", phases: [
        { limits: { max_provider_invocations: 3 }, assignments: [{ agent: "codex" }] },
        { limits: { max_provider_invocations: 2 }, assignments: [{ agent: "codex" }] },
      ] },
    ] as RunEvent[]} />)
    expect(screen.getByText("plan propuesto · 2 fases · 6 invocaciones previstas · plan 12345678")).toBeInTheDocument()
  })
  test("does not label an older single run as a rejected plan", () => {
    expect(phasedPlanRejection([{ id: 1, type: "run_finished", status: "FAILED", result: { mode: "single" } }])).toBeNull()
  })

  test("finished phased run without phases explains the rejected plan", () => {
    render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased"
      runEvents={[{ id: 1, type: "run_finished", status: "FAILED", result: { mode: "phased", mission_reason: "PATH_NOT_ALLOWED" } }]} />)
    expect(screen.getByText("plan rechazado · PATH_NOT_ALLOWED")).toBeInTheDocument()
    expect(screen.getByText("FAILED", { selector: "[data-stage]" })).toBeInTheDocument()
    expect(document.body.textContent).not.toContain("undefined")
  })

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

  test("Point 1: modo phased formatea encabezado de fase en curso, lineas de eventos y nunca muestra undefined", () => {
    const events: RunEvent[] = [
      {
        id: 1,
        type: "run_started",
        mode: "phased",
        provider: "claude",
      },
      {
        id: 2,
        type: "plan_created",
        phased_plan_sha256: "7c1e89012345678901234567890123456789a09d",
        phases: [["p1"], ["p2"], ["p3"]],
        plan: {
          phases: [
            { id: "p1", title: "Backend core" },
            { id: "p2", title: "Pantalla de usuarios" },
            { id: "p3", title: "Integración final" },
          ],
        },
      },
      {
        id: 3,
        type: "phase_started",
        phase_id: "p1",
        title: "Backend core",
      },
      {
        id: 4,
        type: "phase_completed",
        phase_id: "p1",
        title: "Backend core",
        status: "VERIFIED",
      },
      {
        id: 5,
        type: "phase_started",
        phase_id: "p2",
        title: "Pantalla de usuarios",
      },
    ]

    const { container } = render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={true}
        error={null}
        runEvents={events}
        mode="phased"
        provider="codex"
      />
    )

    // 1. Header shows running phase "Fase 2/3 · Pantalla de usuarios"
    expect(screen.getByText("Fase 2/3 · Pantalla de usuarios")).toBeInTheDocument()

    // 2. Lines formatting:
    // plan_created -> "plan por fases · 3 fases · plan 7c1e…a09d"
    expect(screen.getByText(/plan por fases · 3 fases · plan 7c1e…a09d/)).toBeInTheDocument()
    // phase_started -> "fase 2 · Pantalla de usuarios · inicio"
    expect(screen.getByText(/fase 2 · Pantalla de usuarios · inicio/)).toBeInTheDocument()
    // phase_completed -> "fase 1 · Backend core · VERIFIED"
    expect(screen.getByText(/fase 1 · Backend core · VERIFIED/)).toBeInTheDocument()

    // 3. Absolute rule: in no mode may the text "undefined" appear!
    expect(container.textContent).not.toContain("undefined")
  })

  test("Point 2: plan_created sin repository_root ni allowed_paths omite tramos ausentes y no muestra undefined", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "plan_created", schema: "orchestor.plan/v2" },
    ]

    const { container } = render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={true}
        error={null}
        runEvents={events}
        provider="codex"
      />
    )

    expect(screen.getByText("plan_created")).toBeInTheDocument()
    expect(container.textContent).not.toContain("undefined")
    expect(container.textContent).not.toContain("alcance")
  })

  test("F10 formats installed dependency evidence and installation failures", () => {
    render(<ChatPanel messages={[]} objectives={[]} onSend={vi.fn()} sending={false} error={null} mode="phased" provider="codex"
      runEvents={[
        { id: 1, type: "dependencies_installed", package_root: "backend/", package_count: 12, lockfile_sha256: "a".repeat(64) },
        { id: 2, type: "phase_completed", phase_id: "backend", status: "FAILED", reason: "DEPENDENCY_INSTALL_FAILED" },
      ]} />)
    expect(screen.getByText(/dependencias instaladas \(12 paquetes, lockfile aaaaaaaa\)/)).toBeInTheDocument()
    expect(screen.getByText(/falló la instalación de dependencias/)).toBeInTheDocument()
  })
  test("G5: FS1 reproducido - audit_completed REPAIR -> repair-1 -> audit_completed REPAIR -> run_finished FAILED", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", mode: "phased", provider: "claude" },
      { id: 2, type: "audit_completed", verdict: "REPAIR", findings: [{ file: "src/main.ts", severity: "blocking" }] },
      { id: 3, type: "provider_started", phase: "repair-1", provider: "codex" },
      { id: 4, type: "audit_completed", verdict: "REPAIR", findings: [{ file: "src/main.ts", severity: "blocking" }] },
      { id: 5, type: "run_finished", status: "FAILED", result: { mode: "phased" } },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.auditVerdict).toBe("REPAIR")
    expect(evidence.repairCount).toBe(1)
    expect(evidence.blockingCount).toBe(1)
    expect(evidence.advisoryCount).toBe(0)

    const { container } = render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={events}
        mode="phased"
      />
    )
    expect(screen.getByText(/No aprobada \(reparaciones agotadas\)/)).toBeInTheDocument()
    const correctionRow = screen.getByText("Iteraciones de corrección:").closest("div")
    expect(correctionRow).toHaveTextContent("Iteraciones de corrección: 1")
    expect(container.textContent).not.toContain("Pendiente")
  })

  test("G5: PASS con advisory muestra Aprobada (0 bloqueantes, 2 de estilo)", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      {
        id: 2,
        type: "audit_completed",
        verdict: "PASS",
        findings: [{ severity: "advisory" }, { severity: "advisory" }],
      },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.auditVerdict).toBe("PASS")
    expect(evidence.blockingCount).toBe(0)
    expect(evidence.advisoryCount).toBe(2)

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={events}
      />
    )
    const badge = screen.getByText("Aprobada (0 bloqueantes, 2 de estilo)")
    expect(badge).toBeInTheDocument()
    expect(badge).toHaveClass("text-ok")
  })

  test("G5: BLOCK muestra Bloqueada con estilo text-alert", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "audit_completed", verdict: "BLOCK", findings: [] },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.auditVerdict).toBe("BLOCK")

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={events}
      />
    )
    const badge = screen.getByText("Bloqueada")
    expect(badge).toBeInTheDocument()
    expect(badge).toHaveClass("text-alert")
  })

  test("G5: REPAIR en curso (sin run_finished) muestra Reparación pedida", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "audit_completed", verdict: "REPAIR", findings: [] },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.auditVerdict).toBe("REPAIR")

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={true}
        error={null}
        runEvents={events}
      />
    )
    const badge = screen.getByText("Reparación pedida")
    expect(badge).toBeInTheDocument()
    expect(badge).toHaveClass("text-ink")
  })

  test("G5: Formato antiguo (findings sin severity) sigue mostrando (N hallazgos)", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      {
        id: 2,
        type: "audit_completed",
        verdict: "FAIL",
        findings: [{ file: "src/a.js" }, { file: "src/b.js" }],
      },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.findingsCount).toBe(2)
    expect(evidence.blockingCount).toBe(0)
    expect(evidence.advisoryCount).toBe(0)

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={events}
      />
    )
    const badge = screen.getByText("No aprobada (2 hallazgos)")
    expect(badge).toBeInTheDocument()
    expect(badge).toHaveClass("text-alert")
  })

  test("G5: Modo single con audit_passed: true/false muestra Aprobada / No aprobada", () => {
    const passEvents: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "run_finished", status: "VERIFIED", result: { audit_passed: true } },
    ]
    const { unmount } = render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={passEvents}
      />
    )
    const passBadge = screen.getByText("Aprobada")
    expect(passBadge).toBeInTheDocument()
    expect(passBadge).toHaveClass("text-ok")
    unmount()

    const failEvents: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "run_finished", status: "FAILED", result: { audit_passed: false } },
    ]
    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={failEvents}
      />
    )
    const failBadge = screen.getByText("No aprobada")
    expect(failBadge).toBeInTheDocument()
    expect(failBadge).toHaveClass("text-alert")
  })

  test("G5: extractEvidence guarda model y effort de provider_started", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", provider: "codex" },
      { id: 2, type: "provider_started", provider: "codex", phase: "implementation", model: "claude-3-7-sonnet", effort: "high" },
    ]
    const evidence = extractEvidence(events, "codex")
    expect(evidence.model).toBe("claude-3-7-sonnet")
    expect(evidence.effort).toBe("high")
  })
  test("G5 corrección: el último audit_completed gana en veredicto y contadores de severidad tras reparación", () => {
    const events: RunEvent[] = [
      { id: 1, type: "run_started", mode: "phased", provider: "claude" },
      {
        id: 2,
        type: "audit_completed",
        verdict: "REPAIR",
        findings: [{ severity: "blocking" }, { severity: "blocking" }],
      },
      { id: 3, type: "provider_started", phase: "repair-1", provider: "codex" },
      {
        id: 4,
        type: "audit_completed",
        verdict: "PASS",
        findings: [{ severity: "advisory" }],
      },
      { id: 5, type: "run_finished", status: "VERIFIED", result: { mode: "phased" } },
    ]

    const evidence = extractEvidence(events, "codex")
    expect(evidence.auditVerdict).toBe("PASS")
    expect(evidence.blockingCount).toBe(0)
    expect(evidence.advisoryCount).toBe(1)
    expect(evidence.repairCount).toBe(1)

    render(
      <ChatPanel
        messages={[]}
        objectives={[]}
        onSend={vi.fn()}
        sending={false}
        error={null}
        runEvents={events}
        mode="phased"
      />
    )

    const badge = screen.getByText("Aprobada (0 bloqueantes, 1 de estilo)")
    expect(badge).toBeInTheDocument()
    expect(badge).toHaveClass("text-ok")
  })
})
