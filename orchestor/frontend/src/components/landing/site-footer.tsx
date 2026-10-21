import { Link } from "react-router"
import { BrandLockup } from "@/components/landing/site-nav"

const linkClass = "w-fit text-ink-soft transition-[color,background-size] duration-300 [background:linear-gradient(currentColor,currentColor)_0_100%/0_1px_no-repeat] hover:text-ink hover:[background-size:100%_1px]"

export function SiteFooter() {
  return (
    <footer className="relative z-[1] border-t border-white/[.06]">
      <div className="mx-auto grid max-w-[76rem] gap-8 px-4 py-10 text-sm sm:px-8 md:grid-cols-[1.6fr_1fr_1fr_1fr]">
        <div>
          <BrandLockup tone="dark" />
          <p className="m-0 mt-3 max-w-[32ch] text-ink-soft">Nombre provisional de ORCHESTOR. Un director local para tus agentes de código.</p>
        </div>
        <nav aria-label="Producto" className="flex flex-col gap-2">
          <span className="mb-1 font-medium text-ink">Producto</span>
          <a className={linkClass} href="#como-funciona">Cómo funciona</a>
          <a className={linkClass} href="#estado">Estado del motor</a>
        </nav>
        <nav aria-label="Sesión" className="flex flex-col gap-2">
          <span className="mb-1 font-medium text-ink">Sesión</span>
          <a className={linkClass} href="#sesion">Abrir sesión</a>
          <Link className={linkClass} to="/workspace">Mission Control</Link>
        </nav>
        <div className="flex flex-col gap-2">
          <span className="mb-1 font-medium text-ink">Local</span>
          <span className="inline-flex w-fit items-center gap-2 rounded-full border border-white/10 px-2.5 py-0.5 font-mono text-[0.72rem] text-ink-soft">
            <span aria-hidden="true" className="size-1.5 rounded-full bg-ok" />127.0.0.1 · sin nube
          </span>
        </div>
      </div>
    </footer>
  )
}
