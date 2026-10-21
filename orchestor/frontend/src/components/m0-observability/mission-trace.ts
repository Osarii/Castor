import type { RunEvent } from "@/lib/api"
import type { TraceSpan } from "@/components/ui/agent-trace"

// Turns the LiveRunner's real events into AgentTrace spans. Timing comes only from each event's
// `at`; tokens only from the provider's final `provider_state.usage` (today Antigravity reports it).
// A span without reported usage carries no token count: the trace then shows its duration alone.

const str = (value: unknown): string | null => typeof value === "string" ? value : null
const num = (value: unknown): number | null => typeof value === "number" && Number.isFinite(value) ? value : null
const ms = (event: RunEvent | undefined): number | null => { const t = Date.parse(str(event?.at) ?? ""); return Number.isFinite(t) ? t : null }

const ROLE: Record<string, string> = { supervisor: "supervisa", implementer: "implementa", auditor: "audita" }

/** A trace span plus the agent that produced it (null for engine steps such as the tests). */
export type MissionSpan = TraceSpan & { agent: string | null }
export type MissionTrace = { spans: MissionSpan[]; duration: number; live: boolean; totalTokens: number | null }

export function buildMissionTrace(events: RunEvent[], now = Date.now()): MissionTrace {
  const sorted = [...events].sort((a, b) => a.id - b.id)
  const origin = sorted.map(ms).find((t): t is number => t != null)
  const finished = sorted.some(event => event.type === "run_finished")
  if (origin == null) return { spans: [], duration: 0, live: !finished, totalTokens: null }
  const end = finished ? (ms(sorted.findLast(event => ms(event) != null)) ?? origin) : Math.max(now, origin)
  const rel = (t: number) => Math.max(0, t - origin)

  const spans: MissionSpan[] = []
  const open = new Map<string, MissionSpan>()
  const last = new Map<string, MissionSpan>()
  const attempts = new Map<string, number>()
  let openTests: MissionSpan | null = null
  let totalTokens: number | null = null

  for (const event of sorted) {
    const t = ms(event)
    if (t == null) continue
    const agent = str(event.agent) ?? str(event.provider) ?? "agente"
    const role = str(event.role) ?? ""
    const key = `${agent}/${role}`
    if (event.type === "provider_started") {
      const phase = str(event.phase)
      const label = `${agent} · ${phase ?? ROLE[role] ?? role}`
      const attempt = (attempts.get(key) ?? 0) + 1
      attempts.set(key, attempt)
      const span: MissionSpan = { agent, id: `p${event.id}`, label, start: rel(t), end: rel(end), kind: role === "implementer" ? "agent" : "model", status: "ok", attempt }
      open.set(key, span)
      last.set(key, span)
      spans.push(span)
    } else if (event.type === "provider_completed" || event.type === "provider_failed") {
      const span = open.get(key)
      if (span) { span.end = rel(t); if (event.type === "provider_failed") { span.status = "error"; span.detail = str(event.error) ?? "fallido" } open.delete(key) }
    } else if (event.type === "provider_state" && event.final === true) {
      const usage = event.usage && typeof event.usage === "object" ? event.usage as Record<string, unknown> : null
      const tokens = num(usage?.total_tokens)
      const span = open.get(key) ?? last.get(key)
      if (span && tokens != null) { span.tokens = (span.tokens ?? 0) + tokens; totalTokens = (totalTokens ?? 0) + tokens }
    } else if (event.type === "tests_started") {
      openTests = { agent: null, id: `t${event.id}`, label: `node --test${str(event.phase) ? ` · ${event.phase}` : ""}`, start: rel(t), end: rel(end), kind: "tool", status: "ok" }
      spans.push(openTests)
    } else if (event.type === "tests_completed") {
      const passed = num(event.passed), total = num(event.total)
      const span = openTests ?? { agent: null, id: `t${event.id}`, label: `node --test${str(event.phase) ? ` · ${event.phase}` : ""}`, start: rel(t), end: rel(t), kind: "tool" as const, status: "ok" as const }
      if (!openTests) spans.push(span)
      span.end = rel(t)
      span.detail = `${passed ?? "?"}/${total ?? "?"}`
      if (num(event.exit_code) !== 0) span.status = "error"
      openTests = null
    }
  }
  // Without a run_finished event, anything still open is in flight and ends "now".
  if (!finished) { for (const span of open.values()) span.active = true; if (openTests) openTests.active = true }
  return { spans, duration: Math.max(1, rel(end)), live: !finished, totalTokens }
}
