import { Link } from "react-router"
import { Button } from "@/components/ui/button"
import type { OpenState } from "@/lib/hooks"

export function BrandLockup() {
  return (
    <span translate="no" className="flex items-baseline gap-2.5">
      <span className="type-wide text-[1.3rem] leading-none lowercase">osarii</span>
      <span aria-hidden="true" className="text-ink/35">/</span>
      <span className="type-title text-[0.95rem] tracking-[0.12em]">ORCHESTOR</span>
    </span>
  )
}

export function SiteNav({ openState, onOpen }: { openState: OpenState; onOpen: () => void }) {
  return (
    <header className="sticky top-0 z-40 border-b border-ink/15 bg-paper/92 backdrop-blur-sm supports-[backdrop-filter]:bg-paper/80">
      <a href="#contenido" className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-4 focus:z-50 focus:rounded focus:bg-ink focus:px-3 focus:py-2 focus:text-paper">
        Saltar al contenido
      </a>
      <nav aria-label="Principal" className="mx-auto flex h-16 max-w-[84rem] items-center justify-between gap-6 px-4 sm:px-8">
        <Link to="/" className="rounded-sm" aria-label="OSARII ORCHESTOR, inicio">
          <BrandLockup />
        </Link>
        <ul className="hidden items-center gap-7 text-[0.95rem] md:flex">
          <li><a className="rounded-sm text-ink/80 hover:text-ink" href="#como-funciona">Cómo funciona</a></li>
          <li><a className="rounded-sm text-ink/80 hover:text-ink" href="#arquitectura">Arquitectura</a></li>
          <li><a className="rounded-sm text-ink/80 hover:text-ink" href="#sesion">Sesión</a></li>
        </ul>
        <Button size="sm" variant="ink" onClick={onOpen} disabled={openState.status === "opening"} aria-label="Abrir sesión de orquestación">
          {openState.status === "opening" ? "Abriendo…" : "Abrir sesión"}
        </Button>
      </nav>
    </header>
  )
}
