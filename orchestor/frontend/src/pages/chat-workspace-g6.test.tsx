import { describe, expect, it, vi, beforeEach, afterEach } from "vitest"
import { render, screen, act } from "@testing-library/react"
import { MemoryRouter } from "react-router"
import App from "@/App"
import { installCanvas, installMatchMedia } from "@/test/canvas"
import { DETAIL, OVERVIEW, SESSION_ID, mockApi } from "@/test/api-mock"
import {
  formatTokensK,
  formatModelEffort,
  parseAgentMetrics,
} from "./chat-workspace"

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

const renderAt = (path: string) => {
  installCanvas(null)
  installMatchMedia(false)
  return render(
    <MemoryRouter initialEntries={[path]}>
      <App />
    </MemoryRouter>,
  )
}

describe("G6 - Model, Effort and Tokens UI", () => {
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

  describe("Unit helpers", () => {
    it("formatTokensK formatea correctamente en miles con coma decimal (es-ES)", () => {
      expect(formatTokensK(32655)).toBe("32,7k")
      expect(formatTokensK(3500)).toBe("3,5k")
      expect(formatTokensK(1000)).toBe("1k")
      expect(formatTokensK(0)).toBe("0k")
      expect(formatTokensK(-5)).toBe("no informado")
      expect(formatTokensK(NaN)).toBe("no informado")
      expect(formatTokensK(Infinity)).toBe("no informado")
      expect(formatTokensK("abc" as any)).toBe("no informado")
    })

    it("formatModelEffort muestra modelo y esfuerzo o por defecto", () => {
      expect(formatModelEffort("sonnet", "low")).toBe("sonnet / low")
      expect(formatModelEffort(null, "low")).toBe("por defecto / low")
      expect(formatModelEffort("sonnet", null)).toBe("sonnet / por defecto")
      expect(formatModelEffort(null, null)).toBe("por defecto / por defecto")
      expect(formatModelEffort("  ", "")).toBe("por defecto / por defecto")
    })

    it("parseAgentMetrics calcula último modelo/esfuerzo, tokens acumulados y agentes no informados", () => {
      const events: any[] = [
        { type: "provider_started", provider: "claude", model: "opus", effort: "high" },
        { type: "provider_started", provider: "claude", model: "sonnet", effort: "low" },
        { type: "provider_started", provider: "codex" },
        { type: "provider_started", provider: "antigravity", effort: "low" },
        { type: "provider_state", provider: "antigravity", final: true, usage: { total_tokens: 1000, input_tokens: 800, output_tokens: 200 } },
        { type: "provider_state", provider: "antigravity", final: true, usage: { total_tokens: 2500, input_tokens: 2000, output_tokens: 500, cache_read_tokens: 50 } },
        { type: "provider_state", provider: "codex", final: true, usage: { total_tokens: -5 } },
        { type: "provider_state", provider: "codex", final: true, usage: { total_tokens: "abc" } },
      ]

      const metrics = parseAgentMetrics(events)
      // Gana el último evento
      expect(metrics.config.claude).toEqual({ model: "sonnet", effort: "low" })
      // Antigravity solo trajo effort
      expect(metrics.config.antigravity).toEqual({ model: null, effort: "low" })
      // Codex no trajo model ni effort
      expect(metrics.config.codex).toBeUndefined()

      // Tokens acumulados de Antigravity
      expect(metrics.tokens.antigravity.total_tokens).toBe(3500)
      expect(metrics.tokens.antigravity.input_tokens).toBe(2800)
      expect(metrics.tokens.antigravity.output_tokens).toBe(700)
      expect(metrics.tokens.antigravity.cache_read_tokens).toBe(50)

      // Codex ignoró usage inválido
      expect(metrics.tokens.codex).toBeUndefined()

      // Total reported suma solo lo informado (3500 de antigravity)
      expect(metrics.totalReportedTokens).toBe(3500)

      // Claude y Codex tuvieron invocaciones pero sin usage válido
      expect(metrics.unreportedAgents).toEqual(["Claude", "Codex"])
    })

    it("parseAgentMetrics ignora provider_state intermedio sin final: true y no duplica tokens (evidencia real FS2)", () => {
      const events: any[] = [
        { type: "provider_started", agent: "antigravity", effort: "low" },
        {
          type: "provider_state",
          agent: "antigravity",
          step_type: "result",
          usage: { input_tokens: 27665, output_tokens: 4990, thinking_tokens: 0, cache_read_tokens: 59618, total_tokens: 32655 },
        },
        {
          type: "provider_state",
          agent: "antigravity",
          final: true,
          usage: { input_tokens: 27665, output_tokens: 4990, thinking_tokens: 0, cache_read_tokens: 59618, total_tokens: 32655 },
        },
      ]

      const metrics = parseAgentMetrics(events)
      expect(metrics.tokens.antigravity.total_tokens).toBe(32655)
      expect(metrics.totalReportedTokens).toBe(32655)
      expect(metrics.tokens.antigravity.total_tokens).not.toBe(65310)
      expect(metrics.totalReportedTokens).not.toBe(65310)
    })
  })

  describe("Integration UI tests", () => {
    it("1. Readiness con claude_model:sonnet, claude_effort:low, codex_model:null, codex_effort:low muestra sonnet / low y por defecto / low", async () => {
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
            claude_model: "sonnet",
            claude_effort: "low",
            codex_model: null,
            codex_effort: "low",
          },
        }),
      })

      renderAt(`/workspace/chat/${SESSION_ID}`)
      expect(await screen.findByText("Modelo · esfuerzo")).toBeInTheDocument()
      expect(screen.getByText("Claude · sonnet / low")).toBeInTheDocument()
      expect(screen.getByText("Codex · por defecto / low")).toBeInTheDocument()
    })

    it("2. Readiness sin los campos (servidor antiguo) no se rompe y muestra por defecto sin undefined ni null", async () => {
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

      renderAt(`/workspace/chat/${SESSION_ID}`)
      expect(await screen.findByText("Modelo · esfuerzo")).toBeInTheDocument()
      const motorDt = screen.getByText("Modelo · esfuerzo")
      const motorDd = motorDt.parentElement?.querySelector("dd")
      expect(motorDd?.textContent).toBe("por defecto")

      // Verificar que no aparezca texto undefined ni null en ningún lugar del documento
      expect(document.body.textContent).not.toContain("undefined")
      expect(document.body.textContent).not.toContain("null")
    })

    it("3. Eventos con dos provider_started de Claude (el primero opus/high, el segundo sonnet/low) muestra sonnet/low (gana el último)", async () => {
      sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
      sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-claude-effort")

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

      renderAt(`/workspace/chat/${SESSION_ID}`)
      await screen.findByText("Agentes del modo elegido")
      const es = MockEventSource.instances[0]

      act(() => {
        es.emit({ id: 1, type: "run_started", mode: "phased", at: "2026-10-22T10:00:00.000Z" })
        es.emit({ id: 2, type: "provider_started", role: "supervisor", agent: "claude", model: "opus", effort: "high" })
        es.emit({ id: 3, type: "provider_started", role: "supervisor", agent: "claude", model: "sonnet", effort: "low" })
      })

      expect(await screen.findByText("Agentes de esta ejecución")).toBeInTheDocument()
      // Claude supervisor muestra el último valor sonnet/low
      expect(screen.getByText(/supervisa · Claude Code · sonnet\/low/)).toBeInTheDocument()
      expect(screen.queryByText(/opus\/high/)).toBeNull()
    })

    it("4. Agente sin model ni effort en sus eventos no cambia su línea", async () => {
      sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
      sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-no-model-effort")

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

      renderAt(`/workspace/chat/${SESSION_ID}`)
      await screen.findByText("Agentes del modo elegido")
      const es = MockEventSource.instances[0]

      act(() => {
        es.emit({ id: 1, type: "run_started", mode: "phased", at: "2026-10-22T10:00:00.000Z" })
        es.emit({ id: 2, type: "provider_started", role: "supervisor", agent: "claude" }) // sin model ni effort
      })

      expect(await screen.findByText("Agentes de esta ejecución")).toBeInTheDocument()
      // Línea de claude se mantiene sin sufijos adicionales
      expect(screen.getByText("supervisa · Claude Code")).toBeInTheDocument()
    })

    it("5. Tokens: dos provider_state de Antigravity suman 3,5k; Claude sin usage da no informado; usage inválido se ignora y el total suma solo lo informado", async () => {
      sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "gravity-codex")
      sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-tokens-calc")

      mockApi({
        "GET /api/overview": () => ({ body: OVERVIEW }),
        [`GET /api/sessions/${SESSION_ID}`]: () => ({ body: DETAIL }),
        "GET /api/live-projects": () => ({ body: { projects: [{ id: "proj-1", label: "P1", status: "AVAILABLE" }] } }),
        "GET /api/mission/readiness": () => ({
          body: {
            enabled: true,
            implementers: ["codex"],
            single_enabled: true,
            gravity_codex_preflight: "READY",
            implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" },
            implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
            engine_generic_isolation: OVERVIEW.isolation,
          },
        }),
      })

      renderAt(`/workspace/chat/${SESSION_ID}`)
      await screen.findByText("Agentes del modo elegido")
      const es = MockEventSource.instances[0]

      act(() => {
        es.emit({ id: 1, type: "run_started", mode: "gravity-codex", at: "2026-10-22T10:00:00.000Z" })
        // Antigravity invocado con effort low y dos provider_state finales
        es.emit({ id: 2, type: "provider_started", role: "orchestrator", agent: "antigravity", effort: "low" })
        es.emit({ id: 3, type: "provider_state", agent: "antigravity", final: true, usage: { total_tokens: 1000 } })
        es.emit({ id: 4, type: "provider_state", agent: "antigravity", final: true, usage: { total_tokens: 2500 } })

        // Claude con provider_started pero sin ningún usage
        es.emit({ id: 5, type: "provider_started", role: "supervisor", agent: "claude" })

        // Codex con usage inválido que debe ser ignorado
        es.emit({ id: 6, type: "provider_started", role: "implementer", agent: "codex" })
        es.emit({ id: 7, type: "provider_state", agent: "codex", final: true, usage: { total_tokens: -5 } })
        es.emit({ id: 8, type: "provider_state", agent: "codex", final: true, usage: { total_tokens: "abc" } })
      })

      // Antigravity muestra el esfuerzo y la suma de tokens: 3,5k tokens
      expect((await screen.findAllByText(/low · 3,5k tokens/)).length).toBeGreaterThanOrEqual(1)

      // Fila Tokens del run en Motor
      const tokensDt = screen.getByText("Tokens del run")
      const tokensDd = tokensDt.parentElement?.querySelector("dd")
      expect(tokensDd).not.toBeNull()
      // El total suma solo lo informado (3,5k) y señala a Claude y Codex como no informado
      expect(tokensDd?.textContent).toContain("3,5k")
      expect(tokensDd?.textContent).toContain("Claude")
      expect(tokensDd?.textContent).toContain("Codex")
      expect(tokensDd?.textContent).toContain("no informado")
    })

    it("5b. Tokens: si ningún agente reporta usage pero hubo invocaciones, muestra no informado (no 0)", async () => {
      sessionStorage.setItem(`orchestor_mode_${SESSION_ID}`, "phased")
      sessionStorage.setItem(`orchestor_active_run_${SESSION_ID}`, "run-tokens-unreported")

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

      renderAt(`/workspace/chat/${SESSION_ID}`)
      await screen.findByText("Agentes del modo elegido")
      const es = MockEventSource.instances[0]

      act(() => {
        es.emit({ id: 1, type: "run_started", mode: "phased", at: "2026-10-22T10:00:00.000Z" })
        es.emit({ id: 2, type: "provider_started", role: "supervisor", agent: "claude" })
      })

      const tokensDt = await screen.findByText("Tokens del run")
      const tokensDd = tokensDt.parentElement?.querySelector("dd")
      expect(tokensDd?.textContent).toBe("no informado")
      expect(tokensDd?.textContent).not.toBe("0")
      expect(tokensDd?.textContent).not.toBe("0k")
    })
  })
})
