import { useRef } from "react"
import { Link } from "react-router"
import { Button } from "@/components/ui/button"
import { CastorGlyph, CastorTile } from "@/components/brand/castor-emblem"
import { cn } from "@/lib/utils"
import type { OpenState } from "@/lib/hooks"

/** Kept for other pages: the new glyph replaces the former three-log mark. */
export function CastorMark({ className }: { className?: string }) {
  return <CastorGlyph className={cn("size-7", className)} />
}

// "Castor" is a provisional name for ORCHESTOR; the badge says so wherever the brand appears.
export function BrandLockup({ tone = "light" }: { tone?: "light" | "dark" }) {
  return (
    <span translate="no" className="flex items-center gap-2.5">
      <CastorTile />
      <span className="text-[1.05rem] leading-none font-semibold tracking-[-0.01em]">Castor</span>
      <span className={cn("hidden rounded border px-1.5 py-px font-mono text-[0.62rem] leading-tight sm:inline-block", tone === "dark" ? "border-white/15 text-white/60" : "border-ink/20 text-ink-soft")}>provisional</span>
    </span>
  )
}

const LINKS = [
  { href: "#como-funciona", label: "Cómo funciona" },
  { href: "#estado", label: "Estado del motor" },
  { href: "#sesion", label: "Sesión" },
  { href: "#precios", label: "Precios" },
]

export function SiteNav({ openState, onOpen }: { openState: OpenState; onOpen: () => void }) {
  const indicator = useRef<HTMLSpanElement>(null)
  const moveTo = (el: HTMLElement | null) => {
    const ind = indicator.current
    if (!ind) return
    if (!el) { ind.style.opacity = "0"; return }
    // Measure against the pill itself, whatever the link's own offset parent is.
    const pill = ind.parentElement!.getBoundingClientRect(), box = el.getBoundingClientRect()
    ind.style.opacity = "1"
    ind.style.width = `${box.width}px`
    ind.style.transform = `translateX(${box.left - pill.left - 1}px)`
  }
  return (
    <header className="sticky top-0 z-40 border-b border-white/[.06] bg-paper/85 backdrop-blur-md">
      <a href="#contenido" className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-4 focus:z-50 focus:rounded focus:bg-ink focus:px-3 focus:py-2 focus:text-paper">
        Saltar al contenido
      </a>
      <nav aria-label="Principal" className="mx-auto flex h-16 max-w-[76rem] items-center justify-between gap-6 px-4 sm:px-8">
        <Link to="/" className="rounded-md" aria-label="Castor (nombre provisional de ORCHESTOR), inicio">
          <BrandLockup tone="dark" />
        </Link>
        <div className="relative hidden rounded-full border border-white/[.07] bg-sheet/60 p-[3px] md:block" onMouseLeave={() => moveTo(null)}>
          <span ref={indicator} aria-hidden="true" className="pointer-events-none absolute top-[3px] bottom-[3px] left-0 rounded-full bg-white/[.08] opacity-0 transition-[transform,width,opacity] duration-300 ease-[cubic-bezier(.34,1.4,.64,1)]" />
          <ul className="relative m-0 flex list-none items-center gap-0.5 p-0 text-[0.85rem]">
            {LINKS.map((l) => (
              <li key={l.href}>
                <a className="block rounded-full px-3.5 py-1.5 text-ink-soft transition-colors hover:text-ink focus-visible:text-ink focus-visible:outline-2 focus-visible:outline-river" href={l.href} onMouseEnter={(e) => moveTo(e.currentTarget)} onFocus={(e) => moveTo(e.currentTarget)} onBlur={() => moveTo(null)}>
                  {l.label}
                </a>
              </li>
            ))}
          </ul>
        </div>
        <Button size="sm" className="cs-primary" onClick={onOpen} disabled={openState.status === "opening"} aria-label="Abrir sesión de orquestación">
          {openState.status === "opening" ? "Abriendo…" : "Abrir sesión"}
        </Button>
      </nav>
    </header>
  )
}
