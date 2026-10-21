import { Button } from "@/components/ui/button"
import type { MissionReadiness } from "@/lib/api"

/** Shown whenever this local API process runs without the operator pairing code. */
export function OperatorAuthNotice({ readiness }: { readiness: MissionReadiness | null }) {
  if (readiness?.operator_auth !== "DISABLED_LOCAL") return null
  return (
    <p role="alert" className="mb-0 mt-3 rounded-md border border-alert/40 bg-alert/6 px-2.5 py-2 text-xs leading-relaxed font-semibold text-alert" data-testid="operator-auth-disabled">
      Código de operador DESACTIVADO en este servidor local (ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1, solo loopback). Cualquier pestaña de este equipo puede iniciar o cancelar misiones sin código. La autenticación de Claude, Codex y Antigravity y los límites de la misión no cambian.
    </p>
  )
}

/**
 * The S0 fixed by ORCHESTOR for the next mission (manifest: objective, project, agents and files, limits,
 * acceptance). The operator starts exactly that mission; nothing here lets the UI change it.
 */
export function MissionS0Panel({ readiness, busy, onStart }: { readiness: MissionReadiness; busy: boolean; onStart: () => void }) {
  const s0 = readiness.s0
  if (!s0) return <p className="m-0 rounded-xl border border-dashed border-ink/25 p-4 text-xs text-ink-soft" data-testid="mission-s0">Sin S0: el servidor no tiene un manifiesto de misión activo.</p>
  const ready = readiness.enabled && readiness.preflight === "READY" && Boolean(s0.objective) && Boolean(s0.project_id)
  return (
    <section className="rounded-xl border border-cobalt/30 bg-sheet p-4 text-sm sm:p-5" aria-label="Misión S0" data-testid="mission-s0">
      <div className="mb-3 flex items-center gap-2.5">
        <span aria-hidden="true" className="castor-step bg-cobalt">03</span>
        <p className="m-0 font-semibold">Misión S0 fijada por ORCHESTOR</p>
      </div>
      <p className="mb-3 text-ink-soft">{s0.objective}</p>
      <ul className="m-0 mb-3 list-none divide-y divide-ink/10 rounded-md border border-ink/10 bg-paper p-0 text-xs" aria-label="Asignaciones S0">
        {s0.assignments.map(entry => <li key={entry.id} className="px-2.5 py-2"><span className="font-mono font-medium text-cobalt">{entry.agent}</span> → <span className="type-data break-all text-[0.72rem]">{entry.write_scope.join(", ")}</span></li>)}
      </ul>
      <p className="mb-4 text-xs leading-relaxed text-ink-soft">
        Proyecto {s0.project_id ?? "—"} · base {s0.base_commit?.slice(0, 12) ?? "—"} · invocaciones ≤ {s0.limits.max_provider_invocations} · reparaciones ≤ {s0.limits.max_repairs} · {Math.round(s0.limits.timeout_per_invocation_ms / 60_000)} min por invocación · aceptación {s0.test_command} (la ejecuta ORCHESTOR)
      </p>
      <Button type="button" className="w-full sm:w-auto" onClick={onStart} disabled={busy || !ready}>Iniciar misión S0</Button>
      {ready ? null : <p className="mb-0 mt-2 text-xs text-alert">Preflight {readiness.preflight}: la misión no puede iniciarse.</p>}
    </section>
  )
}
