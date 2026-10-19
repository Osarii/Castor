// Types for the vendored project module run-insights.js (see PROVENANCE.json).
export type PhaseDuration = { agent: string; phase: string | null; state: "completed" | "failed"; ms: number }
export type RunInsights = { agents: string[]; durations: PhaseDuration[]; markdown: string }
export function runInsights(events: unknown): RunInsights
