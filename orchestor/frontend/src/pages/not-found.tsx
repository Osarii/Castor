import { Link } from "react-router"
import { buttonVariants } from "@/components/ui/button"

export default function NotFoundPage() {
  return (
    <main id="contenido" className="mx-auto flex min-h-dvh max-w-xl flex-col items-start justify-center gap-6 px-4">
      <h1 className="type-title text-4xl">Esta página no existe</h1>
      <p className="text-ink-soft">La dirección no corresponde a ninguna vista de ORCHESTOR.</p>
      <Link to="/" className={buttonVariants({ variant: "ink" })}>
        Volver a la portada
      </Link>
    </main>
  )
}
