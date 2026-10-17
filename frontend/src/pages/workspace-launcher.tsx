import { Link } from "react-router"
import OrchestorSessionCard from "@/components/ui/orchestor-session-card"
import { BrandLockup } from "@/components/landing/site-nav"
import { useOpenSession, useOverview } from "@/lib/hooks"

/** Legacy explicit session launcher, kept available at /workspace/launcher. */
export default function WorkspaceLauncherPage() {
  const { state: overview } = useOverview()
  const { state: openState, open } = useOpenSession()
  return (
    <div className="min-h-dvh">
      <header className="border-b border-ink/15">
        <div className="mx-auto flex h-16 max-w-[84rem] items-center px-4 sm:px-8">
          <Link to="/" className="rounded-sm" aria-label="OSARII ORCHESTOR, volver a la portada">
            <BrandLockup />
          </Link>
        </div>
      </header>
      <main id="contenido" className="mx-auto flex max-w-[84rem] flex-col items-center gap-8 px-4 py-14 sm:px-8">
        <h1 className="type-title text-center text-[clamp(2rem,4vw,3rem)]">Mission Control</h1>
        <p className="measure text-center text-ink-soft">
          Abre o recupera tu sesión local para entrar. Abrirla no ejecuta agentes ni concede permisos.
        </p>
        <OrchestorSessionCard overview={overview} openState={openState} onOpen={open} headingLevel="h2" />
      </main>
    </div>
  )
}
