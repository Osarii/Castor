import { Fragment, useEffect, useRef, useState, type ReactNode } from "react"
import { ArrowRight, RotateCw } from "lucide-react"
import { Button, buttonVariants } from "@/components/ui/button"
import { StatusBadge, type BadgeTone } from "@/components/ui/status-badge"
import { AntigravityMark, ClaudeCodeMark, CodexMark } from "@/components/brand/agent-icons"
import { CastorGlyph } from "@/components/brand/castor-emblem"
import { FlowIcon, ShieldCheckIcon } from "@/components/icons/huge"
import { IntegrationDiagram } from "@/components/landing/integration-diagram"
import { api, type MissionReadiness, type Overview, type Provider } from "@/lib/api"
import type { Loadable, OpenState } from "@/lib/hooks"
import { trackPointer, useScrollProgress } from "@/lib/motion"
import { cn } from "@/lib/utils"

/** A heading whose words rise in one after another once it reaches the viewport. */
export function SplitHeading({ as: Tag = "h2", id, text, className }: { as?: "h2" | "h3"; id?: string; text: string; className?: string }) {
  return (
    <Tag id={id} data-split className={className}>
      {text.split(" ").map((word, i, words) => (
        <Fragment key={`${word}-${i}`}>
          <span className="w" style={{ ["--i" as string]: i }}>{word}</span>
          {i < words.length - 1 ? " " : null}
        </Fragment>
      ))}
    </Tag>
  )
}

const Eyebrow = ({ children }: { children: ReactNode }) => (
  <p data-reveal className="m-0 mb-3.5 inline-flex items-center gap-2 text-[0.82rem] text-river">
    <span aria-hidden="true" className="size-1.5 rotate-45 bg-river" />
    {children}
  </p>
)

const Card = ({ className, children, d = 0 }: { className?: string; children: ReactNode; d?: number }) => (
  <article data-reveal style={{ ["--d" as string]: d }} onPointerMove={trackPointer} className={cn("cs-spot flex flex-col rounded-2xl border border-white/[.07] bg-sheet p-6 transition-transform duration-300 hover:-translate-y-0.5", className)}>
    {children}
  </article>
)

const CardHead = ({ n, title, body }: { n: string; title: string; body: string }) => (
  <div className="mb-5">
    <span className="font-mono text-xs text-ink-soft">{n}</span>
    <h3 className="m-0 mt-2.5 text-[1.05rem] font-medium tracking-[-0.01em] text-ink">{title}</h3>
    <p className="m-0 mt-1.5 max-w-[46ch] text-sm leading-relaxed text-ink-soft">{body}</p>
  </div>
)

export function HowItWorks() {
  return (
    <section id="como-funciona" aria-labelledby="como-title" className="relative mx-auto max-w-[66rem] px-4 py-24 sm:px-8">
      <Eyebrow>Cómo funciona</Eyebrow>
      <SplitHeading id="como-title" text="De la orden al recibo, sin perder el control." className="m-0 max-w-[17ch] text-[clamp(2rem,4vw,2.75rem)] leading-[1.05] font-semibold tracking-[-0.03em] text-ink" />
      <p data-reveal style={{ ["--d" as string]: 2 }} className="m-0 mt-4 max-w-[54ch] leading-relaxed text-ink-soft">
        Castor convierte una orden en un contrato de misión, reparte el trabajo y verifica el resultado con sus propias pruebas.
      </p>
      <div className="mt-11 grid gap-3 md:grid-cols-6">
        <Card className="md:col-span-4">
          <CardHead n="01 · Ordena" title="Una orden, un contrato" body="Escribes el objetivo; Castor fija qué agente toca qué archivos y con qué límites (S0)." />
          <div className="mt-auto rounded-xl border border-white/[.07] bg-paper px-2.5 pt-1.5 pb-2.5 [&_.cs-integ-line]:stroke-white/25">
            <IntegrationDiagram variant="flow" />
          </div>
        </Card>
        <Card className="md:col-span-2" d={1}>
          <CardHead n="02 · Alcance" title="Cada agente en su carril" body="Si un agente escribe fuera de su alcance, la misión se detiene." />
          <ul className="m-0 mt-auto list-none space-y-1.5 rounded-xl border border-white/[.07] bg-paper p-2 pt-2 font-mono text-[11px]">
            {([[<CodexMark key="c" className="size-3.5" />, "mission-control-events.js", true], [<AntigravityMark key="a" className="size-3.5" />, "run-insights.js", true], [null, "package.json", false]] as const).map(([mark, file, ok]) => (
              <li key={file} className={cn("flex min-w-0 items-center gap-2 rounded-lg px-2 py-1.5", ok ? "bg-white/[.03] text-ink" : "bg-alert/[.08] text-alert")}>
                <span aria-hidden="true" className="grid size-5 shrink-0 place-items-center rounded-md border border-white/10 bg-sheet text-ink-soft">{mark ?? "·"}</span>
                <span className={cn("min-w-0 flex-1 truncate", !ok && "line-through opacity-80")}>{file}</span>
                <span className={cn("shrink-0", ok ? "text-ok" : "text-alert")}>{ok ? "✓" : "✗"}<span className="sr-only">{ok ? " dentro del alcance" : " fuera del alcance"}</span></span>
              </li>
            ))}
          </ul>
        </Card>
        <Card className="md:col-span-3" d={2}>
          <CardHead n="03 · Límites" title="Presupuesto a la vista" body="Invocaciones, reparaciones y tiempo por invocación: campos del manifiesto S0, fijados antes de empezar." />
          <dl className="m-0 mt-auto grid gap-1 rounded-xl border border-white/[.07] bg-paper p-3.5 text-xs text-ink-soft">
            {[["Invocaciones", "max_provider_invocations"], ["Reparaciones", "max_repairs"], ["Tiempo por invocación", "timeout_per_invocation_ms"]].map(([k, v]) => (
              <div key={k} className="flex items-center justify-between gap-3 border-b border-dashed border-white/[.08] py-1 last:border-0"><dt>{k}</dt><dd className="m-0 truncate font-mono text-[11px] text-ink">{v}</dd></div>
            ))}
          </dl>
        </Card>
        <Card className="md:col-span-3" d={3}>
          <CardHead n="04 · Verifica" title="Un recibo por cada paso" body="Pruebas de aceptación, auditoría y evidencia guardada en disco." />
          <dl className="m-0 mt-auto grid gap-1 rounded-xl border border-white/[.07] bg-paper p-3.5 font-mono text-xs text-ink-soft">
            {[["acceptance", "node --test"], ["audit", "Claude · Auditor"], ["evidence", "evidence/<run_id>.json"]].map(([k, v]) => (
              <div key={k} className="flex justify-between gap-3 border-b border-dashed border-white/[.08] py-1 last:border-0"><dt>{k}</dt><dd className="m-0 text-ink">{v}</dd></div>
            ))}
          </dl>
        </Card>
      </div>
    </section>
  )
}

const PARTS = ["Claude Code", "Codex CLI", "Antigravity", "node --test", "Git worktrees", "Plan v2", "DAG de tareas", "Recibos SHA-256"]

export function SystemMarquee() {
  const track = useRef<HTMLDivElement>(null)
  // Scroll velocity nudges the strip: it leans and speeds up, then settles.
  useEffect(() => {
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return
    let last = window.scrollY, vel = 0, raf = 0
    const tick = () => {
      vel *= 0.86
      const el = track.current
      if (el) {
        el.style.setProperty("--skew", `${Math.max(-8, Math.min(8, -vel * 0.25)).toFixed(2)}deg`)
        const anim = el.getAnimations?.()[0]
        if (anim) anim.playbackRate = 1 + Math.min(6, Math.abs(vel) * 0.12)
      }
      raf = Math.abs(vel) > 0.05 ? requestAnimationFrame(tick) : 0
    }
    const onScroll = () => {
      vel = vel * 0.8 + (window.scrollY - last) * 0.2
      last = window.scrollY
      if (!raf) raf = requestAnimationFrame(tick)
    }
    window.addEventListener("scroll", onScroll, { passive: true })
    return () => { window.removeEventListener("scroll", onScroll); cancelAnimationFrame(raf) }
  }, [])
  return (
    <div aria-hidden="true" className="cs-marquee relative overflow-hidden border-y border-white/[.06] py-4">
      <div ref={track} className="cs-marquee-track flex w-max gap-14 font-mono text-[0.8rem] text-ink-soft transition-transform duration-300">
        {[...PARTS, ...PARTS].map((p, i) => (
          <span key={i} className="inline-flex items-center gap-2"><span className="size-[5px] rounded-[1px] bg-white/25" />{p}</span>
        ))}
      </div>
    </div>
  )
}

function cliLine(p: Provider): { text: string; tone: BadgeTone } {
  switch (p.cli.status) {
    case "DETECTED": return { text: `CLI detectada ${p.cli.version}`, tone: "ok" }
    case "NOT_FOUND": return { text: "CLI no encontrada", tone: "alert" }
    case "DISCOVERY_FAILED": return { text: "detección fallida", tone: "alert" }
    default: return { text: "sin comprobar", tone: "idle" }
  }
}

/** Real engine state read from the local API; nothing here is filler. */
export function EngineStatus({ overview, onRetry }: { overview: Loadable<Overview>; onRetry: () => void }) {
  const [readiness, setReadiness] = useState<MissionReadiness | null | "error">(null)
  useEffect(() => {
    let alive = true
    api.missionReadiness().then((r) => alive && setReadiness(r), () => alive && setReadiness("error"))
    return () => { alive = false }
  }, [])
  const Row = ({ icon, title, sub, badge }: { icon: ReactNode; title: string; sub: string; badge: ReactNode }) => (
    <div className="flex items-center gap-3 border-b border-white/[.05] px-4 py-3 transition-colors last:border-0 hover:bg-white/[.02]">
      <span className="grid size-8 shrink-0 place-items-center rounded-[9px] bg-white/[.06] text-ink">{icon}</span>
      <span className="mr-auto min-w-0"><b className="block text-[0.86rem] font-medium text-ink">{title}</b><span className="block text-xs text-ink-soft">{sub}</span></span>
      {badge}
    </div>
  )
  const ready = overview.status === "ready" ? overview.data : null
  const isolationBlocked = ready?.isolation.status !== "VERIFIED"
  return (
    <section id="estado" aria-labelledby="estado-title" className="relative mx-auto grid max-w-[66rem] items-center gap-12 px-4 pb-24 sm:px-8 lg:grid-cols-[1fr_1.1fr]">
      <div>
        <Eyebrow>Estado real del motor</Eyebrow>
        <SplitHeading id="estado-title" text="Lo que puede hacer hoy, y lo que no." className="m-0 max-w-[17ch] text-[clamp(2rem,4vw,2.75rem)] leading-[1.05] font-semibold tracking-[-0.03em] text-ink" />
        <p data-reveal style={{ ["--d" as string]: 2 }} className="m-0 mt-4 max-w-[50ch] leading-relaxed text-ink-soft">
          Se lee del servidor local al cargar. Si no responde, lo dice y ofrece reintentar; nunca muestra datos de relleno.
        </p>
        <div data-reveal style={{ ["--d" as string]: 3 }} className="mt-6">
          <Button variant="outline" size="sm" className="cs-beam" onClick={onRetry}><RotateCw aria-hidden="true" />Volver a leer</Button>
        </div>
      </div>
      <div data-reveal style={{ ["--d" as string]: 1 }} className="overflow-hidden rounded-2xl border border-white/[.07] bg-sheet" aria-live="polite">
        <div className="flex items-center justify-between border-b border-white/[.07] px-4 py-3 text-xs text-ink-soft">
          <span className="inline-flex items-center gap-2">
            <span aria-hidden="true" className={cn("size-[7px] rounded-full", overview.status === "ready" ? "cs-live bg-ok" : overview.status === "error" ? "bg-alert" : "bg-white/30")} />
            Servidor local · 127.0.0.1
          </span>
          {overview.status === "ready" ? <StatusBadge tone="ok">conectado</StatusBadge> : overview.status === "error" ? <StatusBadge tone="alert">sin respuesta</StatusBadge> : <StatusBadge tone="run">consultando</StatusBadge>}
        </div>
        {overview.status === "error" ? (
          <p className="m-0 px-4 py-5 text-sm text-ink-soft">El servidor local no responde. Inícialo con <code className="font-mono text-ink">npm run api</code> y vuelve a leer.</p>
        ) : (
          <>
            <Row icon={<FlowIcon />} title="Misión supervisada" sub="Manifiesto S0 + código de operador"
              badge={readiness === null ? <StatusBadge tone="run">consultando</StatusBadge> : readiness === "error" ? <StatusBadge tone="alert">no disponible</StatusBadge> : readiness.enabled ? <StatusBadge tone="ok">{`preflight ${readiness.preflight}`}</StatusBadge> : <StatusBadge>deshabilitada</StatusBadge>} />
            <Row icon={<ShieldCheckIcon />} title="Lanzador genérico B2" sub={isolationBlocked ? "No disponible · estado separado de LiveRunner" : "Verificado · estado separado de LiveRunner"}
              badge={ready ? <StatusBadge tone={isolationBlocked ? "gate" : "ok"}>{isolationBlocked ? ready.isolation.code : "verificado"}</StatusBadge> : <StatusBadge tone="run">consultando</StatusBadge>} />
            {(ready?.providers ?? []).map((p) => {
              const cli = cliLine(p)
              return <Row key={p.name} icon={p.name === "claude" ? <ClaudeCodeMark /> : <CodexMark />} title={p.label} sub={p.inference.status === "BLOCKED" ? `Lanzador genérico B2: ${p.inference.code}` : "CLI observada · los modos LiveRunner usan su propia contención"} badge={<StatusBadge tone={cli.tone}>{cli.text}</StatusBadge>} />
            })}
          </>
        )}
      </div>
    </section>
  )
}

export function FinalCta({ openState, onOpen }: { openState: OpenState; onOpen: () => void }) {
  const mark = useRef<HTMLDivElement>(null)
  useScrollProgress(() => [{ el: mark.current, apply: (p) => mark.current?.style.setProperty("--fs", (0.82 + 0.28 * Math.min(1, Math.max(0, (p - 0.1) / 0.5))).toFixed(4)) }])
  return (
    <section aria-labelledby="final-title" className="relative mx-4 mb-10 overflow-hidden rounded-[22px] border border-white/[.07] bg-sheet [background-image:radial-gradient(80%_120%_at_50%_120%,rgba(139,143,240,.18),transparent_60%)] px-6 py-20 text-center sm:mx-8">
      <div ref={mark} aria-hidden="true" className="relative mx-auto mb-6 grid size-[84px] place-items-center [transform:scale(var(--fs,1))] transition-transform duration-200">
        <span className="cs-ring absolute inset-0 rounded-full border border-white/25" />
        <span className="cs-ring absolute inset-0 rounded-full border border-white/25 [animation-delay:1.6s]" />
        <span className="cs-float relative grid size-16 place-items-center rounded-[18px] border border-white/15 bg-paper text-ink shadow-[0_12px_30px_rgba(139,143,240,.35)]"><CastorGlyph className="size-9" /></span>
      </div>
      <SplitHeading id="final-title" text="Abre una sesión y da la primera orden." className="mx-auto m-0 max-w-[18ch] text-[clamp(1.9rem,3.6vw,2.6rem)] leading-[1.08] font-semibold tracking-[-0.03em] text-ink" />
      <p className="mx-auto mt-3.5 mb-7 max-w-[46ch] text-ink-soft">Abrir la sesión no ejecuta ningún agente ni concede permisos.</p>
      <div className="flex flex-wrap justify-center gap-2.5">
        <Button size="lg" className="cs-primary rounded-[10px]" onClick={onOpen} disabled={openState.status === "opening"}>
          {openState.status === "opening" ? "Abriendo sesión…" : "Abrir sesión"}<ArrowRight aria-hidden="true" />
        </Button>
        <a href="#como-funciona" className={cn(buttonVariants({ size: "lg" }), "cs-beam rounded-[10px]")}>Ver cómo funciona</a>
      </div>
    </section>
  )
}
