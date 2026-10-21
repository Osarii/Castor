import { describe, expect, test, vi } from "vitest"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { MissionS0Panel, OperatorAuthNotice } from "./mission-s0-panel"
import type { MissionReadiness } from "@/lib/api"

const readiness = (overrides: Partial<MissionReadiness> = {}): MissionReadiness => ({
  enabled: true, implementers: ["codex", "antigravity"], codex_home_isolated: true, single_enabled: true, single_codex_home_isolated: true,
  implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" }, implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" },
  engine_generic_isolation: { status: "UNAVAILABLE", code: "ISOLATION_UNAVAILABLE", evidence: "generic launcher unavailable" }, agy_keychain_cli: true, max_repairs: 2, preflight: "READY", provider_invocations: 0,
  s0: {
    assignments: [{ id: "codex-timeline", agent: "codex", write_scope: ["src/run-timeline.js", "tests/run-timeline.test.js"] }, { id: "antigravity-report", agent: "antigravity", write_scope: ["src/run-report.js", "tests/run-report.test.js"] }],
    project_id: "project-1", base_commit: "09b8df4ee08dcca81b1eafd9e34093bb1ee184e4", manifest_sha256: "a".repeat(64), objective: "Add two modules.",
    limits: { max_provider_invocations: 10, max_repairs: 2, timeout_per_invocation_ms: 900_000 }, test_command: "npm test (node --test)", test_script: "node --test",
  },
  ...overrides,
})

describe("MissionS0Panel", () => {
  test("shows the fixed S0 and starts exactly that mission", async () => {
    const onStart = vi.fn()
    render(<MissionS0Panel readiness={readiness()} busy={false} onStart={onStart} />)
    expect(screen.getByText("Add two modules.")).toBeInTheDocument()
    const assignments = screen.getByRole("list", { name: "Asignaciones S0" })
    expect(assignments).toHaveTextContent("codex → src/run-timeline.js, tests/run-timeline.test.js")
    expect(assignments).toHaveTextContent("antigravity → src/run-report.js, tests/run-report.test.js")
    expect(screen.getByTestId("mission-s0")).toHaveTextContent("invocaciones ≤ 10 · reparaciones ≤ 2 · 15 min por invocación · aceptación npm test (node --test) (la ejecuta ORCHESTOR)")
    await userEvent.click(screen.getByRole("button", { name: "Iniciar misión S0" }))
    expect(onStart).toHaveBeenCalledTimes(1)
  })

  test("cannot start when preflight is not READY, while busy, or without S0", () => {
    const { rerender } = render(<MissionS0Panel readiness={readiness({ preflight: "MISSION_AGY_UNAVAILABLE" })} busy={false} onStart={() => {}} />)
    expect(screen.getByRole("button", { name: "Iniciar misión S0" })).toBeDisabled()
    expect(screen.getByText("Preflight MISSION_AGY_UNAVAILABLE: la misión no puede iniciarse.")).toBeInTheDocument()
    rerender(<MissionS0Panel readiness={readiness()} busy onStart={() => {}} />)
    expect(screen.getByRole("button", { name: "Iniciar misión S0" })).toBeDisabled()
    rerender(<MissionS0Panel readiness={readiness({ s0: null })} busy={false} onStart={() => {}} />)
    expect(screen.queryByRole("button", { name: "Iniciar misión S0" })).toBeNull()
    expect(screen.getByTestId("mission-s0")).toHaveTextContent("Sin S0")
  })
})

describe("OperatorAuthNotice", () => {
  test("states clearly that the operator code is disabled only in local bypass mode", () => {
    const { rerender } = render(<OperatorAuthNotice readiness={readiness({ operator_auth: "DISABLED_LOCAL" })} />)
    expect(screen.getByRole("alert")).toHaveTextContent("Código de operador DESACTIVADO en este servidor local (ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1, solo loopback)")
    expect(screen.getByRole("alert")).toHaveTextContent("La autenticación de Claude, Codex y Antigravity y los límites de la misión no cambian.")
    for (const value of [readiness({ operator_auth: "PAIRING_CODE" }), readiness(), null]) {
      rerender(<OperatorAuthNotice readiness={value} />)
      expect(screen.queryByTestId("operator-auth-disabled")).toBeNull()
    }
  })
})
