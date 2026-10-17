import { TriangleAlert } from "lucide-react"
import { Button, buttonVariants } from "@/components/ui/button"
import { ScoreIllustration } from "@/components/landing/score-illustration"
import type { OpenState } from "@/lib/hooks"

export function Hero({ openState, onOpen }: { openState: OpenState; onOpen: () => void }) {
  return (
    <section aria-labelledby="hero-title" className="mx-auto grid max-w-[84rem] gap-x-10 gap-y-12 px-4 pt-14 pb-20 sm:px-8 lg:grid-cols-12 lg:pt-20 lg:pb-28">
      <div className="flex min-w-0 flex-col gap-8 lg:col-span-5 lg:pt-6">
        <h1 id="hero-title" className="type-display text-[clamp(3.1rem,8.6vw,6.9rem)]">
          Un director para tus agentes de código.
        </h1>
        <p className="measure text-lg leading-relaxed text-ink-soft sm:text-xl">
          ORCHESTOR convierte un objetivo en un plan verificable, reparte las tareas entre Claude Code y Codex CLI y no integra nada sin
          tu aprobación. Todo ocurre en tu máquina.
        </p>
        <div className="flex flex-wrap items-center gap-3">
          <Button size="lg" onClick={onOpen} disabled={openState.status === "opening"}>
            {openState.status === "opening" ? "Abriendo sesión…" : "Abrir sesión de orquestación"}
          </Button>
          <a href="#como-funciona" className={buttonVariants({ variant: "outline", size: "lg" })}>
            Ver cómo funciona
          </a>
        </div>
        {openState.status === "error" ? (
          <p role="alert" className="flex max-w-md gap-2 text-sm text-alert">
            <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
            No se abrió ninguna sesión. Los detalles están en la tarjeta de sesión, más abajo.
          </p>
        ) : null}
      </div>
      <div className="min-w-0 lg:col-span-7 lg:pl-4">
        <ScoreIllustration />
      </div>
    </section>
  )
}
