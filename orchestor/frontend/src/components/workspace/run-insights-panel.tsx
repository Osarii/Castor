import type { RunInsights } from "@/lib/project-insights/run-insights.js"

/** Phase durations and the per-agent Markdown summary of the live run (closed agent turns only). */
export function RunInsightsPanel({ insights }: { insights: RunInsights }) {
  return (
    // Rendered inside the night Mission Control console, so it uses its light-on-night tones.
    <div className="grid gap-4 lg:grid-cols-2 lg:items-start" data-testid="run-insights">
      <div className="overflow-x-auto rounded-lg border border-white/10 bg-night-raised">
        <table className="w-full text-left text-xs" aria-label="Duración por fase">
          <thead><tr className="border-b border-white/10"><th className="p-2.5">Agente</th><th className="p-2.5">Fase</th><th className="p-2.5">Resultado</th><th className="p-2.5">Duración</th></tr></thead>
          <tbody>
            {insights.durations.length
              ? insights.durations.map((turn, index) => <tr key={`${turn.agent}/${turn.phase}/${index}`} className="border-b border-white/6 last:border-b-0"><td className="p-2.5 font-mono text-white">{turn.agent}</td><td className="p-2.5 text-white/80">{turn.phase ?? "—"}</td><td className="p-2.5 font-mono text-white/80">{turn.state}</td><td className="p-2.5 font-mono tabular-nums text-river">{(turn.ms / 1000).toFixed(1)} s</td></tr>)
              : <tr><td className="p-2.5 text-white/55" colSpan={4}>Ningún turno de agente terminado todavía.</td></tr>}
          </tbody>
        </table>
      </div>
      {insights.markdown ? (
        <details className="rounded-lg border border-white/10 bg-night-raised p-2.5 text-xs" open>
          <summary className="cursor-pointer rounded-sm font-mono text-[0.72rem] tracking-wider text-white/70 uppercase hover:text-white focus-visible:outline-river">Resumen por agente (Markdown)</summary>
          <pre className="mt-2 overflow-x-auto whitespace-pre font-mono text-white/80" data-testid="run-markdown">{insights.markdown}</pre>
        </details>
      ) : null}
    </div>
  )
}
