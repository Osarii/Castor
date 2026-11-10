import { useEffect, useRef, useState } from "react"
import { ArrowRight, Check } from "lucide-react"
import { buttonVariants } from "@/components/ui/button"
import { SplitHeading } from "@/components/landing/landing-sections"
import { prefersReducedMotion, trackPointer } from "@/lib/motion"
import { cn } from "@/lib/utils"

type Billing = "mensual" | "anual"

type Plan = {
  id: string
  name: string
  audience: string
  /** Monthly price in USD; null means the plan is quoted by sales. */
  monthly: number | null
  /** Header above the checklist; each plan lists only what it adds to the previous one. */
  includes: string
  features: string[]
  cta: string
  featured?: boolean
}

// Annual billing charges 10 months and gives 2 for free.
const ANNUAL_MONTHS = 10

const PLANS: Plan[] = [
  {
    id: "gratis",
    name: "Gratis",
    audience: "Para estudiantes de programación y para probar Castor.",
    monthly: 0,
    includes: "Para empezar:",
    features: ["2 proyectos al mes", "Apps de hasta 3 fases", "Inicio de sesión y tickets listos para usar", "Cada fase probada y auditada", "Gana créditos viendo anuncios mientras se construye tu app"],
    cta: "Empezar gratis",
  },
  {
    id: "basico",
    name: "Básico",
    audience: "Para desarrolladores que construyen por su cuenta.",
    monthly: 10,
    includes: "Todo lo de Gratis, más:",
    features: ["5 proyectos al mes", "Apps de hasta 5 fases", "Los 7 módulos: CRM, citas, facturación, inventario y más", "Revisión con las 29 reglas de calidad", "Paletas y efectos animados para tus apps", "Soporte por correo"],
    cta: "Elegir Básico",
  },
  {
    id: "premium",
    name: "Premium",
    audience: "Para quien entrega proyectos todas las semanas.",
    monthly: 20,
    includes: "Todo lo de Básico, más:",
    features: ["Proyectos ilimitados", "Hasta 8 fases que avanzan en paralelo", "Claude, Codex y Gemini trabajando a la vez", "Auditorías más rápidas", "Modo ahorro: tu cuota de IA rinde más", "Soporte prioritario"],
    cta: "Elegir Premium",
    featured: true,
  },
  {
    id: "organizaciones",
    name: "Empresa y Ultimate",
    audience: "Para equipos, agencias y universidades.",
    monthly: null,
    includes: "Todo lo de Premium, más:",
    features: ["Licencias según el tamaño de tu equipo", "Módulos privados o hechos a la medida", "Nada se integra sin aprobación humana", "Bitácora, límites de gasto e inicio de sesión único (SSO)", "Acuerdo de servicio y un ingeniero que te acompaña"],
    cta: "Cotizar con ventas",
  },
]

const COUNT_MS = 900

/**
 * Counts up to the price: from 0 when the card first enters the viewport, and from the
 * previous price when billing changes. Without IntersectionObserver or requestAnimationFrame
 * (tests) or with reduced motion it shows the final value at once.
 */
function CountUpPrice({ value }: { value: number }) {
  const ref = useRef<HTMLSpanElement>(null)
  const shown = useRef(0)
  const animate = () => !prefersReducedMotion() && typeof IntersectionObserver !== "undefined" && typeof requestAnimationFrame === "function"
  const [display, setDisplay] = useState(() => (animate() ? 0 : value))
  const [visible, setVisible] = useState(() => !animate())

  useEffect(() => {
    if (visible || !ref.current) return undefined
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((e) => e.isIntersecting)) { setVisible(true); observer.disconnect() }
    }, { threshold: 0.4 })
    observer.observe(ref.current)
    return () => observer.disconnect()
  }, [visible])

  useEffect(() => {
    if (!visible) return undefined
    if (!animate()) { shown.current = value; setDisplay(value); return undefined }
    const from = shown.current
    const start = performance.now()
    let frame = 0
    const step = (now: number) => {
      const t = Math.min(1, Math.max(0, (now - start) / COUNT_MS))
      const current = Math.round(from + (value - from) * (1 - (1 - t) ** 4))
      shown.current = current
      setDisplay(current)
      if (t < 1) frame = requestAnimationFrame(step)
    }
    frame = requestAnimationFrame(step)
    return () => cancelAnimationFrame(frame)
  }, [value, visible])

  return (
    <span ref={ref} className="tabular-nums">
      <span aria-hidden="true">{display}</span>
      <span className="sr-only">{value}</span>
    </span>
  )
}

function BillingToggle({ billing, onChange }: { billing: Billing; onChange: (b: Billing) => void }) {
  return (
    <div role="radiogroup" aria-label="Periodo de facturación" className="inline-flex items-center gap-1 rounded-full border border-white/[.08] bg-sheet p-1 text-sm">
      {(["mensual", "anual"] as const).map((b) => (
        <button
          key={b}
          type="button"
          role="radio"
          aria-checked={billing === b}
          onClick={() => onChange(b)}
          className={cn(
            "inline-flex items-center gap-2 rounded-full px-4 py-1.5 transition-colors focus-visible:outline-2 focus-visible:outline-river",
            billing === b ? "bg-ink text-paper" : "text-ink-soft hover:text-ink",
          )}
        >
          {b === "anual" ? "Anual" : "Mensual"}
          {b === "anual" ? <span className={cn("rounded-full px-2 py-0.5 text-[0.7rem] font-medium", billing === b ? "bg-paper/15 text-paper" : "bg-river/15 text-river")}>2 meses gratis</span> : null}
        </button>
      ))}
    </div>
  )
}

function PlanCard({ plan, billing, d }: { plan: Plan; billing: Billing; d: number }) {
  const amount = plan.monthly === null ? null : billing === "anual" ? plan.monthly * ANNUAL_MONTHS : plan.monthly
  return (
    <article
      data-reveal
      style={{ ["--d" as string]: d }}
      onPointerMove={trackPointer}
      aria-labelledby={`plan-${plan.id}`}
      className={cn(
        "cs-spot relative flex flex-col rounded-2xl border bg-sheet p-6 transition-transform duration-300 hover:-translate-y-0.5",
        plan.featured ? "border-river/60 shadow-[0_0_0_1px_rgba(142,166,255,.25),0_18px_50px_rgba(139,143,240,.18)]" : "border-white/[.07]",
      )}
    >
      {plan.featured ? (
        <span className="absolute -top-3 left-6 rounded-full border border-river/50 bg-paper px-3 py-0.5 text-[0.72rem] font-medium text-river">Más elegido</span>
      ) : null}
      <h3 id={`plan-${plan.id}`} className="m-0 text-[1.05rem] font-medium tracking-[-0.01em] text-ink">{plan.name}</h3>
      <p className="m-0 mt-1.5 min-h-[2.8em] text-sm leading-relaxed text-ink-soft">{plan.audience}</p>
      <div className="mt-6 flex min-h-[3.25rem] items-end gap-1.5">
        {amount === null ? (
          <span className="text-[1.6rem] leading-none font-semibold tracking-[-0.02em] text-ink">A la medida</span>
        ) : (
          <>
            <span className="pb-1 text-sm text-ink-soft">USD</span>
            <span className="text-[2.6rem] leading-none font-semibold tracking-[-0.03em] text-ink"><CountUpPrice value={amount} /></span>
            <span className="pb-1 text-sm text-ink-soft">{amount === 0 ? "para siempre" : `/ ${billing === "anual" ? "año" : "mes"}`}</span>
          </>
        )}
      </div>
      <p className="m-0 mt-2 min-h-[1.25rem] text-xs text-ink-soft">
        {amount === null ? "Se cotiza según licencias, módulos y soporte." : amount === 0 ? "Sin tarjeta de crédito." : billing === "anual" ? `Equivale a USD ${plan.monthly! * 12} al año pagando mes a mes.` : "Se cancela cuando quieras."}
      </p>
      <a
        href="#sesion"
        className={cn(buttonVariants({ size: "lg" }), "mt-5 w-full rounded-[10px]", plan.featured ? "cs-primary" : "cs-beam")}
      >
        {plan.cta}<ArrowRight aria-hidden="true" />
      </a>
      <p className="m-0 mt-6 border-t border-white/[.07] pt-5 text-xs font-medium text-ink-soft">{plan.includes}</p>
      <ul className="m-0 mt-3 list-none space-y-2.5 p-0 text-sm">
        {plan.features.map((f) => (
          <li key={f} className="flex items-start gap-2.5 text-ink">
            <Check aria-hidden="true" className="mt-0.5 size-4 shrink-0 text-ok" />
            <span>{f}</span>
          </li>
        ))}
      </ul>
    </article>
  )
}

export function Pricing() {
  const [billing, setBilling] = useState<Billing>("mensual")
  return (
    <section id="precios" aria-labelledby="precios-title" className="relative mx-auto max-w-[72rem] px-4 py-24 sm:px-8">
      <div className="mx-auto max-w-[44rem] text-center">
        <p data-reveal className="m-0 mb-3.5 inline-flex items-center gap-2 text-[0.82rem] text-river">
          <span aria-hidden="true" className="size-1.5 rotate-45 bg-river" />
          Precios
        </p>
        <SplitHeading id="precios-title" text="Pon a trabajar juntas las IAs que ya pagas." className="mx-auto m-0 max-w-[20ch] text-[clamp(2rem,4vw,2.75rem)] leading-[1.05] font-semibold tracking-[-0.03em] text-ink" />
        <p data-reveal style={{ ["--d" as string]: 2 }} className="mx-auto m-0 mt-4 max-w-[54ch] leading-relaxed text-ink-soft">
          Castor orquesta tus suscripciones de IA; no las reemplaza. Necesitas al menos dos (Claude, ChatGPT con Codex o Gemini). El sandbox, los canarios y las pruebas van en todos los planes.
        </p>
        <div data-reveal style={{ ["--d" as string]: 3 }} className="mt-8 flex justify-center">
          <BillingToggle billing={billing} onChange={setBilling} />
        </div>
      </div>
      <div className="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {PLANS.map((plan, i) => <PlanCard key={plan.id} plan={plan} billing={billing} d={i} />)}
      </div>
    </section>
  )
}
