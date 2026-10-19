// Types for the vendored project module mission-control-events.js (see PROVENANCE.json).
export type AgentEvent = {
  type: "agent.invoked" | "agent.completed" | "agent.failed"
  agent: string
  at: string | number
  phase: string | null
  summary?: string
  error?: string
}
export function toAgentEvents(runEvents: unknown): AgentEvent[]
