import { useRef } from "react"
import { ArrowRight, TriangleAlert } from "lucide-react"
import { Button, buttonVariants } from "@/components/ui/button"
import { AntigravityMark, ClaudeCodeMark, CodexMark } from "@/components/brand/agent-icons"
import { IntegrationDiagram } from "@/components/landing/integration-diagram"
import { HexagonPattern } from "@/components/magicui/hexagon-pattern"
import { ShinyText } from "@/components/magicui/shiny-text"
import { useScrollProgress } from "@/lib/motion"
import { cn } from "@/lib/utils"
import type { OpenState } from "@/lib/hooks"

export function Hero({ openState, onOpen }: { openState: OpenState; onOpen: () => void }) {
  const section = useRef<HTMLElement>(null)
  // Parallax: as the hero leaves, the copy rises and fades while the diagram drifts slower.
  useScrollProgress(() => [{
    el: section.current,
    apply: (p) => section.current?.style.setProperty("--hp", Math.max(0, (p - 0.5) * 2).toFixed(4)),
  }])

  return (
    <section ref={section} aria-labelledby="hero-title" className="relative">
      <div className="mx-auto grid min-h-[min(720px,calc(100svh-4rem))] max-w-[76rem] items-center gap-8 px-4 pt-10 pb-16 sm:px-8 md:grid-cols-[minmax(0,1fr)_minmax(0,1fr)] md:gap-4 lg:grid-cols-[1fr_1.05fr] lg:pl-14">
        <div className="relative z-[2] flex min-w-0 flex-col items-start gap-6 [transform:translateY(calc(var(--hp,0)*-60px))] [opacity:calc(1-var(--hp,0)*.9)]">
          <span data-reveal style={{ ["--d" as string]: 0 }} className="inline-flex items-center gap-2.5 rounded-full border border-white/[.08] bg-sheet/60 py-1 pr-3.5 pl-1 text-[0.82rem] text-ink-soft backdrop-blur">
            <span className="rounded-full bg-ink px-2 py-0.5 text-[0.72rem] font-medium text-paper">Nuevo</span>
            <ShinyText>Misión supervisada con fases en vivo</ShinyText>
          </span>
          <h1 id="hero-title" data-reveal style={{ ["--d" as string]: 1 }} className="m-0 text-[clamp(2.3rem,5vw,4.1rem)] leading-[1.02] font-semibold tracking-[-0.04em] text-ink">
            Tú das la orden.{" "}
            <br />
            <span className="bg-[linear-gradient(90deg,#fff,#c9cbf7_55%,#8b8ff0)] bg-clip-text text-transparent">Castor dirige</span> a los agentes.
          </h1>
          <p data-reveal style={{ ["--d" as string]: 2 }} className="m-0 max-w-[44ch] text-[1.05rem] leading-relaxed text-ink-soft">
            Un director local que reparte el trabajo entre Claude, Codex y Antigravity, ejecuta las pruebas y deja un recibo de cada paso. Nada se integra sin tu aprobación.
          </p>
          <div data-reveal style={{ ["--d" as string]: 3 }} className="flex flex-wrap items-center gap-2.5">
            <Button size="lg" className="cs-primary rounded-[10px]" onClick={onOpen} disabled={openState.status === "opening"}>
              {openState.status === "opening" ? "Abriendo sesión…" : "Abrir sesión de orquestación"}
              <ArrowRight aria-hidden="true" />
            </Button>
            <a href="#como-funciona" className={cn(buttonVariants({ size: "lg" }), "cs-beam rounded-[10px]")}>Cómo funciona</a>
          </div>
          <div data-reveal style={{ ["--d" as string]: 4 }} className="flex w-full max-w-[460px] flex-wrap items-center gap-3.5 border-t border-white/[.07] pt-4 text-[0.8rem] text-ink-soft">
            <span>Coordina</span>
            <span className="inline-flex items-center gap-1.5 font-mono text-[0.78rem] text-ink"><ClaudeCodeMark className="size-3.5" />Claude Code</span>
            <span className="inline-flex items-center gap-1.5 font-mono text-[0.78rem] text-ink"><CodexMark className="size-3.5" />Codex CLI</span>
            <span className="inline-flex items-center gap-1.5 font-mono text-[0.78rem] text-ink"><AntigravityMark className="size-3.5" />Antigravity</span>
          </div>
          {openState.status === "error" ? (
            <p role="alert" className="m-0 flex max-w-md gap-2 rounded-lg border border-alert/40 bg-alert/10 p-3 text-sm text-alert">
              <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
              No se abrió ninguna sesión. Los detalles están en el panel de sesión.
            </p>
          ) : null}
        </div>
        <div className="relative z-[1] mx-auto w-full max-w-[640px] [transform:translateY(calc(var(--hp,0)*70px))_scale(calc(1-var(--hp,0)*.08))]">
          {/* A field of hexagons (Castor's shape) fades out from behind the diagram; a few cells light up in turn. */}
          <div aria-hidden="true" className="absolute -inset-[14%] [mask-image:radial-gradient(ellipse_at_center,#000_25%,transparent_70%)]">
            <HexagonPattern lit={[[3, 2], [12, 1], [14, 8], [2, 10], [9, 11], [1, 6]]} />
          </div>
          <IntegrationDiagram />
        </div>
      </div>
    </section>
  )
}
