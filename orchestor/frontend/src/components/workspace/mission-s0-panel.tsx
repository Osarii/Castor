import { Button } from "@/components/ui/button"
import type { MissionReadiness } from "@/lib/api"

/** Shown whenever this local API process runs without the operator pairing code. */
export function OperatorAuthNotice({ readiness }: { readiness: MissionReadiness | null }) {
  if (readiness?.operator_auth !== "DISABLED_LOCAL") return null
  return (
    <p role="alert" className="mb-0 mt-2 rounded border border-alert/40 bg-paper p-2 text-xs font-semibold text-alert" data-testid="operator-auth-disabled">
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
  if (!s0) return <p className="mb-4 text-xs text-ink-soft" data-testid="mission-s0">Sin S0: el servidor no tiene un manifiesto de misión activo.</p>
  const ready = readiness.enabled && readiness.preflight === "READY" && Boolean(s0.objective) && Boolean(s0.project_id)
  return (
    <section className="mb-4 rounded-lg border border-ink/15 bg-paper p-4 text-sm" aria-label="Misión S0" data-testid="mission-s0">
      <p className="mb-1 font-semibold">Misión S0 fijada por ORCHESTOR</p>
      <p className="mb-2 text-ink-soft">{s0.objective}</p>
      <ul className="mb-2 space-y-1 text-xs" aria-label="Asignaciones S0">
        {s0.assignments.map(entry => <li key={entry.id}><span className="font-mono">{entry.agent}</span> → <span className="break-all">{entry.write_scope.join(", ")}</span></li>)}
      </ul>
      <p className="mb-3 text-xs text-ink-soft">
        Proyecto {s0.project_id ?? "—"} · base {s0.base_commit?.slice(0, 12) ?? "—"} · invocaciones ≤ {s0.limits.max_provider_invocations} · reparaciones ≤ {s0.limits.max_repairs} · {Math.round(s0.limits.timeout_per_invocation_ms / 60_000)} min por invocación · aceptación {s0.test_command} (la ejecuta ORCHESTOR)
      </p>
      <Button type="button" onClick={onStart} disabled={busy || !ready}>Iniciar misión S0</Button>
      {ready ? null : <p className="mb-0 mt-2 text-xs text-alert">Preflight {readiness.preflight}: la misión no puede iniciarse.</p>}
    </section>
  )
}
