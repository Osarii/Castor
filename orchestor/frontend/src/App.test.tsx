import { describe, expect, it, vi } from "vitest"
import { render, screen, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { MemoryRouter } from "react-router"
import App from "@/App"
import type { ProjectView } from "@/lib/api"
import { installCanvas, installMatchMedia } from "@/test/canvas"
import { DETAIL, OVERVIEW, SESSION_ID, mockApi } from "@/test/api-mock"

// React Flow needs real layout; the DAG is covered by the Playwright smoke.
vi.mock("@/components/workspace/dag-view", () => ({
  default: ({ tasks, statuses, onSelect }: { tasks: { id: string }[]; statuses: Record<string, { status: string }>; onSelect: (id: string) => void }) => (
    <ul aria-label="dag">
      {tasks.map((t) => (
        <li key={t.id}>
          <button onClick={() => onSelect(t.id)}>
            {t.id}:{statuses[t.id].status}
          </button>
        </li>
      ))}
    </ul>
  ),
}))

const at = (path: string) => {
  installCanvas(null)
  installMatchMedia(false)
  return render(
    <MemoryRouter initialEntries={[path]}>
      <App />
    </MemoryRouter>,
  )
}

const PROJECT: ProjectView = {
  id: "demo",
  label: "Demo desechable",
  disposable: true,
  status: "AVAILABLE",
  integrity: "VERIFIED",
  repo: { name: "repo", path: "/tmp/repo", head: "b".repeat(40) },
  plan: {
    schema: "orchestor.plan/v2",
    objective: "Demostración desechable del recorrido B3.",
    tasks: [
      { id: "contrato-api", owner: "claude-code", depends_on: [], write_scope: ["contracts-demo/**"], acceptance_criteria: ["Criterio verificable."], provider: { name: "claude", model: "m" } },
      { id: "modulo-servidor", owner: "codex-cli", depends_on: ["contrato-api"], write_scope: ["src/server/**"], acceptance_criteria: ["Criterio verificable."], provider: { name: "codex", model: "m" } },
    ],
  },
  plan_hash: "a".repeat(64),
  base_sha: "b".repeat(40),
  current_sha: "b".repeat(40),
  head_matches: true,
  approved_at: null,
  revision: 0,
  tasks: { "contrato-api": { status: "PENDING", branch: null, worktree: null }, "modulo-servidor": { status: "PENDING", branch: null, worktree: null } },
  attempts: {},
  waves: [["contrato-api"], ["modulo-servidor"]],
  dag_error: null,
  receipts: [{ kind: "PROPOSAL_RECEIVED", at: "2026-10-14T00:00:00.000Z", hash: "c".repeat(64), task_id: null, attempt_id: null, plan_hash: "a".repeat(64), base_sha: "b".repeat(40), commit_sha: null }],
}

describe("routes", () => {
  it("landing shows the hero, real section anchors, the session card and the local footer", async () => {
    mockApi({ "GET /api/overview": () => ({ body: OVERVIEW }) })
    const { container } = at("/")
    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Tú das la orden. Castor dirige a los agentes.")
    const nav = screen.getByRole("navigation", { name: "Principal" })
    expect([...nav.querySelectorAll("a")].map((a) => a.getAttribute("href"))).toEqual(["/", "#como-funciona", "#estado", "#sesion"])
    for (const id of ["como-funciona", "estado", "sesion"]) expect(container.querySelector(`#${id}`)).not.toBeNull()
    expect(screen.getByRole("heading", { name: "Sesión de orquestación" })).toBeInTheDocument()
    expect(container.querySelector("footer")).toHaveTextContent("127.0.0.1 · sin nube")
    expect(container.querySelector('a[href="#"]')).toBeNull()
  })

  it("/workspace opens the chat session automatically; the old launcher has a separate route", async () => {
    const { calls } = mockApi({
      "GET /api/health": () => ({ body: { status: "OK", engine_checkpoint: "x", provider_invocations: 0 } }),
      "POST /api/sessions/open": () => ({ status: 201, body: { outcome: "CREATED", session: DETAIL.session, grants: [] } }),
      "GET /api/overview": () => ({ body: OVERVIEW }),
      "GET /api/live-projects": () => ({ body: { projects: [] } }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
    })
    const entry = at("/workspace")
    expect(await screen.findByLabelText("Mensaje para ORCHESTOR")).toBeInTheDocument()
    expect(screen.queryByText(/SIMULATED EXECUTION/)).not.toBeInTheDocument()
    expect(screen.getByRole("link", { name: "Mission Control" })).toHaveAttribute("href", `/sessions/${SESSION_ID}`)
    expect(calls.some((c) => c.url === "/api/sessions/open")).toBe(true)
    entry.unmount()
    mockApi({ "GET /api/overview": () => ({ body: OVERVIEW }) })
    at("/workspace/launcher")
    expect(screen.getByRole("heading", { name: "Mission Control" })).toBeInTheDocument()
  })

  it("unknown routes render the not-found page", () => {
    mockApi({})
    at("/nope")
    expect(screen.getByRole("heading", { name: "Esta página no existe" })).toBeInTheDocument()
  })
})

describe("Mission Control", () => {
  it("shows a validated bridge receipt as observation without task execution", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/bridge/receipts": () => ({ body: { connection: "OBSERVED", receipts: [{ request_id: "bridge-ping-001", kind: "PING", status: "RECEIVED_NO_EXECUTION", issue: 7, repository: "Osarii/orchestor-control", processed_at: "2026-10-15T12:00:00.000Z", agent_invocations: 0 }] } }),
    })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByText("bridge-ping-001")).toBeInTheDocument()
    expect(screen.getByText("Solicitud recibida; no se ejecutó ninguna tarea.")).toBeInTheDocument()
    expect(screen.getByRole("link", { name: "#7" })).toHaveAttribute("href", "https://github.com/Osarii/orchestor-control/issues/7")
    expect(screen.getByText(/agentes invocados: 0/)).toBeInTheDocument()
  })

  it("shows a JCVH proposal as unapproved, unexecuted text", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/bridge/receipts": () => ({ body: { connection: "OBSERVED", receipts: [{ request_id: "jcvh-f3-001", kind: "TASK_PROPOSAL", project: "jcvh", objective: "<img src=x onerror=alert(1)>", requested_owner: "codex", status: "RECEIVED_PENDING_OPERATOR_REVIEW", issue: 4, repository: "Osarii/orchestor-control", processed_at: "2026-10-15T16:00:00.000Z", agent_invocations: 0 }] } }),
    })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByText("PROPUESTA RECIBIDA — NO APROBADA — NO EJECUTADA")).toBeInTheDocument()
    expect(screen.getByText((_, element) => element?.textContent === "Proyecto indicado: jcvh · propietario solicitado: codex")).toBeInTheDocument()
    expect(screen.getByText((_, element) => element?.textContent === "Objetivo: <img src=x onerror=alert(1)>")).toBeInTheDocument()
    expect(document.querySelector("img")).toBeNull()
    expect(screen.getByText(/agentes invocados: 0/)).toBeInTheDocument()
  })

  it("requires an explicit promotion review and confirmation without offering execution", async () => {
    const proposal = { request_id: "jcvh-f3-001", kind: "TASK_PROPOSAL" as const, project: "jcvh" as const, objective: "Preparar un borrador supervisado para JCVH.", requested_owner: "codex" as const, status: "RECEIVED_PENDING_OPERATOR_REVIEW" as const, issue: 4, repository: "Osarii/orchestor-control" as const, processed_at: "2026-10-15T16:00:00.000Z", agent_invocations: 0 as const }
    const draft = { id: "draft-1", revision: 1, source_kind: "bridge_task_promotion" as const, objective: proposal.objective, specification: "", status: "NEEDS_INPUT" as const, requirements: [], gaps: [], plan: null, plan_sha: null, source_sha: "a".repeat(64), receipt_hash: "b".repeat(64), project_id: "jcvh", base_sha: "c".repeat(40), created_at: "2026-10-15T16:00:00.000Z", requested_by: "browser", confirmed_by: null }
    const { calls } = mockApi({
      "GET /api/overview": () => ({ body: { ...OVERVIEW, projects: [{ id: "jcvh", label: "JCVH copy", status: "AVAILABLE", approved: false, task_count: 1, integrity: "VERIFIED" }] } }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: { ...DETAIL, session: { ...DETAIL.session, project_id: "jcvh" }, project: { ...PROJECT, id: "jcvh", label: "JCVH copy" } } }),
      "GET /api/bridge/receipts": () => ({ body: { connection: "OBSERVED", receipts: [proposal] } }),
      [`POST /api/sessions/${SESSION_ID}/task-promotions/select`]: () => ({ status: 201, body: { receipt: proposal, receipt_hash: "b".repeat(64), provider_invocations: 0 } }),
      [`POST /api/sessions/${SESSION_ID}/task-promotions/prepare`]: () => ({ status: 201, body: { draft, provider_invocations: 0 } }),
    })
    at(`/sessions/${SESSION_ID}`)
    await userEvent.click(await screen.findByRole("button", { name: "Preparar tarea para revisión" }))
    expect(await screen.findByText("Revisión de promoción")).toBeInTheDocument()
    expect(screen.getByText(/No aprueba ni ejecuta nada/)).toBeInTheDocument()
    await userEvent.click(screen.getByRole("button", { name: "Confirmar preparación del borrador" }))
    expect(calls.filter((call) => call.url.includes("task-promotions")).map((call) => call.url)).toEqual([`/api/sessions/${SESSION_ID}/task-promotions/select`, `/api/sessions/${SESSION_ID}/task-promotions/prepare`])
    expect(calls.some((call) => call.method === "POST" && call.url.includes("/supervised"))).toBe(false)
  })

  it("shows an honest empty Bridge Inbox and a recoverable API error", async () => {
    mockApi({ "GET /api/overview": () => ({ body: OVERVIEW }), [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }), "GET /api/bridge/receipts": () => ({ status: 500, body: { error: { code: "BRIDGE_UNAVAILABLE", message: "No disponible" } } }) })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByText("No se pudo leer la bandeja. Usa «Recargar» para reintentar.")).toBeInTheDocument()
    expect(screen.getByRole("alert")).toHaveTextContent("BRIDGE_UNAVAILABLE")
  })

  it("shows honest empty states and blocked inference for a session without a project", async () => {
    mockApi({ "GET /api/overview": () => ({ body: OVERVIEW }), [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }) })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByText("Permisos concedidos: ninguno")).toBeInTheDocument()
    expect(screen.getByText(/No hay proyectos desechables registrados/)).toBeInTheDocument()
    expect(screen.getByText("npm run demo:project")).toBeInTheDocument()
    expect(screen.getByText(/Esta sesión no tiene proyecto/)).toBeInTheDocument()
    expect(screen.getByText(/Selecciona un proyecto para ver qué decisiones esperan/)).toBeInTheDocument()
    expect(screen.getByText("No hay recibos del puente observados todavía.")).toBeInTheDocument()
    expect(screen.getAllByText(/Lanzador genérico B2 no disponible/)).toHaveLength(2)
    expect(screen.getAllByText("Cuenta del proveedor: no verificada por ORCHESTOR.")).toHaveLength(2)
    expect(screen.getByRole("link", { name: /Portada/ })).toHaveAttribute("href", "/")
  })

  it("starts a real chat run and renders its streamed verified result", async () => {
    const reply = "Ejecución VERIFIED. Proveedores: codex → claude. Pruebas finales: PASS. Auditoría: PASS."
    const stored = { messages: [] as typeof DETAIL.messages, objectives: [] as typeof DETAIL.objectives }
    const { calls } = mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: { ...DETAIL, ...stored } }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "project-test", label: "Test project", status: "AVAILABLE", repo_root: "/tmp/project" }] } }),
      [`POST /api/sessions/${SESSION_ID}/runs`]: () => {
        const messages = [
          { seq: 1, role: "user" as const, text: "Construye JCVH", created_at: "x" },
          { seq: 2, role: "orchestor" as const, text: reply, created_at: "x" },
        ]
        const objective = { seq: 1, text: "Construye JCVH", status: "RECORDED_AWAITING_DIRECTOR", created_at: "x" }
        stored.messages = messages
        stored.objectives = [objective]
        return { status: 202, body: { run_id: "run-1", status: "RUNNING" } }
      },
    })
    vi.stubGlobal("EventSource", class {
      onmessage: ((event: MessageEvent) => void) | null = null
      onerror: (() => void) | null = null
      constructor() { window.setTimeout(() => this.onmessage?.({ data: JSON.stringify({ id: 1, type: "run_finished", status: "VERIFIED" }) } as MessageEvent), 0) }
      close() {}
    })
    at(`/workspace/chat/${SESSION_ID}`)
    const input = await screen.findByLabelText("Mensaje para ORCHESTOR")
    await userEvent.selectOptions(screen.getByLabelText("Proveedor (modo de un proveedor)"), "claude")
    await userEvent.type(input, "Construye JCVH{Enter}")
    const log = screen.getByRole("list", { name: "Historial del chat" })
    expect(await within(log).findByText(/Ejecución VERIFIED/)).toBeInTheDocument()
    expect(within(log).getByText("Construye JCVH")).toBeInTheDocument()
    expect(screen.getByText("1 objetivo(s) guardado(s)")).toBeInTheDocument()
    expect(input).toHaveValue("")
    expect(JSON.parse(String(calls.find((c) => c.method === "POST" && c.url.endsWith("/runs"))!.init?.body))).toEqual({ text: "Construye JCVH", project_id: "project-test", provider: "claude" })
    vi.unstubAllGlobals()
  })

  it("disables single mode when the API says it is unavailable", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "single")
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "project-test", label: "Test", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({ body: { enabled: false, implementers: [], codex_home_isolated: false, single_enabled: false, single_codex_home_isolated: false, implementer_containment: { codex: "UNAVAILABLE", claude: "UNAVAILABLE" }, implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" }, engine_generic_isolation: OVERVIEW.isolation, agy_keychain_cli: false, operator_auth: "PAIRING_CODE", max_repairs: 2, preflight: "DISABLED", gravity_codex_preflight: "NOT_AVAILABLE", s0: null, provider_invocations: 0 } }),
    })
    at(`/workspace/chat/${SESSION_ID}`)
    expect(await screen.findByRole("radio", { name: /Un proveedor/ })).toBeDisabled()
    expect(await screen.findByText(/No hay modos de ejecución disponibles/)).toBeInTheDocument()
    expect(screen.getAllByRole("radio", { name: /Un proveedor|Misión|Gravity → Codex/ }).every(radio => !(radio as HTMLInputElement).checked)).toBe(true)
    await userEvent.type(screen.getByLabelText("Mensaje para ORCHESTOR"), "Add the feature")
    expect(screen.getByRole("button", { name: "Enviar mensaje" })).toBeDisabled()
    expect(sessionStorage.getItem(`orchestor_mode_${SESSION_ID}`)).toBeNull()
  })

  it("moves a saved single order to the first available mode", async () => {
    sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "single")
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "project-test", label: "Test", status: "AVAILABLE" }] } }),
      "GET /api/mission/readiness": () => ({ body: { enabled: true, implementers: ["codex"], codex_home_isolated: true, single_enabled: false, single_codex_home_isolated: false, implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" }, implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" }, engine_generic_isolation: OVERVIEW.isolation, agy_keychain_cli: false, operator_auth: "PAIRING_CODE", max_repairs: 2, preflight: "READY", gravity_codex_preflight: "READY", s0: null, provider_invocations: 0 } }),
    })
    at(`/workspace/chat/${SESSION_ID}`)
    await vi.waitFor(() => expect(screen.getByRole("radio", { name: /^Misión/ })).toBeChecked())
    expect(screen.getByRole("radio", { name: /Un proveedor/ })).toBeDisabled()
    expect(screen.getByRole("radio", { name: /Un proveedor/ })).not.toBeChecked()
    expect(sessionStorage.getItem(`orchestor_mode_${SESSION_ID}`)).toBe("mission")
    await userEvent.type(screen.getByLabelText("Mensaje para ORCHESTOR"), "Add the feature")
    expect(screen.getByRole("button", { name: "Enviar mensaje" })).toBeEnabled()
    sessionStorage.removeItem(`orchestor_mode_${SESSION_ID}`)
  })

  it("shows separate LiveRunner and generic-launcher states in the Motor panel", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [] } }),
    })
    at(`/workspace/chat/${SESSION_ID}`)
    await screen.findByRole("radio", { name: /Un proveedor/ })
    await userEvent.click(screen.getByRole("button", { name: "Mostrar panel de agentes" }))
    expect(screen.getByText(/codex · contención/i)).toBeInTheDocument()
    expect(screen.getByText(/claude · contención/i)).toBeInTheDocument()
    expect(screen.getAllByText("perfil del SO · canario en cada ejecución")).toHaveLength(2)
    expect(screen.getByText("solo HTTPS (443) y DNS")).toHaveAttribute("data-tone", "gate")
    expect(screen.getAllByText("no disponible")).not.toHaveLength(0)
    expect(screen.getByText("Este estado no afecta a los modos de misión de LiveRunner.")).toBeInTheDocument()
    expect(screen.queryByText(/Aislamiento.*no verificado/i)).toBeNull()
  })

  it("labels the landing status as the generic B2 launcher", async () => {
    mockApi({ "GET /api/overview": () => ({ body: OVERVIEW }) })
    at("/")
    await new Promise((resolve) => setTimeout(resolve, 50))
    expect(await screen.findByText("Lanzador genérico B2")).toBeInTheDocument()
    expect(screen.getByText("No disponible · estado separado de LiveRunner")).toBeInTheDocument()
  })

  it("relaunches a pending single order after operator pairing", async () => {
    let runAttempts = 0
    const runBody = { text: "Add the feature", project_id: "project-test", provider: "codex" }
    const { calls } = mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
      "GET /api/live-projects": () => ({ body: { projects: [{ id: "project-test", label: "Test", status: "AVAILABLE" }] } }),
      [`POST /api/sessions/${SESSION_ID}/runs`]: () => ++runAttempts === 1
        ? { status: 403, body: { error: { code: "PAIRING_REQUIRED", message: "Pair first" } } }
        : { status: 202, body: { run_id: "run-paired", status: "RUNNING" } },
      "POST /api/pair": () => ({ body: { paired: true } }),
    })
    vi.stubGlobal("EventSource", class {
      onmessage: ((event: MessageEvent) => void) | null = null
      onerror: (() => void) | null = null
      constructor() { window.setTimeout(() => this.onmessage?.({ data: JSON.stringify({ id: 1, type: "run_finished", status: "VERIFIED" }) } as MessageEvent), 0) }
      close() {}
    })
    at(`/workspace/chat/${SESSION_ID}`)
    const input = await screen.findByLabelText("Mensaje para ORCHESTOR")
    await userEvent.selectOptions(screen.getByLabelText("Proveedor (modo de un proveedor)"), "codex")
    await userEvent.type(input, "Add the feature")
    await userEvent.click(screen.getByRole("button", { name: "Enviar mensaje" }))
    const code = await screen.findByLabelText("Código de operador")
    await userEvent.type(code, "ABCD-EFGH")
    await userEvent.click(screen.getByRole("button", { name: "Emparejar e iniciar" }))
    await vi.waitFor(() => expect(runAttempts).toBe(2))
    const bodies = calls.filter(call => call.method === "POST" && call.url.endsWith("/runs")).map(call => JSON.parse(String(call.init?.body)))
    expect(bodies).toEqual([runBody, runBody])
    vi.unstubAllGlobals()
  })

  it("renders the plan, keeps approval locked until pairing and inference locked by isolation", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: { ...OVERVIEW, projects: [{ id: "demo", label: "Demo desechable", status: "AVAILABLE", approved: false, task_count: 2, integrity: "VERIFIED" }] } }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: { ...DETAIL, session: { ...DETAIL.session, project_id: "demo" }, project: PROJECT } }),
    })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByText("Demostración desechable del recorrido B3.")).toBeInTheDocument()
    expect(await screen.findByRole("button", { name: "contrato-api:PENDING" })).toBeInTheDocument()
    await userEvent.click(screen.getByRole("button", { name: "contrato-api:PENDING" }))
    expect(screen.getByText("Criterios de aceptación")).toBeInTheDocument()
    expect(screen.getByText(/Sin ejecutar: las verificaciones corren en la auditoría/)).toBeInTheDocument()
    await userEvent.type(screen.getByLabelText(/para aprobar exactamente este plan/), "I_APPROVE_ORCHESTOR_PLAN")
    expect(screen.getByRole("button", { name: "Aprobar plan" })).toBeDisabled()
    expect(screen.getByRole("button", { name: "Preparar siguiente tarea" })).toBeDisabled()
    expect(screen.getAllByText("VERIFIED").length).toBeGreaterThan(0)
    expect(screen.getByText("PROPOSAL_RECEIVED")).toBeInTheDocument()
  })

  it("explains a missing session and offers to open one", async () => {
    mockApi({
      "GET /api/overview": () => ({ body: OVERVIEW }),
      [`GET /api/sessions/${SESSION_ID}`]: () => ({ status: 404, body: { error: { code: "SESSION_NOT_FOUND", message: "La sesión no existe." } } }),
    })
    at(`/sessions/${SESSION_ID}`)
    expect(await screen.findByRole("heading", { name: "Esta sesión no existe" })).toBeInTheDocument()
    expect(screen.getByRole("button", { name: "Abrir sesión de orquestación" })).toBeInTheDocument()
  })
})
