import { SiteNav } from "@/components/landing/site-nav"
import { Hero } from "@/components/landing/hero"
import { HowItWorks } from "@/components/landing/how-it-works"
import { Architecture } from "@/components/landing/architecture"
import { SiteFooter } from "@/components/landing/site-footer"
import OrchestorSessionCard from "@/components/ui/orchestor-session-card"
import { useOpenSession, useOverview } from "@/lib/hooks"

export default function LandingPage() {
  const { state: overview } = useOverview()
  const { state: openState, open } = useOpenSession()
  return (
    <>
      <SiteNav openState={openState} onOpen={open} />
      <main id="contenido">
        <Hero openState={openState} onOpen={open} />
        <HowItWorks />
        <Architecture />
        <section id="sesion" aria-labelledby="sesion-title" className="border-t border-ink/15 bg-paper-deep/50">
          <div className="mx-auto grid max-w-[84rem] items-center gap-12 px-4 py-20 sm:px-8 lg:grid-cols-12 lg:py-28">
            <div className="lg:col-span-5">
              <h2 id="sesion-title" className="type-title text-[clamp(2.2rem,4.6vw,3.6rem)]">
                Tu sesión, con el estado real del motor
              </h2>
              <p className="measure mt-5 text-ink-soft">
                Si ya tienes una sesión local, la recuperas con su historial. Si no, se crea una nueva. Dentro verás el plan, el grafo de tareas,
                los recibos y lo que falta para avanzar, sin datos inventados.
              </p>
            </div>
            <div className="lg:col-span-7">
              <OrchestorSessionCard overview={overview} openState={openState} onOpen={open} headingLevel="h3" />
            </div>
          </div>
        </section>
      </main>
      <SiteFooter />
    </>
  )
}
