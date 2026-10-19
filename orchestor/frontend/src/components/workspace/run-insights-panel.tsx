import type { RunInsights } from "@/lib/project-insights/run-insights.js"

/** Phase durations and the per-agent Markdown summary of the live run (closed agent turns only). */
export function RunInsightsPanel({ insights }: { insights: RunInsights }) {
  return (
    <div className="space-y-2" data-testid="run-insights">
      <div className="overflow-x-auto rounded border border-ink/15">
        <table className="w-full text-left text-xs" aria-label="Duración por fase">
          <thead><tr className="border-b border-ink/15"><th className="p-2">Agente</th><th className="p-2">Fase</th><th className="p-2">Resultado</th><th className="p-2">Duración</th></tr></thead>
          <tbody>
            {insights.durations.length
              ? insights.durations.map((turn, index) => <tr key={`${turn.agent}/${turn.phase}/${index}`} className="border-b border-ink/10"><td className="p-2 font-mono">{turn.agent}</td><td className="p-2">{turn.phase ?? "—"}</td><td className="p-2 font-mono">{turn.state}</td><td className="p-2 font-mono">{(turn.ms / 1000).toFixed(1)} s</td></tr>)
              : <tr><td className="p-2 text-ink-soft" colSpan={4}>Ningún turno de agente terminado todavía.</td></tr>}
          </tbody>
        </table>
      </div>
      {insights.markdown ? (
        <details className="rounded border border-ink/15 p-2 text-xs" open>
          <summary className="cursor-pointer">Resumen por agente (Markdown)</summary>
          <pre className="mt-2 overflow-x-auto whitespace-pre font-mono" data-testid="run-markdown">{insights.markdown}</pre>
        </details>
      ) : null}
    </div>
  )
}
