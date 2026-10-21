import { describe, expect, it } from "vitest"
import type { RunEvent } from "@/lib/api"
import { buildMissionTrace } from "./mission-trace"

const at = (s: number) => new Date(Date.UTC(2026, 9, 19, 12, 0, s)).toISOString()
const ev = (events: Omit<RunEvent, "id">[]): RunEvent[] => events.map((e, i) => ({ id: i + 1, ...e }) as RunEvent)

describe("buildMissionTrace", () => {
  it("times spans from the runtime's `at`, and reports tokens only when the provider did", () => {
    const trace = buildMissionTrace(ev([
      { type: "run_started", mode: "mission", at: at(0) },
      { type: "provider_started", agent: "codex", role: "implementer", phase: "implement", at: at(2) },
      { type: "provider_started", agent: "antigravity", role: "implementer", phase: "implement", at: at(3) },
      { type: "provider_state", agent: "antigravity", role: "implementer", final: true, usage: { total_tokens: 1200 }, at: at(9) },
      { type: "provider_completed", agent: "antigravity", role: "implementer", at: at(9) },
      { type: "provider_completed", agent: "codex", role: "implementer", at: at(12) },
      { type: "tests_started", phase: "final", at: at(13) },
      { type: "tests_completed", phase: "final", exit_code: 1, passed: 3, total: 4, at: at(15) },
      { type: "run_finished", status: "FAILED", at: at(16) },
    ]))
    expect(trace.live).toBe(false)
    expect(trace.duration).toBe(16_000)
    expect(trace.totalTokens).toBe(1200)
    const [codex, agy, tests] = trace.spans
    expect(codex).toMatchObject({ label: "codex · implement", start: 2000, end: 12_000 })
    expect(codex?.tokens).toBeUndefined()
    expect(agy).toMatchObject({ start: 3000, end: 9000, tokens: 1200 })
    expect(tests).toMatchObject({ label: "node --test · final", status: "error", detail: "3/4" })
  })

  it("keeps an unfinished span open until now while the run is live", () => {
    const now = Date.parse(at(30))
    const trace = buildMissionTrace(ev([
      { type: "run_started", mode: "mission", at: at(0) },
      { type: "provider_started", agent: "claude", role: "supervisor", phase: "plan", at: at(1) },
    ]), now)
    expect(trace.live).toBe(true)
    expect(trace.totalTokens).toBeNull()
    expect(trace.spans[0]).toMatchObject({ agent: "claude", start: 1000, end: 30_000, active: true })
  })
})
