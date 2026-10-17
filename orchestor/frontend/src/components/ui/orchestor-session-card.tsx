// ORCHESTOR Session Entry — adapted from the reference IntegrationCard
// (orchestor/design-references/integration-card.reference.txt).
//
// Same composition: an SVG of routed connector paths with a travelling dash,
// a centre mark, peripheral nodes, and a card body with one action. Changed:
// exactly three actors (ORCHESTOR, Claude Code, Codex CLI); no remote images,
// third-party logos or "#" links; no pulsing "live" ring; slow, deterministic,
// reduced-motion-aware dashes; and a real action that opens the session.
import { useId } from "react"
import { m, useReducedMotion } from "motion/react"
import { LoaderCircle, TriangleAlert } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { cn } from "@/lib/utils"
import type { Overview, Provider } from "@/lib/api"
import type { Loadable, OpenState } from "@/lib/hooks"

const VIEW_W = 564
const VIEW_H = 410

/** ORCHESTOR mark: three staff lines, one bar line, one note head. */
export function OrchestorMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 32 32" fill="none" className={className} aria-hidden="true">
      <g stroke="currentColor" strokeWidth="1.6" strokeLinecap="round">
        <path d="M5 11h22M5 16h22M5 21h22" />
        <path d="M21 6.5v19" strokeWidth="2.4" />
      </g>
      <circle cx="12" cy="11" r="3.2" fill="currentColor" />
    </svg>
  )
}

/** Monogram tile for an agent CLI. Own construction, not a vendor logo. */
function AgentGlyph({ letters, className }: { letters: string; className?: string }) {
  return (
    <svg viewBox="0 0 28 28" className={className} aria-hidden="true">
      <path d="M4 9l4 5-4 5" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
      <text x="12" y="18.5" fontFamily="IBM Plex Mono, ui-monospace, monospace" fontSize="11" fontWeight="500" fill="currentColor">
        {letters}
      </text>
    </svg>
  )
}

type Actor = { id: "claude" | "codex"; name: string; letters: string; x: number; y: number; path: string; delay: number }

// Centre is 282, 205.
const ACTORS: Actor[] = [
  { id: "claude", name: "Claude Code", letters: "cc", x: 118, y: 118, path: "M 262 205 V 133 Q 262 118 247 118 H 118", delay: 0.3 },
  { id: "codex", name: "Codex CLI", letters: "cx", x: 446, y: 292, path: "M 302 205 V 277 Q 302 292 317 292 H 446", delay: 0.6 },
]

function AnimatedPath({ d, id, delay }: { d: string; id: string; delay: number }) {
  const reduce = useReducedMotion()
  return (
    <>
      <path d={d} stroke="currentColor" strokeWidth="1" fill="none" className="text-ink/30" />
      {reduce ? null : (
        <m.path
          d={d}
          stroke={`url(#${id})`}
          strokeWidth="2"
          fill="none"
          strokeDasharray="40 260"
          // One unhurried pass when the card enters view (under 5 s, so no pause control is needed).
          initial={{ strokeDashoffset: 300 }}
          whileInView={{ strokeDashoffset: -300 }}
          viewport={{ once: true }}
          transition={{ duration: 3.2, ease: [0.4, 0, 0.2, 1], delay }}
        />
      )}
      <defs>
        <linearGradient id={id} gradientUnits="userSpaceOnUse">
          <stop offset="0%" stopColor="transparent" />
          <stop offset="50%" stopColor="var(--color-cobalt)" stopOpacity="0.85" />
          <stop offset="100%" stopColor="transparent" />
        </linearGradient>
      </defs>
    </>
  )
}

/** Conceptual coordination diagram. It is not a live DAG and shows no activity. */
export function CoordinationDiagram() {
  const uid = useId().replace(/:/g, "")
  return (
    <div className="relative h-full w-full">
      <svg className="pointer-events-none absolute inset-0 h-full w-full" viewBox={`0 0 ${VIEW_W} ${VIEW_H}`} fill="none" aria-hidden="true">
        {ACTORS.map((a) => (
          <AnimatedPath key={a.id} d={a.path} id={`${uid}-${a.id}`} delay={a.delay} />
        ))}
      </svg>

      <figure className="absolute top-1/2 left-1/2 z-20 m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-2">
        <div className="rounded-xl border border-ink/20 bg-sheet p-1 shadow-[0_1px_0_rgba(25,28,36,0.08)] sm:rounded-2xl sm:p-1.5">
          <div className="rounded-lg bg-cobalt p-1.5 text-paper sm:rounded-xl sm:p-2.5">
            <OrchestorMark className="size-6 sm:size-9" />
          </div>
        </div>
        <figcaption className="type-title rounded-sm bg-paper/85 px-1 text-[0.8rem] tracking-[0.08em] text-ink sm:text-sm">ORCHESTOR</figcaption>
      </figure>

      {ACTORS.map((a) => (
        <figure
          key={a.id}
          style={{ left: `${(a.x / VIEW_W) * 100}%`, top: `${(a.y / VIEW_H) * 100}%` }}
          className="absolute z-10 m-0 flex -translate-x-1/2 -translate-y-[22px] flex-col items-center gap-1.5 sm:-translate-y-[28px]"
        >
          <div className="flex size-11 items-center justify-center rounded-lg border border-ink/25 bg-sheet text-ink sm:size-14 sm:rounded-xl">
            <AgentGlyph letters={a.letters} className="size-6 sm:size-8" />
          </div>
          <figcaption className="rounded-sm bg-paper/85 px-1 text-[0.8rem] font-medium whitespace-nowrap sm:text-sm">{a.name}</figcaption>
        </figure>
      ))}
    </div>
  )
}

export function VisualContainer({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <div className={cn("relative flex aspect-[564/460] w-full items-center justify-center overflow-hidden bg-paper-deep/60 p-6 sm:aspect-[564/410] sm:p-8", className)}>
      {/* Staff-paper dots */}
      <div
        className="absolute inset-0 opacity-25"
        style={{ backgroundImage: "radial-gradient(circle, var(--color-ink) 1px, transparent 1px)", backgroundSize: "28px 28px" }}
      />
      <div className="pointer-events-none absolute inset-0 bg-linear-to-b from-sheet/70 from-5% via-transparent to-sheet/70" />
      <div className="relative z-10 flex h-full w-full items-center justify-center">{children}</div>
    </div>
  )
}

function cliText(p: Provider) {
  switch (p.cli.status) {
    case "DETECTED":
      return `CLI detectada: ${p.cli.version}`
    case "NOT_FOUND":
      return "CLI no encontrada en PATH"
    case "DISCOVERY_FAILED":
      return `Detección fallida: ${p.cli.reason}`
    default:
      return "CLI sin comprobar en esta ejecución"
  }
}

function ProviderStatus({ overview }: { overview: Loadable<Overview> }) {
  if (overview.status === "loading") return <p className="text-sm text-ink-soft">Consultando el servidor local…</p>
  if (overview.status === "error")
    return <p className="text-sm text-ink-soft">Estado de los agentes no disponible: el servidor local no responde.</p>
  return (
    <dl className="grid gap-3 text-sm sm:grid-cols-2">
      {overview.data.providers.map((p) => (
        <div key={p.name} className="border-l-2 border-ink/20 pl-3">
          <dt className="font-semibold">{p.label}</dt>
          <dd className="m-0 text-ink-soft">{cliText(p)}</dd>
          <dd className="m-0 text-gate-ink">
            {p.inference.status === "BLOCKED" ? (
              <>
                Inferencia bloqueada <span className="type-data">{p.inference.code}</span>
              </>
            ) : (
              "Inferencia sujeta a autorización por acción"
            )}
          </dd>
        </div>
      ))}
    </dl>
  )
}

export interface OrchestorSessionCardProps {
  overview: Loadable<Overview>
  openState: OpenState
  onOpen: () => void
  className?: string
  headingLevel?: "h2" | "h3"
}

export default function OrchestorSessionCard({ overview, openState, onOpen, className, headingLevel = "h3" }: OrchestorSessionCardProps) {
  const Heading = headingLevel
  const opening = openState.status === "opening"
  const titleId = useId()
  return (
    <Card aria-labelledby={titleId} className={cn("mx-auto flex w-full max-w-[36rem] flex-col gap-0 overflow-hidden p-0", className)}>
      <VisualContainer>
        <CoordinationDiagram />
      </VisualContainer>
      <CardContent className="flex flex-col gap-6 p-6 sm:p-8">
        <div className="flex flex-col gap-2">
          <Heading id={titleId} className="type-title text-2xl sm:text-[1.75rem]">
            Sesión de orquestación
          </Heading>
          <p className="text-ink-soft">
            ORCHESTOR coordina a Claude Code y Codex CLI sobre un plan que tú apruebas. Abrir la sesión no ejecuta ningún agente ni concede
            permisos.
          </p>
        </div>
        <ProviderStatus overview={overview} />
        <div className="flex flex-col gap-3">
          <Button
            size="lg"
            className="w-full sm:w-fit"
            onClick={onOpen}
            disabled={opening}
            aria-busy={opening}
            aria-label={opening ? "Abriendo la sesión de orquestación" : "Abrir sesión de orquestación: crea o recupera tu sesión local"}
          >
            {opening ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : null}
            {opening ? "Abriendo sesión…" : "Abrir sesión de orquestación"}
          </Button>
          <div aria-live="polite">
            {openState.status === "error" ? (
              <p role="alert" className="flex gap-2 rounded-md border border-alert/40 bg-alert/5 p-3 text-sm text-alert">
                <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
                <span>
                  {openState.error.kind === "unreachable" ? (
                    <>
                      No se abrió ninguna sesión: el servidor local no responde. Inícialo con{" "}
                      <code className="type-data">npm run api</code> en <code className="type-data">orchestor/frontend</code> y vuelve a intentarlo.
                    </>
                  ) : (
                    <>
                      No se abrió ninguna sesión: {openState.error.message} <span className="type-data">({openState.error.code})</span>
                    </>
                  )}
                </span>
              </p>
            ) : null}
          </div>
        </div>
      </CardContent>
    </Card>
  )
}
