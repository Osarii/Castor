import { Check, Lock } from "lucide-react"

const ACTIVE = [
  "Validación de planes v2 con propiedad de rutas sin solapes",
  "DAG por olas y preparación de worktrees desechables",
  "Recibos encadenados con SHA-256 y verificación de integridad",
  "Aprobaciones humanas ligadas al SHA del plan y al commit base",
  "Detección de las CLI instaladas, sin ejecutar inferencia",
]
const BLOCKED = [
  { item: "Lanzador genérico B2 de Claude Code y Codex CLI", why: "No disponible: ISOLATION_UNAVAILABLE. Los modos LiveRunner son rutas separadas con perfiles del sistema." },
  { item: "Director de planificación automático", why: "Los planes se registran y aprueban a mano." },
  { item: "Push, merge o despliegue", why: "Fuera del alcance del motor por diseño." },
]

export function Architecture() {
  return (
    <section id="arquitectura" aria-labelledby="arquitectura-title" className="border-t border-ink/15">
      <div className="mx-auto max-w-[84rem] px-4 py-20 sm:px-8 lg:py-28">
        <div className="grid gap-6 lg:grid-cols-12 lg:items-end">
          <div className="lg:col-span-7">
            <p className="castor-eyebrow m-0 text-cobalt">Estado del motor</p>
            <h2 id="arquitectura-title" className="type-title mt-3 max-w-[18ch] text-[clamp(2.2rem,4.6vw,3.6rem)]">
              Lo que funciona hoy y lo que sigue bloqueado
            </h2>
          </div>
          <p className="measure m-0 text-ink-soft lg:col-span-5">
            Castor no promete lo que el motor no puede demostrar. Lo bloqueado lo está a propósito, y cada bloqueo tiene un código que verás también en tu sesión.
          </p>
        </div>
        <div className="mt-12 grid gap-5 lg:grid-cols-2">
          <div className="rounded-xl border border-ink/12 bg-sheet p-6 sm:p-8">
            <div className="flex items-center justify-between gap-3">
              <h3 className="text-lg font-semibold">Activo en el motor local</h3>
              <span className="type-data rounded-full border border-ok/40 px-2 py-0.5 text-[0.72rem] text-ok">{ACTIVE.length} capacidades</span>
            </div>
            <ul className="m-0 mt-5 list-none divide-y divide-ink/10 border-t border-ink/10 p-0">
              {ACTIVE.map((item) => (
                <li key={item} className="flex gap-3 py-3.5">
                  <span aria-hidden="true" className="mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-full bg-ok/12">
                    <Check className="size-3.5 text-ok" />
                  </span>
                  {item}
                </li>
              ))}
            </ul>
          </div>
          {/* The blocked list sits on night: it is the dam, the part that holds the water back. */}
          <div className="castor-night rounded-xl border border-night-line p-6 sm:p-8">
            <div className="flex items-center justify-between gap-3">
              <h3 className="text-lg font-semibold text-white">Bloqueado a propósito</h3>
              <span className="type-data rounded-full border border-gate/60 px-2 py-0.5 text-[0.72rem] text-gate">{BLOCKED.length} bloqueos</span>
            </div>
            <ul className="m-0 mt-5 list-none divide-y divide-white/10 border-t border-white/10 p-0">
              {BLOCKED.map(({ item, why }) => (
                <li key={item} className="flex gap-3 py-3.5">
                  <span aria-hidden="true" className="mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-full bg-gate/15">
                    <Lock className="size-3 text-gate" />
                  </span>
                  <span className="text-white/90">
                    {item}
                    <span className="mt-0.5 block text-sm text-white/60">{why}</span>
                  </span>
                </li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    </section>
  )
}
