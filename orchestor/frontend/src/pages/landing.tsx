import { useRef } from "react"
import { SiteNav } from "@/components/landing/site-nav"
import { Hero } from "@/components/landing/hero"
import { SiteFooter } from "@/components/landing/site-footer"
import { EngineStatus, FinalCta, HowItWorks, SplitHeading, SystemMarquee } from "@/components/landing/landing-sections"
import { Pricing } from "@/components/landing/pricing"
import OrchestorSessionCard from "@/components/ui/orchestor-session-card"
import { useOpenSession, useOverview } from "@/lib/hooks"
import { usePauseOffscreen, useReveal, useScrollProgress } from "@/lib/motion"

export default function LandingPage() {
  const { state: overview, reload } = useOverview()
  const { state: openState, open } = useOpenSession()
  const root = useRef<HTMLDivElement>(null)
  const bar = useRef<HTMLDivElement>(null)
  const main = useRef<HTMLElement>(null)
  useReveal(root)
  usePauseOffscreen(main)
  // Thin reading-progress bar for the whole landing.
  useScrollProgress(() => [{
    el: root.current,
    apply: () => {
      const r = root.current?.getBoundingClientRect()
      if (r) bar.current?.style.setProperty("--sp", Math.min(1, Math.max(0, -r.top / Math.max(1, r.height - window.innerHeight))).toFixed(4))
    },
  }])

  return (
    <div ref={root} className="castor-dark relative min-h-dvh [overflow:clip]">
      <div ref={bar} aria-hidden="true" className="fixed inset-x-0 top-0 z-50 h-0.5">
        <div className="h-full origin-left bg-[linear-gradient(90deg,#8b8ff0,#fff)] shadow-[0_0_10px_rgba(139,143,240,.6)] [transform:scaleX(var(--sp,0))]" />
      </div>
      {/* A still, quiet backdrop: a soft violet glow behind the hero diagram and a faint light top-left. */}
      <div aria-hidden="true" className="pointer-events-none absolute inset-x-0 top-0 z-0 h-[1100px] [background:radial-gradient(42%_38%_at_72%_34%,rgba(139,143,240,.16),transparent_70%),radial-gradient(38%_30%_at_12%_6%,rgba(230,232,238,.06),transparent_70%)]" />
      <div className="relative z-[1]">
        <SiteNav openState={openState} onOpen={open} />
        <main id="contenido" ref={main}>
          <Hero openState={openState} onOpen={open} />
          <SystemMarquee />
          <HowItWorks />
          <EngineStatus overview={overview} onRetry={reload} />
          <section id="sesion" aria-labelledby="sesion-title" className="relative mx-auto grid max-w-[66rem] items-center gap-10 px-4 pb-24 sm:px-8 lg:grid-cols-12">
            <div className="lg:col-span-5">
              <p data-reveal className="m-0 mb-3.5 text-[0.82rem] text-river">◆ Tu sesión</p>
              <SplitHeading id="sesion-title" text="Continúa o abre tu sesión de trabajo." className="m-0 text-[clamp(1.9rem,3.6vw,2.5rem)] leading-[1.06] font-semibold tracking-[-0.03em] text-ink" />
              <p data-reveal style={{ ["--d" as string]: 2 }} className="m-0 mt-4 max-w-[44ch] leading-relaxed text-ink-soft">
                Recupera tu sesión local o crea una nueva. Consulta el plan, las tareas y los recibos desde un mismo lugar.
              </p>
            </div>
            <div data-reveal style={{ ["--d" as string]: 1 }} className="lg:col-span-7">
              <OrchestorSessionCard overview={overview} openState={openState} onOpen={open} headingLevel="h3" className="border-white/[.08] bg-sheet" />
            </div>
          </section>
          <Pricing />
          <FinalCta openState={openState} onOpen={open} />
        </main>
        <SiteFooter />
      </div>
    </div>
  )
}
