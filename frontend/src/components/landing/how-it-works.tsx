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
    <section id="como-funciona" aria-labelledby="como-funciona-title" className="border-t border-ink/15 bg-sheet">
      <div className="mx-auto grid max-w-[84rem] gap-12 px-4 py-20 sm:px-8 lg:grid-cols-12 lg:py-28">
        <div className="lg:col-span-4">
          <h2 id="como-funciona-title" className="type-title text-[clamp(2.2rem,4.6vw,3.6rem)]">
            Cómo funciona
          </h2>
          <p className="measure mt-5 text-ink-soft">
            Un Director no escribe código: decide quién hace qué, en qué orden y con qué permiso. ORCHESTOR deja cada decisión registrada en un
            recibo que puedes verificar.
          </p>
        </div>
        <ol className="grid gap-x-10 gap-y-10 sm:grid-cols-2 lg:col-span-8">
          {STEPS.map((step, i) => (
            <li key={step.title} className="grid grid-cols-[3rem_1fr] gap-x-4 border-t border-ink/20 pt-5">
              <span aria-hidden="true" className="type-display text-[2.6rem] text-cobalt">
                {i + 1}
              </span>
              <div>
                <h3 className="text-lg font-semibold">{step.title}</h3>
                <p className="mt-1.5 text-ink-soft">{step.body}</p>
              </div>
            </li>
          ))}
        </ol>
      </div>
    </section>
  )
}
