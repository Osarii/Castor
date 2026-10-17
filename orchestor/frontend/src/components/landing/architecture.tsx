import { Check, Lock } from "lucide-react"

const ACTIVE = [
  "Validación de planes v2 con propiedad de rutas sin solapes",
  "DAG por olas y preparación de worktrees desechables",
  "Recibos encadenados con SHA-256 y verificación de integridad",
  "Aprobaciones humanas ligadas al SHA del plan y al commit base",
  "Detección de las CLI instaladas, sin ejecutar inferencia",
]
const BLOCKED = [
  { item: "Inferencia de Claude Code y Codex CLI", why: "No hay aislamiento verificado del sistema operativo: ISOLATION_UNAVAILABLE." },
  { item: "Director de planificación automático", why: "Los planes se registran y aprueban a mano." },
  { item: "Push, merge o despliegue", why: "Fuera del alcance del motor por diseño." },
]

export function Architecture() {
  return (
    <section id="arquitectura" aria-labelledby="arquitectura-title" className="border-t border-ink/15">
      <div className="mx-auto max-w-[84rem] px-4 py-20 sm:px-8 lg:py-28">
        <h2 id="arquitectura-title" className="type-title max-w-[18ch] text-[clamp(2.2rem,4.6vw,3.6rem)]">
          Lo que funciona hoy y lo que sigue bloqueado
        </h2>
        <div className="mt-12 grid gap-12 lg:grid-cols-2">
          <div>
            <h3 className="text-lg font-semibold">Activo en el motor local</h3>
            <ul className="mt-4 divide-y divide-ink/15 border-y border-ink/15">
              {ACTIVE.map((item) => (
                <li key={item} className="flex gap-3 py-3.5">
                  <Check className="mt-1 size-4 shrink-0 text-ok" aria-hidden="true" />
                  {item}
                </li>
              ))}
            </ul>
          </div>
          <div>
            <h3 className="text-lg font-semibold">Bloqueado a propósito</h3>
            <ul className="mt-4 divide-y divide-ink/15 border-y border-ink/15">
              {BLOCKED.map(({ item, why }) => (
                <li key={item} className="flex gap-3 py-3.5">
                  <Lock className="mt-1 size-4 shrink-0 text-gate-ink" aria-hidden="true" />
                  <span>
                    {item}
                    <span className="block text-sm text-ink-soft">{why}</span>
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
