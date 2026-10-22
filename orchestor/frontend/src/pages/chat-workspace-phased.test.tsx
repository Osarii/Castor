import { deriveDefaultPhaseId, derivePhasedPlannedAgents } from "./chat-workspace"
import { describe, expect, it, vi, beforeEach, afterEach } from "vitest"
import { render, screen, act, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { MemoryRouter } from "react-router"
import App from "@/App"
import { installCanvas, installMatchMedia } from "@/test/canvas"
import { DETAIL, OVERVIEW, SESSION_ID, mockApi } from "@/test/api-mock"
import { api } from "@/lib/api"

vi.mock("@/components/workspace/dag-view", () => ({
  default: () => <div data-testid="dag-mock" />,
}))

class MockEventSource {
  static instances: MockEventSource[] = []
  onmessage: ((event: MessageEvent) => void) | null = null
  onerror: (() => void) | null = null
  url: string

  constructor(url: string) {
    this.url = url
    MockEventSource.instances.push(this)
  }

  emit(event: unknown) {
    this.onmessage?.({ data: JSON.stringify(event) } as MessageEvent)
  }

  close() {}
}

const at = (path: string) => {
  installCanvas(null)
  installMatchMedia(false)
  return render(
    <MemoryRouter initialEntries={[path]}>
      <App />
    </MemoryRouter>,
  )
}

const workspaceRoutes = () => ({
  "GET /api/overview": () => ({ body: OVERVIEW }),
  [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
  "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
  "GET /api/mission/readiness": () => ({ body: {
    enabled: false, implementers: ["codex"], single_enabled: true, phased_planner_enabled: true,
    implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
    implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
    engine_generic_isolation: OVERVIEW.isolation,
  } }),
})

describe("F7 Phased Dock and Mode", () => {
  beforeEach(() => {
    MockEventSource.instances = []
    sessionStorage.clear()
    vi.stubGlobal("EventSource", MockEventSource)
  })

  afterEach(() => {
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
    sessionStorage.clear()
  })

  it("muestra el rechazo del plan con motivo y sin una tira de fases vacía", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-rejected")
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({ body: {
        enabled: true, implementers: ["codex"], single_enabled: true, phased_planner_enabled: true,
        implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
        implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
        engine_generic_isolation: OVERVIEW.isolation,
      } }),
    })
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]
    act(() => {
      es.emit({ id: 1, type: "run_started", mode: "phased" })
      es.emit({ id: 2, type: "phased_plan_rejected", reason: "PATH_NOT_ALLOWED" })
      es.emit({ id: 3, type: "run_finished", status: "FAILED", result: { mode: "phased", mission_reason: "PATH_NOT_ALLOWED", phases: [] } })
    })
    expect(await screen.findByText("plan rechazado · PATH_NOT_ALLOWED")).toBeInTheDocument()
    expect(screen.getByText("PATH_NOT_ALLOWED", { selector: "header span" })).toBeInTheDocument()
    expect(screen.getByText("FAILED", { selector: "[data-stage]" })).toBeInTheDocument()
    expect(screen.queryByLabelText("Tira de fases")).toBeNull()
    expect(document.body.textContent).not.toContain("undefined")
  })

  it("muestra la ruta y el límite del statement cuando el validador rechaza el plan", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-statement-rejected")
    mockApi({
      ...workspaceRoutes(),
      "GET /api/mission/readiness": () => ({ body: {
        enabled: true, implementers: ["codex"], single_enabled: true, phased_planner_enabled: true,
        implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
        implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
        engine_generic_isolation: OVERVIEW.isolation,
      } }),
    })
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    act(() => {
      const es = MockEventSource.instances[0]
      es.emit({ id: 1, type: "run_started", mode: "phased" })
      es.emit({ id: 2, type: "phased_plan_rejected", reason: "PLAN_INVALID", detail: {
        reason: "PLAN_INVALID", path: "phases[0].objectives[0].statement",
        cause: { reason: "STATEMENT", path: "phases[0].objectives[0].statement" },
      } })
      es.emit({ id: 3, type: "run_finished", status: "FAILED", result: { mode: "phased", mission_reason: "PHASED_PROPOSAL_INVALID", phases: [] } })
    })
    const detail = "PLAN_INVALID · phases[0].objectives[0].statement: STATEMENT (máx. 300 caracteres)"
    expect(await screen.findByText(`plan rechazado · ${detail}`)).toBeInTheDocument()
    expect(screen.getByText(detail, { selector: "header span" })).toBeInTheDocument()
    expect(screen.queryByLabelText("Tira de fases")).toBeNull()
  })

  it("mantiene seis fases visibles en una tira con desplazamiento horizontal", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-six-phases")
    mockApi(workspaceRoutes())
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const phases = Array.from({ length: 6 }, (_, index) => ({
      id: `phase-${index + 1}`, title: `Layer ${index + 1}`,
      depends_on: index ? [`phase-${index}`] : [],
      limits: { max_provider_invocations: 3 },
    }))
    act(() => MockEventSource.instances[0].emit({ id: 1, type: "phased_plan_proposed", phases, plan_sha256: "a".repeat(64) }))
    const strip = await screen.findByLabelText("Fases del plan")
    expect(strip).toHaveClass("overflow-x-auto")
    for (let index = 0; index < 6; index++) {
      expect(screen.getByRole("button", { name: `Fase ${index + 1}, Layer ${index + 1}: en espera` })).toHaveClass("shrink-0")
    }
  })

  it("F10 muestra instalaciones y solicitudes pendientes en el detalle de fase", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-dependencies")
    sessionStorage.setItem(`orchestor_dock_${SESSION_ID}`, "true")
    mockApi(workspaceRoutes())
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    act(() => {
      const es = MockEventSource.instances[0]
      es.emit({ id: 1, type: "phased_plan_proposed", phases: [{ id: "backend", title: "Backend", depends_on: [], objectives: [], limits: { max_provider_invocations: 3 } }] })
      es.emit({ id: 2, type: "phase_started", phase_id: "backend", title: "Backend", max_provider_invocations: 3 })
      es.emit({ id: 3, type: "phase_completed", phase_id: "backend", status: "VERIFIED", dependency_installations: [
        { package_root: "backend/", package_count: 2, lockfile_sha256: "a".repeat(64) },
      ], dependency_requests: [{ name: "future-package", version: "2.3.4", package_root: "backend/", reason: "API" }] })
    })
    const dock = await screen.findByLabelText("Tira de fases")
    expect(within(dock).getByText(/dependencias instaladas \(2 paquetes, lockfile/)).toBeInTheDocument()
    expect(within(dock).getByText("Pendientes de aprobación del operador")).toBeInTheDocument()
    expect(within(dock).getByText(/future-package@2.3.4/)).toBeInTheDocument()
  })

  it("opcion Por fases deshabilitada sin phased_enabled", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: false,
          phased_planner_enabled: false,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)

    const phasedRadio = await screen.findByRole("radio", { name: /Por fases/ })
    expect(phasedRadio).toBeDisabled()
  })

  it("opcion Por fases habilitada cuando phased_enabled es true", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)

    const phasedRadio = await screen.findByRole("radio", { name: /Por fases/ })
    expect(phasedRadio).toBeEnabled()
    await userEvent.click(phasedRadio)
    expect(phasedRadio).toBeChecked()
    expect(sessionStorage.getItem(`orchestor_mode_${SESSION_ID}`)).toBe("phased")
  })

  it("los modos que no son phased renderizan el dock como antes", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "mission")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-mission-1")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)

    await screen.findByRole("radio", { name: /^Misión/ })
    const es = MockEventSource.instances[0]
    expect(es).toBeDefined()

    act(() => {
      es.emit({ id: 1, type: "run_started", mode: "mission", at: "2026-10-20T12:00:00.000Z" })
      es.emit({ id: 2, type: "provider_started", agent: "codex", role: "implementer", at: "2026-10-20T12:00:01.000Z" })
    })

    // The dock should render "Traza de la misión"
    expect(await screen.findByLabelText("Traza de la misión")).toBeInTheDocument()
    expect(screen.queryByLabelText("Tira de fases")).toBeNull()
  })

  it("tira de fases: estados y aria-label", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-1")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })

    const es = MockEventSource.instances[0]
    expect(es).toBeDefined()

    act(() => {
      es.emit({
        id: 1,
        type: "plan_created",
        plan: {
          schema: "orchestor.phased-plan/v1",
          phases: [
            { id: "p1", title: "Setup", depends_on: [] },
            { id: "p2", title: "Frontend", depends_on: ["p1"] },
            { id: "p3", title: "Backend", depends_on: ["p2"] },
          ],
        },
        at: "2026-10-20T12:00:00.000Z",
      })
      es.emit({
        id: 2,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup",
        depends_on: [],
        base_sha: "111111112222222233333333",
        max_provider_invocations: 10,
        invocations_before: 0,
        at: "2026-10-20T12:00:01.000Z",
      })
      es.emit({
        id: 3,
        type: "phase_completed",
        phase_id: "p1",
        status: "VERIFIED",
        provider_invocations: 4,
        at: "2026-10-20T12:00:05.000Z",
      })
      es.emit({
        id: 4,
        type: "phase_started",
        phase_id: "p2",
        title: "Frontend",
        depends_on: ["p1"],
        base_sha: "222222223333333344444444",
        max_provider_invocations: 15,
        invocations_before: 4,
        at: "2026-10-20T12:00:06.000Z",
      })
    })

    // Dock should be present
    expect(await screen.findByLabelText("Tira de fases")).toBeInTheDocument()

    // Segments with proper aria-labels
    const seg1 = screen.getByRole("button", { name: "Fase 1, Setup: verificada" })
    const seg2 = screen.getByRole("button", { name: "Fase 2, Frontend: en curso" })
    const seg3 = screen.getByRole("button", { name: "Fase 3, Backend: en espera" })

    expect(seg1).toBeInTheDocument()
    expect(seg2).toBeInTheDocument()
    expect(seg3).toBeInTheDocument()

    // Default selected should be Phase 2 (running)
    expect(seg2).toHaveAttribute("aria-pressed", "true")
    expect(seg1).toHaveAttribute("aria-pressed", "false")
    expect(seg3).toHaveAttribute("aria-pressed", "false")

    // Right side shows used / budget
    expect(screen.getByText(/inv\./)).toBeInTheDocument()
  })

  it("seleccion de fase: filtra los spans y cambia el detalle", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-2")
    sessionStorage.setItem(`orchestor_dock_${SESSION_ID}`, "true")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    act(() => {
      es.emit({
        id: 1,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup Phase",
        depends_on: [],
        objectives: [{ id: "obj-1", statement: "Instalar dependencias" }],
        base_sha: "aaaa1111bbbb2222cccc3333",
        max_provider_invocations: 5,
        invocations_before: 0,
        at: "2026-10-20T12:00:00.000Z",
      })
      es.emit({
        id: 2,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p1",
        at: "2026-10-20T12:00:01.000Z",
      })
      es.emit({
        id: 3,
        type: "provider_completed",
        agent: "codex",
        role: "implementer",
        at: "2026-10-20T12:00:03.000Z",
      })
      es.emit({
        id: 4,
        type: "phase_completed",
        phase_id: "p1",
        status: "VERIFIED",
        base_sha: "aaaa1111bbbb2222cccc3333",
        candidate_sha: "dddd4444eeee5555ffff6666",
        objectives: [{ id: "obj-1", verified: true, detail: "1 tests passed" }],
        provider_invocations: 2,
        at: "2026-10-20T12:00:04.000Z",
      })
      es.emit({
        id: 5,
        type: "phase_started",
        phase_id: "p2",
        title: "UI Phase",
        depends_on: ["p1"],
        objectives: [{ id: "obj-2", statement: "Crear componentes" }],
        base_sha: "dddd4444eeee5555ffff6666",
        max_provider_invocations: 10,
        invocations_before: 2,
        at: "2026-10-20T12:00:05.000Z",
      })
      es.emit({
        id: 6,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p2",
        at: "2026-10-20T12:00:06.000Z",
      })
    })

    // Default selected should be running phase (p2)
    expect(await screen.findByText("Crear componentes")).toBeInTheDocument()
    expect(screen.getByRole("button", { name: "Fase 2, UI Phase: en curso" })).toHaveAttribute("aria-pressed", "true")

    // Click on Phase 1
    const seg1 = screen.getByRole("button", { name: "Fase 1, Setup Phase: verificada" })
    await userEvent.click(seg1)

    // Now Phase 1 is selected and shows its objectives and details
    expect(seg1).toHaveAttribute("aria-pressed", "true")
    expect(screen.getByText("Instalar dependencias")).toBeInTheDocument()
    expect(screen.getByText("1 tests passed")).toBeInTheDocument()

    // Short hash 8...6 check
    expect(screen.getByText(/aaaa1111…cc3333 → dddd4444…ff6666/)).toBeInTheDocument()
  })

  it("persistencia del dock en sessionStorage", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-3")
    sessionStorage.setItem(`orchestor_dock_${SESSION_ID}`, "false")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    act(() => {
      es.emit({
        id: 1,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup",
        depends_on: [],
        at: "2026-10-20T12:00:00.000Z",
      })
    })

    // Dock is initially folded because sessionStorage had "false"
    const toggleBtn = await screen.findByRole("button", { name: "Desplegar detalle de fases" })
    expect(toggleBtn).toHaveAttribute("aria-expanded", "false")
    expect(screen.queryByText("Objetivos")).toBeNull()

    // Toggle open
    await userEvent.click(toggleBtn)
    expect(sessionStorage.getItem(`orchestor_dock_${SESSION_ID}`)).toBe("true")
    expect(screen.getByRole("button", { name: "Plegar detalle de fases" })).toHaveAttribute("aria-expanded", "true")
    expect(screen.getByText("Objetivos")).toBeInTheDocument()

    // Toggle folded again
    await userEvent.click(screen.getByRole("button", { name: "Plegar detalle de fases" }))
    expect(sessionStorage.getItem(`orchestor_dock_${SESSION_ID}`)).toBe("false")
    expect(screen.queryByText("Objetivos")).toBeNull()
  })

  it("apertura automatica al pasar a FAILED y no vuelve a abrirse tras plegarlo", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-4")
    sessionStorage.setItem(`orchestor_dock_${SESSION_ID}`, "false")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    // Starts running while folded
    act(() => {
      es.emit({
        id: 1,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup",
        depends_on: [],
        at: "2026-10-20T12:00:00.000Z",
      })
    })

    const toggleBtn = await screen.findByRole("button", { name: "Desplegar detalle de fases" })
    expect(toggleBtn).toHaveAttribute("aria-expanded", "false")

    // Phase 1 fails
    act(() => {
      es.emit({
        id: 2,
        type: "phase_completed",
        phase_id: "p1",
        status: "FAILED",
        reason: "SYNTAX_ERROR",
        objectives: [],
        at: "2026-10-20T12:00:02.000Z",
      })
    })

    // Dock auto-opens on FAILED!
    expect(await screen.findByRole("button", { name: "Plegar detalle de fases" })).toHaveAttribute("aria-expanded", "true")
    expect(screen.getByText("SYNTAX_ERROR")).toBeInTheDocument()

    // User folds the dock
    await userEvent.click(screen.getByRole("button", { name: "Plegar detalle de fases" }))
    expect(screen.getByRole("button", { name: "Desplegar detalle de fases" })).toHaveAttribute("aria-expanded", "false")

    // Another event arrives (e.g. run finished)
    act(() => {
      es.emit({
        id: 3,
        type: "run_finished",
        status: "FAILED",
        at: "2026-10-20T12:00:03.000Z",
      })
    })

    // Dock must NOT re-open automatically
    expect(screen.getByRole("button", { name: "Desplegar detalle de fases" })).toHaveAttribute("aria-expanded", "false")
    expect(screen.queryByText("Objetivos")).toBeNull()
  })

  it("Point 2, 4, 8: cuenta 3 invocaciones en curso, contexto desconocido muestra — y dot verificado usa bg-ok", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-inv")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    act(() => {
      es.emit({
        id: 1,
        type: "run_started",
        mode: "phased",
        at: "2026-10-20T12:00:00.000Z",
      })
      es.emit({
        id: 2,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup",
        depends_on: [],
        objectives: [{ id: "obj-1", statement: "Instalar deps" }],
        max_provider_invocations: 5,
        at: "2026-10-20T12:00:01.000Z",
      })
      es.emit({
        id: 3,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p1",
        at: "2026-10-20T12:00:02.000Z",
      })
      es.emit({
        id: 4,
        type: "phase_completed",
        phase_id: "p1",
        status: "VERIFIED",
        objectives: [{ id: "obj-1", verified: true, detail: "Deps ok" }],
        provider_invocations: 1,
        at: "2026-10-20T12:00:03.000Z",
      })
      es.emit({
        id: 5,
        type: "phase_started",
        phase_id: "p2",
        title: "UI Implementation",
        depends_on: ["p1"],
        objectives: [{ id: "obj-2", statement: "Construir vistas" }],
        max_provider_invocations: 5,
        at: "2026-10-20T12:00:04.000Z",
      })
      // 3 provider_started events during running phase 2
      es.emit({
        id: 6,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p2",
        at: "2026-10-20T12:00:05.000Z",
      })
      es.emit({
        id: 7,
        type: "provider_started",
        agent: "claude",
        role: "auditor",
        phase: "p2",
        at: "2026-10-20T12:00:06.000Z",
      })
      es.emit({
        id: 8,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p2",
        at: "2026-10-20T12:00:07.000Z",
      })
    })

    // Phase 2 is running and selected by default
    expect(await screen.findByText("UI Implementation")).toBeInTheDocument()

    // Point 2: Detail shows 3 / 5 usadas (not 0 / 5)
    expect(screen.getByText("3 / 5 usadas")).toBeInTheDocument()

    // Point 4: Context is unknown during running phase: shows "—", never "0 B"
    const contextSection = screen.getByText("Contexto recibido").parentElement!
    expect(contextSection).toHaveTextContent("—")
    expect(contextSection).not.toHaveTextContent("0 B")

    // Switch to Phase 1 (verified objective)
    const p1Btn = screen.getByRole("button", { name: /Fase 1, Setup: verificada/ })
    await userEvent.click(p1Btn)

    // Point 8: verified objective dot uses bg-ok, not bg-emerald-400
    const verifiedDot = screen.getByTitle("Verificado")
    expect(verifiedDot.className).toContain("bg-ok")
    expect(verifiedDot.className).not.toContain("bg-emerald-400")
  })

  it("Point 3: al terminar con fallo queda seleccionada la fase fallida (no la ultima no iniciada)", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-fail")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    act(() => {
      es.emit({
        id: 1,
        type: "plan_created",
        plan: {
          schema: "orchestor.phased-plan/v1",
          phases: [
            { id: "p1", title: "Setup Inicial", depends_on: [] },
            { id: "p2", title: "Dominio y Lógica", depends_on: ["p1"] },
            { id: "p3", title: "Vistas Finales", depends_on: ["p2"] },
          ],
        },
        at: "2026-10-20T12:00:00.000Z",
      })
      es.emit({
        id: 2,
        type: "phase_started",
        phase_id: "p1",
        title: "Setup Inicial",
        objectives: [{ id: "o1", statement: "Init" }],
        at: "2026-10-20T12:00:01.000Z",
      })
      es.emit({
        id: 3,
        type: "phase_completed",
        phase_id: "p1",
        status: "VERIFIED",
        objectives: [{ id: "o1", verified: true }],
        at: "2026-10-20T12:00:02.000Z",
      })
      es.emit({
        id: 4,
        type: "phase_started",
        phase_id: "p2",
        title: "Dominio y Lógica",
        objectives: [{ id: "o2", statement: "Lógica de negocio" }],
        at: "2026-10-20T12:00:03.000Z",
      })
      es.emit({
        id: 5,
        type: "phase_completed",
        phase_id: "p2",
        status: "FAILED",
        reason: "BROKEN_TESTS",
        objectives: [{ id: "o2", verified: false, detail: "Tests failed" }],
        at: "2026-10-20T12:00:04.000Z",
      })
      es.emit({
        id: 6,
        type: "run_finished",
        status: "FAILED",
        at: "2026-10-20T12:00:05.000Z",
      })
    })

    // On finish with failure, the failed phase (p2) MUST be selected, NOT the unstarted last phase (p3)!
    const p2Btn = await screen.findByRole("button", { name: /Fase 2, Dominio y Lógica: fallida/ })
    const p3Btn = screen.getByRole("button", { name: /Fase 3, Vistas Finales: no iniciada/ })

    expect(p2Btn).toHaveAttribute("aria-pressed", "true")
    expect(p3Btn).toHaveAttribute("aria-pressed", "false")
    expect(screen.getByText("BROKEN_TESTS")).toBeInTheDocument()
    expect(screen.getByText("Lógica de negocio")).toBeInTheDocument()
  })

  it("Point 5: panel derecho refleja los eventos de los agentes en modo phased", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-agents")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    // Initially before run: "Agentes del modo elegido" and all "en espera"
    expect(screen.getByText("Agentes del modo elegido")).toBeInTheDocument()

    // 1. Run starts and plan is created: Supervisor transitions to hecho
    act(() => {
      es.emit({ id: 1, type: "run_started", mode: "phased", at: "2026-10-20T12:00:00.000Z" })
      es.emit({ id: 2, type: "provider_started", role: "supervisor", provider: "claude", phase: "phased-planning" })
      es.emit({ id: 3, type: "plan_created", phased_plan_sha256: "plan123", at: "2026-10-20T12:00:01.000Z" })
    })

    expect(await screen.findByText("Agentes de esta ejecución")).toBeInTheDocument()
    expect(screen.getByText("hecho")).toBeInTheDocument() // supervisor done

    // 2. Implementer starts working: transitions to trabaja
    act(() => {
      es.emit({ id: 3, type: "phase_started", phase_id: "p1", at: "2026-10-20T12:00:02.000Z" })
      es.emit({ id: 4, type: "provider_started", agent: "codex", role: "implementer", phase: "p1", at: "2026-10-20T12:00:03.000Z" })
    })

    expect(await screen.findByText("trabaja")).toBeInTheDocument()

    // 3. Phase completes failed: transitions to falló
    act(() => {
      es.emit({ id: 5, type: "provider_failed", role: "implementer", provider: "codex", phase: "p1", at: "2026-10-20T12:00:04.000Z" })
      es.emit({ id: 6, type: "phase_completed", phase_id: "p1", status: "FAILED", at: "2026-10-20T12:00:04.000Z" })
      es.emit({ id: 7, type: "run_finished", status: "FAILED", at: "2026-10-20T12:00:05.000Z" })
    })

    expect(await screen.findByText("falló")).toBeInTheDocument()
  })

  it("Point 7: con la fase 2 seleccionada, los spans de la fase 1 no aparecen", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-phased-spans")

    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({
        body: {
          enabled: true,
          implementers: ["codex"],
          single_enabled: true,
          phased_enabled: true,
          implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
          implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
          engine_generic_isolation: OVERVIEW.isolation,
        },
      }),
    })

    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    const es = MockEventSource.instances[0]

    act(() => {
      es.emit({
        id: 1,
        type: "phase_started",
        phase_id: "p1",
        title: "Fase Uno",
        depends_on: [],
        at: "2026-10-20T12:00:00.000Z",
      })
      es.emit({
        id: 2,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p1-step",
        at: "2026-10-20T12:00:01.000Z",
      })
      es.emit({
        id: 3,
        type: "provider_completed",
        agent: "codex",
        role: "implementer",
        at: "2026-10-20T12:00:02.000Z",
      })
      es.emit({
        id: 4,
        type: "phase_completed",
        phase_id: "p1",
        status: "VERIFIED",
        at: "2026-10-20T12:00:03.000Z",
      })
      es.emit({
        id: 5,
        type: "phase_started",
        phase_id: "p2",
        title: "Fase Dos",
        depends_on: ["p1"],
        at: "2026-10-20T12:00:04.000Z",
      })
      es.emit({
        id: 6,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "p2-step",
        at: "2026-10-20T12:00:05.000Z",
      })
    })

    // Phase 2 is currently running and selected
    expect(await screen.findByRole("button", { name: /Fase 2, Fase Dos: en curso/ })).toHaveAttribute("aria-pressed", "true")

    // In AgentTrace, p2-step is visible and p1-step MUST NOT appear!
    expect(screen.getByText("codex · p2-step")).toBeInTheDocument()
    expect(screen.queryByText("codex · p1-step")).not.toBeInTheDocument()

    // Click Phase 1
    const p1Btn = screen.getByRole("button", { name: /Fase 1, Fase Uno: verificada/ })
    await userEvent.click(p1Btn)
    expect(p1Btn).toHaveAttribute("aria-pressed", "true")

    // Now Phase 1 is selected: p1-step is visible and p2-step MUST NOT appear!
    expect(screen.getByText("codex · p1-step")).toBeInTheDocument()
    expect(screen.queryByText("codex · p2-step")).not.toBeInTheDocument()
  })


  it("Point 3: deriveDefaultPhaseId selecciona fase en curso mientras corre, y primera failed/blocked al terminar (nunca la ultima no iniciada)", () => {
    // 1. Active run: running phase is selected
    const activeTimeline = {
      phases: [
        { id: "p1", status: "verified" },
        { id: "p2", status: "running" },
        { id: "p3", status: "waiting" },
      ],
    }
    expect(deriveDefaultPhaseId(activeTimeline, true)).toBe("p2")

    // 2. Finished run with failure: first failed or blocked is selected (NOT the last unstarted!)
    const failedTimeline = {
      phases: [
        { id: "p1", status: "verified" },
        { id: "p2", status: "failed" },
        { id: "p3", status: "not_started" },
      ],
    }
    expect(deriveDefaultPhaseId(failedTimeline, false)).toBe("p2")
    expect(deriveDefaultPhaseId(failedTimeline, false)).not.toBe("p3")

    // 3. Finished run with blocked: first blocked is selected
    const blockedTimeline = {
      phases: [
        { id: "p1", status: "verified" },
        { id: "p2", status: "blocked" },
        { id: "p3", status: "not_started" },
      ],
    }
    expect(deriveDefaultPhaseId(blockedTimeline, false)).toBe("p2")

    // 4. Finished run with all verified: last verified is selected
    const verifiedTimeline = {
      phases: [
        { id: "p1", status: "verified" },
        { id: "p2", status: "verified" },
      ],
    }
    expect(deriveDefaultPhaseId(verifiedTimeline, false)).toBe("p2")
  })

  it("Point 1: secuencia con phase_completed FAILED deja al implementador como 'falló' y nunca tres 'hecho'", () => {
    const events: any[] = [
      { id: 1, type: "run_started", mode: "phased", provider: "claude" },
      { id: 1.5, type: "provider_started", role: "supervisor", provider: "claude", phase: "phased-planning" },
      {
        id: 2,
        type: "plan_created",
        phased_plan_sha256: "7c1e89012345678901234567890123456789a09d",
        phases: [["p1"]],
        plan: { phases: [{ id: "p1", title: "Setup" }] },
      },
      { id: 3, type: "phase_started", phase_id: "p1", title: "Setup" },
      { id: 4, type: "provider_started", role: "implementer", provider: "codex", phase: "p1" },
      { id: 5, type: "provider_completed", role: "implementer", provider: "codex", phase: "p1" },
      { id: 6, type: "provider_failed", role: "implementer", provider: "codex", phase: "p1" },
      { id: 7, type: "phase_completed", phase_id: "p1", status: "FAILED", reason: "TESTS_FAILED" },
      { id: 8, type: "run_finished", status: "FAILED" },
    ]

    const agents = derivePhasedPlannedAgents(events)
    const supervisor = agents.find(a => a.role === "supervisa")
    const implementer = agents.find(a => a.role === "implementa")
    const auditor = agents.find(a => a.role === "audita")

    // El supervisor queda como 'hecho' cuando se creó el plan
    expect(supervisor?.label).toBe("hecho")
    expect(supervisor?.tone).toBe("ok")

    // El fallo pertenece al proveedor que emitió provider_failed.
    expect(implementer?.label).toBe("falló")
    expect(implementer?.tone).toBe("alert")

    // El auditor no se ejecutó.
    expect(auditor?.label).toBe("no se ejecutó")
    expect(auditor?.tone).toBe("idle")

    // Nunca tres 'hecho'
    const hechos = agents.filter(a => a.label === "hecho")
    expect(hechos).toHaveLength(1)
    expect(agents.every(a => a.label === "hecho")).toBe(false)
  })

  it("Point 1: auditor e implementador quedan 'hecho' si la fase terminó VERIFIED", () => {
    const events: any[] = [
      { id: 1, type: "run_started", mode: "phased", provider: "claude" },
      { id: 1.5, type: "provider_started", role: "supervisor", provider: "claude", phase: "phased-planning" },
      { id: 2, type: "plan_created", phased_plan_sha256: "7c1e89012345678901234567890123456789a09d", plan: { phases: [{ id: "p1", title: "Setup" }] } },
      { id: 3, type: "phase_started", phase_id: "p1", title: "Setup" },
      { id: 4, type: "provider_started", role: "implementer", provider: "codex" },
      { id: 5, type: "provider_completed", role: "implementer", provider: "codex" },
      { id: 6, type: "provider_started", role: "auditor", provider: "claude" },
      { id: 7, type: "provider_completed", role: "auditor", provider: "claude" },
      { id: 8, type: "phase_completed", phase_id: "p1", status: "VERIFIED" },
      { id: 9, type: "run_finished", status: "VERIFIED" },
    ]

    const agents = derivePhasedPlannedAgents(events)
    expect(agents.find(a => a.role === "supervisa")?.label).toBe("hecho")
    expect(agents.find(a => a.role === "implementa")?.label).toBe("hecho")
    expect(agents.find(a => a.role === "audita")?.label).toBe("hecho")
    expect(agents.every(a => a.label === "hecho")).toBe(true)
  })

  it("F8A: error 401 del planificador deja Codex y auditor sin ejecutar", () => {
    const agents = derivePhasedPlannedAgents([
      { id: 1, type: "run_started", mode: "phased" },
      { id: 2, type: "provider_started", provider: "claude", role: "supervisor", phase: "phased-planning" },
      { id: 3, type: "provider_failed", provider: "claude", role: "supervisor", phase: "phased-planning", code: "PROVIDER_AUTH_FAILED" },
      { id: 4, type: "run_finished", status: "FAILED", result: { mode: "phased", planning_invocations: 1, phase_invocations: 0 } },
    ], ["codex"])
    expect(agents.map(agent => [agent.role, agent.label])).toEqual([
      ["supervisa", "falló"], ["implementa", "no se ejecutó"], ["audita", "no se ejecutó"],
    ])
  })

  it("F8A: readiness general no presenta un implementador antes de la propuesta", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-no-plan")
    mockApi(workspaceRoutes())
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Por fases/ })
    expect(screen.getByText("por planificar")).toBeInTheDocument()
    act(() => {
      const es = MockEventSource.instances[0]
      es.emit({ id: 1, type: "run_started", mode: "phased" })
      es.emit({ id: 2, type: "provider_started", agent: "claude", role: "supervisor", phase: "phased-planning" })
      es.emit({ id: 3, type: "provider_failed", agent: "claude", role: "supervisor", phase: "phased-planning" })
      es.emit({ id: 4, type: "run_finished", status: "FAILED", result: { mode: "phased", mission_reason: "PROVIDER_AUTH_FAILED" } })
    })
    expect(screen.getAllByText("por planificar")).toHaveLength(2)
    expect(screen.queryByText("codex", { selector: "span.capitalize" })).not.toBeInTheDocument()
  })

  it("F8A: fallo de supervisor de fase no se atribuye a implementadores ni auditor", () => {
    const agents = derivePhasedPlannedAgents([
      { id: 1, type: "run_started", mode: "phased" },
      { id: 2, type: "provider_started", agent: "claude", role: "supervisor", phase: "phased-planning" },
      { id: 3, type: "phased_plan_proposed", phases: [{ assignments: [{ agent: "codex" }, { agent: "antigravity" }] }] },
      { id: 4, type: "plan_created" },
      { id: 5, type: "provider_started", agent: "claude", role: "supervisor", phase: "backend-supervisor" },
      { id: 6, type: "provider_failed", agent: "claude", role: "supervisor", phase: "backend-supervisor" },
      { id: 7, type: "run_finished", status: "FAILED" },
    ] as any[])
    expect(agents.map(agent => [agent.agent, agent.label])).toEqual([
      ["claude", "falló"], ["codex", "no se ejecutó"], ["antigravity", "no se ejecutó"], ["claude", "no se ejecutó"],
    ])
  })

  it("F8A: el fallo de un implementador no marca al otro como fallido", () => {
    const agents = derivePhasedPlannedAgents([
      { id: 1, type: "run_started", mode: "phased" },
      { id: 2, type: "phased_plan_proposed", phases: [{ assignments: [{ agent: "codex" }, { agent: "antigravity" }] }] },
      { id: 3, type: "provider_started", agent: "codex", role: "implementer" },
      { id: 4, type: "provider_failed", agent: "codex", role: "implementer" },
      { id: 5, type: "run_finished", status: "FAILED" },
    ] as any[])
    expect(agents.find(agent => agent.agent === "codex")?.label).toBe("falló")
    expect(agents.find(agent => agent.agent === "antigravity")?.label).toBe("no se ejecutó")
  })

  it("F8A: emparejar e iniciar limpia el borrador, cancelar conserva la orden", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    let starts = 0
    mockApi({ ...workspaceRoutes(),
      [`POST /api/sessions/${SESSION_ID}/runs`]: () => ++starts === 1
        ? { status: 403, body: { error: { code: "PAIRING_REQUIRED", message: "Pair first" } } }
        : { status: 202, body: { run_id: "run-paired", status: "RUNNING" } },
      "POST /api/pair": () => ({ body: { paired: true } }),
    })
    const user = userEvent.setup()
    at(`/workspace/chat/${SESSION_ID}`)
    const textarea = await screen.findByLabelText("Mensaje para ORCHESTOR")
    await screen.findByRole("radio", { name: /Por fases/ })
    await user.type(textarea, "Construye el laboratorio")
    await user.click(screen.getByRole("button", { name: "Enviar mensaje" }))
    await screen.findByText("Autorización de operador requerida para iniciar")
    expect(textarea).toHaveValue("Construye el laboratorio")
    await user.type(screen.getByLabelText("Código de operador"), "ABCD-EFGH")
    await user.click(screen.getByRole("button", { name: "Emparejar e iniciar" }))
    await waitFor(() => expect(textarea).toHaveValue(""))
    expect(starts).toBe(2)
  })

  it("F8A: cancelar el emparejamiento conserva la orden", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
    mockApi({ ...workspaceRoutes(),
      [`POST /api/sessions/${SESSION_ID}/runs`]: () => ({ status: 403, body: { error: { code: "PAIRING_REQUIRED", message: "Pair first" } } }),
    })
    const user = userEvent.setup()
    at(`/workspace/chat/${SESSION_ID}`)
    const textarea = await screen.findByLabelText("Mensaje para ORCHESTOR")
    await screen.findByRole("radio", { name: /Por fases/ })
    await user.type(textarea, "Construye el laboratorio")
    await user.click(screen.getByRole("button", { name: "Enviar mensaje" }))
    await screen.findByText("Autorización de operador requerida para iniciar")
    await user.click(screen.getByRole("button", { name: "Cancelar" }))
    expect(textarea).toHaveValue("Construye el laboratorio")
    expect(screen.queryByText("Autorización de operador requerida para iniciar")).not.toBeInTheDocument()
  })

  it("F8A: readiness pendiente muestra comprobando y desactiva Enviar", async () => {
    mockApi(workspaceRoutes())
    let resolveReadiness!: (value: Awaited<ReturnType<typeof api.missionReadiness>>) => void
    vi.spyOn(api, "missionReadiness").mockImplementation(() => new Promise(resolve => { resolveReadiness = resolve }))
    at(`/workspace/chat/${SESSION_ID}`)
    const send = await screen.findByRole("button", { name: "Enviar mensaje" })
    expect(send).toBeDisabled()
    expect(screen.getByTestId("mission-readiness")).toHaveTextContent("Comprobando disponibilidad…")
    expect(screen.queryByText("no disponible", { exact: true })).not.toBeInTheDocument()
    act(() => resolveReadiness({ ...workspaceRoutes()["GET /api/mission/readiness"]().body, single_enabled: false, phased_planner_enabled: false } as Awaited<ReturnType<typeof api.missionReadiness>>))
    await waitFor(() => expect(screen.getByTestId("mission-readiness")).toHaveTextContent("no disponible"))
  })

  it("F8A: error de readiness muestra sin respuesta", async () => {
    mockApi(workspaceRoutes())
    vi.spyOn(api, "missionReadiness").mockRejectedValue(new Error("network down"))
    at(`/workspace/chat/${SESSION_ID}`)
    await waitFor(() => expect(screen.getByTestId("mission-readiness")).toHaveTextContent("sin respuesta"))
    expect(screen.getByRole("button", { name: "Enviar mensaje" })).toBeDisabled()
  })
})
