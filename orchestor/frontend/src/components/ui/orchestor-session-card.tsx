// ORCHESTOR Session Entry — adapted from the reference IntegrationCard
// (orchestor/design-references/integration-card.reference.txt).
//
// Same composition: an SVG of routed connector paths with a travelling dash,
// a centre mark, peripheral nodes, and a card body with one action. Changed:
// exactly three actors (Castor, Claude Code, Codex CLI); no remote images,
// third-party logos or "#" links; no pulsing "live" ring; slow, deterministic,
// dashes that stop under reduced motion (CSS); and a real action that opens the session.
import { useId, type ReactNode } from "react"
import { ClaudeCodeMark, CodexMark } from "@/components/brand/agent-icons"
import { CastorGlyph } from "@/components/brand/castor-emblem"
import { LoaderCircle, TriangleAlert } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card, CardContent } from "@/components/ui/card"
import { cn } from "@/lib/utils"
import { explicar } from "@/lib/explicar"
import type { Overview, Provider } from "@/lib/api"
import type { Loadable, OpenState } from "@/lib/hooks"

const VIEW_W = 564
const VIEW_H = 260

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

type Actor = { id: "claude" | "codex"; name: string; x: number; y: number; path: string; icon: ReactNode }

// Centre is 282, 120: one agent on each side, joined by routed connectors.
const ACTORS: Actor[] = [
  { id: "claude", name: "Claude Code", x: 92, y: 120, path: "M 250 120 H 92", icon: <ClaudeCodeMark className="size-5" /> },
  { id: "codex", name: "Codex CLI", x: 472, y: 120, path: "M 314 120 H 472", icon: <CodexMark className="size-5" /> },
]

/** Conceptual coordination diagram. It is not a live DAG and shows no activity; the beam is decorative. */
export function CoordinationDiagram() {
  const pct = (v: number, of: number) => `${(v / of) * 100}%`
  return (
    <div className="relative w-full" style={{ aspectRatio: `${VIEW_W} / ${VIEW_H}` }}>
      <div aria-hidden="true" className="absolute inset-[18%_22%] rounded-full bg-[radial-gradient(closest-side,rgba(139,143,240,.18),transparent)] blur-2xl" />
      <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" viewBox={`0 0 ${VIEW_W} ${VIEW_H}`} fill="none" aria-hidden="true">
        {ACTORS.map((a, i) => (
          <g key={a.id}>
            <path d={a.path} className="cs-integ-line" />
            <path d={a.path} className="cs-integ-dash" style={{ animationDelay: `-${i * 2}s` }} />
          </g>
        ))}
      </svg>
      <figure className="absolute z-20 m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-2" style={{ left: pct(282, VIEW_W), top: pct(120, VIEW_H) }}>
        <span className="rounded-[18px] border border-white/12 bg-sheet p-1.5 shadow-[0_0_0_6px_rgba(139,143,240,.05),0_24px_60px_-20px_rgba(139,143,240,.55)]">
          <span className="grid size-14 place-items-center rounded-[13px] bg-[linear-gradient(145deg,#1d1e22,#0f1011)] text-ink">
            <CastorGlyph className="size-8" />
          </span>
        </span>
        <figcaption className="text-[13px] font-medium whitespace-nowrap text-ink">Castor</figcaption>
      </figure>
      {ACTORS.map((a) => (
        <figure key={a.id} className="absolute z-10 m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-1.5" style={{ left: pct(a.x, VIEW_W), top: pct(a.y, VIEW_H) }}>
          <span className="cs-node grid size-12 place-items-center rounded-xl border border-white/12 bg-sheet text-ink shadow-[0_10px_30px_-12px_rgba(0,0,0,.9)]">{a.icon}</span>
          <figcaption className="rounded bg-paper/70 px-1.5 font-mono text-[11px] whitespace-nowrap text-ink-soft">{a.name}</figcaption>
        </figure>
      ))}
    </div>
  )
}

export function VisualContainer({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <div className={cn("castor-dark relative flex w-full items-center justify-center overflow-hidden border-b border-white/[.07] bg-paper px-6 py-8", className)}>
      <div aria-hidden="true" className="absolute inset-0 [background-image:radial-gradient(circle,rgba(255,255,255,.12)_1px,transparent_1px)] [background-size:24px_24px] [mask-image:radial-gradient(ellipse_at_center,#000_25%,transparent_75%)]" />
      <div className="relative z-10 w-full max-w-[30rem]">{children}</div>
    </div>
  )
}

function cliText(p: Provider) {
  switch (p.cli.status) {
    case "DETECTED":
      return `CLI detectada: ${p.cli.version}`
    case "NOT_FOUND":
      return "CLI no encontrada en PATH"
    case "DISCOVERY_FAILED": {
      const exp = p.cli.reason ? explicar(p.cli.reason) : null
      return exp ? `Detección fallida: ${exp.titulo}` : `Detección fallida: ${p.cli.reason}`
    }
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
                Lanzador genérico B2 no disponible <span className="type-data">{p.inference.code}</span>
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
            Castor coordina a Claude Code y Codex CLI sobre un plan que tú apruebas. Abrir la sesión no ejecuta ningún agente ni concede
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
                      No se abrió ninguna sesión: {explicar(openState.error.code, { detalle: openState.error.message }).titulo}. {explicar(openState.error.code, { detalle: openState.error.message }).detalle}{" "}
                      <span className="type-data font-mono text-xs">({openState.error.code})</span>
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
