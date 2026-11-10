import { cn } from "@/lib/utils"

// The real B2 pipeline, in order. It is a sequence, so it is numbered.
const STEPS = [
  { title: "Objetivo", body: "Escribes lo que quieres conseguir. Se guarda en tu sesión y no dispara nada por sí solo." },
  { title: "Plan v2", body: "El Director propone tareas con dueño, alcance de escritura, dependencias y criterios de aceptación. Un SHA-256 lo sella." },
  { title: "Tu aprobación", body: "Apruebas con una frase explícita ligada al SHA del plan y al commit base del repositorio. Si algo cambia, la aprobación caduca." },
  { title: "DAG por olas", body: "Las tareas independientes avanzan juntas; cada una recibe su propio worktree desechable, sin tocar el repositorio principal." },
  { title: "Claude Code y Codex CLI", body: "Cada agente propone cambios solo dentro de su alcance. Sin aislamiento verificado del sistema, no se ejecutan." },
  { title: "Auditoría e integración", body: "Verificación, recibo encadenado y tu aprobación por propuesta. Después, un commit local. Nunca un push." },
]

export function HowItWorks() {
  return (
    <section id="como-funciona" aria-labelledby="como-funciona-title" className="bg-sheet">
      <div className="mx-auto grid max-w-[84rem] gap-12 px-4 py-20 sm:px-8 lg:grid-cols-12 lg:py-28">
        <div className="lg:col-span-4 lg:sticky lg:top-24 lg:self-start">
          <p className="castor-eyebrow m-0 text-cobalt">El recorrido</p>
          <h2 id="como-funciona-title" className="type-title mt-3 text-[clamp(2.2rem,4.6vw,3.6rem)]">
            Cómo funciona
          </h2>
          <p className="measure mt-5 text-ink-soft">
            Un Director no escribe código: decide quién hace qué, en qué orden y con qué permiso. Castor deja cada decisión registrada en un
            recibo que puedes verificar.
          </p>
        </div>
        <ol className="m-0 grid list-none gap-4 p-0 sm:grid-cols-2 lg:col-span-8">
          {STEPS.map((step, i) => (
            <li
              key={step.title}
              className={cn(
                "group relative rounded-xl border border-ink/12 bg-paper/60 p-6 transition-[border-color,transform] duration-200 hover:-translate-y-0.5 hover:border-cobalt/40",
                // The approval step is the human gate: it keeps the reserved amber.
                i === 2 && "border-gate/50 bg-gate/8 hover:border-gate",
              )}
            >
              <div className="flex items-center gap-3">
                <span aria-hidden="true" className={cn("type-data inline-flex size-8 items-center justify-center rounded-full text-[0.8rem] font-medium", i === 2 ? "bg-gate text-ink" : "bg-ink text-paper")}>
                  {String(i + 1).padStart(2, "0")}
                </span>
                <span aria-hidden="true" className="h-px flex-1 bg-gradient-to-r from-ink/20 to-transparent" />
              </div>
              <h3 className="mt-5 text-lg font-semibold">{step.title}</h3>
              <p className="mt-1.5 mb-0 text-ink-soft">{step.body}</p>
            </li>
          ))}
        </ol>
      </div>
    </section>
  )
}
