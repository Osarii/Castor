// AgentTrace — an agent run on a time axis that you can scrub. Integrated from the component the
// user supplied (21st.dev "agent-trace"); copy translated to Spanish, otherwise unchanged in spirit:
// one playhead time drives every visual, one CSS variable per row per frame, no chart library.
import * as React from "react"
import { Bot, CircleAlert, Cpu, FileText, Pause, Play, Wrench, Zap } from "lucide-react"
import { cn } from "@/lib/utils"

/** What produced the span. Drives the icon and whether the bar uses the accent color. */
export type SpanKind = "agent" | "model" | "tool" | "io"
/** How the span finished. `cached` means it returned without doing the work. */
export type SpanStatus = "ok" | "error" | "cached"

export interface TraceSpan {
  id: string
  label: string
  start: number
  end: number
  kind?: SpanKind
  status?: SpanStatus
  parentId?: string
  detail?: string
  tokens?: number
  attempt?: number
  /** Custom lane mark (e.g. the agent's brand mark); falls back to the kind icon. */
  icon?: React.ReactNode
  /** Still in flight at the end of the axis: drawn as an animated, open-ended bar. */
  active?: boolean
}

export interface AgentTraceProps extends React.ComponentProps<"div"> {
  spans: TraceSpan[]
  duration?: number
  runId?: string
  model?: string
  defaultTime?: number
  autoPlay?: boolean
  loop?: boolean
  speed?: number
  holdMs?: number
  showRuler?: boolean
  showTransport?: boolean
  showTokens?: boolean
  labelWidth?: number
  rowHeight?: number
  /** Whether the run is still in flight; the header chip says so. */
  live?: boolean
  /** Hide the built-in header when the host already shows the run's title and state. */
  showHeader?: boolean
  onSpanSelect?: (span: TraceSpan) => void
}

interface LaidSpan extends TraceSpan { depth: number; dur: number }

interface RowHandle {
  el: HTMLElement
  meta: HTMLElement | null
  dur: HTMLElement | null
  status: HTMLElement | null
  span: LaidSpan
  lastP: number
  lastState: string
  lastMeta: string
  lastDur: string
}

const KIND_ICON = { agent: Bot, model: Cpu, tool: Wrench, io: FileText } as const
const NICE_TICKS = [50, 100, 250, 500, 1000, 2000, 2500, 5000, 10_000, 30_000, 60_000, 120_000, 300_000, 600_000]

const clamp = (v: number, lo: number, hi: number) => (v < lo ? lo : v > hi ? hi : v)
const groupDigits = (n: number) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ".")
const formatMs = (ms: number) => {
  if (ms < 1000) return `${Math.round(ms)}ms`
  if (ms < 60_000) return `${(ms / 1000).toFixed(ms < 10_000 ? 2 : 1)}s`
  const s = Math.round(ms / 1000)
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`
}
const metaText = (span: LaidSpan, progress: number, showTokens: boolean) =>
  span.tokens != null && showTokens ? `${groupDigits(Math.round(span.tokens * progress))} tk` : progress >= 1 ? (span.detail ?? "") : ""

const STATUS_WORD = { queued: "en cola", running: "en curso", done: "completado", error: "fallido" } as const
const statusWord = (span: LaidSpan, state: keyof typeof STATUS_WORD) => (state === "done" && span.status === "cached" ? "servido de caché" : STATUS_WORD[state])

const useIsomorphicLayoutEffect = typeof window === "undefined" ? React.useEffect : React.useLayoutEffect

function layout(spans: TraceSpan[]): LaidSpan[] {
  const children = new Map<string, TraceSpan[]>()
  const ids = new Set(spans.map((s) => s.id))
  for (const s of spans) {
    const key = s.parentId && s.parentId !== s.id && ids.has(s.parentId) ? s.parentId : ""
    const list = children.get(key)
    if (list) list.push(s)
    else children.set(key, [s])
  }
  const out: LaidSpan[] = []
  const seen = new Set<string>()
  const walk = (parent: string, depth: number) => {
    for (const kid of (children.get(parent) ?? []).slice().sort((a, b) => a.start - b.start)) {
      if (seen.has(kid.id)) continue
      seen.add(kid.id)
      out.push({ ...kid, depth, dur: Math.max(0, kid.end - kid.start) })
      walk(kid.id, depth + 1)
    }
  }
  walk("", 0)
  for (const s of spans) if (!seen.has(s.id)) out.push({ ...s, depth: 0, dur: Math.max(0, s.end - s.start) })
  return out
}

interface TraceSpanRowProps {
  span: LaidSpan
  index: number
  total: number
  showTokens: boolean
  selected: boolean
  onSelect: (span: LaidSpan) => void
  register: (index: number, handle: RowHandle | null) => void
}

export const TraceSpanRow = React.memo(function TraceSpanRow({ span, index, total, showTokens, selected, onSelect, register }: TraceSpanRowProps) {
  const Icon = KIND_ICON[span.kind ?? "tool"]
  const accent = span.kind === "agent" || span.kind === "model"
  const settled = span.active ? "running" : span.status === "error" ? "error" : "done"
  const left = `${(span.start / total) * 100}%`
  const width = `${(span.dur / total) * 100}%`
  return (
    <div
      ref={(node) => {
        register(index, node ? { el: node, meta: node.querySelector<HTMLElement>("[data-part='meta']"), dur: node.querySelector<HTMLElement>("[data-part='dur']"), status: node.querySelector<HTMLElement>("[data-part='status']"), span, lastP: 1, lastState: settled, lastMeta: metaText(span, 1, showTokens), lastDur: formatMs(span.dur) } : null)
      }}
      data-slot="trace-span"
      data-state={settled}
      data-selected={selected ? "true" : undefined}
      style={{ "--p": 1 } as React.CSSProperties}
      className={cn("group/row relative flex h-[var(--row)] items-center px-[var(--pad)] transition-colors duration-150", "data-[selected=true]:bg-muted/40 data-[state=running]:bg-muted/60")}
    >
      {span.depth > 0 && (
        <div aria-hidden="true" className="pointer-events-none absolute inset-y-0 left-[var(--pad)]">
          {Array.from({ length: span.depth }, (_, d) => <span key={d} className="absolute inset-y-0 w-px bg-border" style={{ left: `${d * 12 + 11}px` }} />)}
        </div>
      )}
      <span data-part="status" className="sr-only">{statusWord(span, settled)}</span>
      <button
        type="button"
        data-slot="trace-span-label"
        onClick={() => onSelect(span)}
        aria-label={`${span.label}, ${span.kind ?? "tool"}, ${formatMs(span.dur)}${span.attempt != null && span.attempt > 1 ? `, intento ${span.attempt}` : ""}`}
        className="flex w-[var(--gutter)] shrink-0 cursor-pointer items-center gap-1.5 rounded-md py-1 pr-2 text-left outline-none hover:bg-muted focus-visible:ring-[3px] focus-visible:ring-ring/50"
        style={{ paddingLeft: `${span.depth * 12 + 4}px` }}
      >
        <span aria-hidden="true" className="relative grid size-6 shrink-0 place-items-center rounded-md border border-border bg-background text-muted-foreground transition-colors duration-200 group-data-[state=queued]/row:opacity-50 group-data-[state=running]/row:border-[color:var(--castor-violet,var(--color-primary))]/50 group-data-[state=running]/row:text-foreground group-data-[state=done]/row:text-foreground">
          {span.icon ?? <Icon className="size-3.5" />}
          {span.active ? <span className="cs-trace-dot absolute -top-0.5 -right-0.5 size-1.5 rounded-full bg-[var(--castor-violet,var(--color-primary))]" /> : null}
        </span>
        <span className="ml-1 truncate text-[13px] text-foreground transition-colors duration-200 group-data-[state=queued]/row:text-muted-foreground">{span.label}</span>
        {span.attempt != null && span.attempt > 1 && <span className="shrink-0 rounded-md border border-border px-1 font-mono text-[10px] leading-4 text-muted-foreground tabular-nums">×{span.attempt}</span>}
      </button>
      <div className="relative h-full flex-1">
        <div className={cn("absolute top-1/2 h-2.5 min-w-[4px] -translate-y-1/2 overflow-hidden rounded-full", span.active && "rounded-r-none shadow-[0_0_14px_-2px_var(--castor-violet,transparent)]")} style={{ left, width }}>
          <span aria-hidden="true" className="absolute inset-0 bg-foreground/10" />
          <span aria-hidden="true" className={cn("absolute inset-0 origin-left", span.active ? "cs-trace-active" : span.status === "error" ? "bg-destructive" : accent ? "bg-[linear-gradient(90deg,var(--color-primary),var(--castor-violet,var(--color-primary)))]" : span.status === "cached" ? "bg-foreground/25" : "bg-foreground/50")} style={{ transform: "scaleX(var(--p,1))" }} />
        </div>
      </div>
      <div className="flex w-[var(--meta)] shrink-0 items-center justify-end gap-1.5 pl-2 transition-opacity duration-200 group-data-[state=queued]/row:opacity-0">
        {span.status === "error" && <CircleAlert aria-hidden="true" className="size-3.5 shrink-0 text-destructive" />}
        {span.status === "cached" && <Zap aria-hidden="true" className="size-3 shrink-0 text-muted-foreground" />}
        <span data-part="meta" className="hidden truncate rounded-full bg-foreground/[.06] px-1.5 py-px font-mono text-[10.5px] text-muted-foreground tabular-nums empty:!hidden @md/trace:inline">{metaText(span, 1, showTokens)}</span>
        <span data-part="dur" className={cn("shrink-0 font-mono text-[11px] tabular-nums", span.status === "error" ? "text-destructive" : "text-foreground/70")}>{formatMs(span.dur)}</span>
      </div>
    </div>
  )
})

export function AgentTrace({ spans, duration, runId = "run", model, defaultTime = 0, autoPlay = true, loop = false, speed = 1, holdMs = 900, showRuler = true, showTransport = true, showTokens = true, showHeader = true, labelWidth = 200, rowHeight = 34, live = false, onSpanSelect, className, style, ref, ...rest }: AgentTraceProps) {
  const rootRef = React.useRef<HTMLDivElement>(null)
  const railRef = React.useRef<HTMLDivElement>(null)
  const clockRef = React.useRef<HTMLSpanElement>(null)
  const statusRef = React.useRef<HTMLSpanElement>(null)
  const rowsRef = React.useRef<(RowHandle | null)[]>([])
  const timeRef = React.useRef(defaultTime)
  const playingRef = React.useRef(false)
  const seekRef = React.useRef<(ms: number) => void>(() => {})
  const runRef = React.useRef<() => void>(() => {})
  const haltRef = React.useRef<() => void>(() => {})
  const [playing, setPlaying] = React.useState(false)
  const [selected, setSelected] = React.useState<string | null>(null)

  const rows = React.useMemo(() => layout(spans), [spans])
  const total = React.useMemo(() => Math.max(1, duration ?? rows.reduce((max, s) => Math.max(max, s.end), 0)), [rows, duration])
  const ticks = React.useMemo(() => {
    const step = NICE_TICKS.find((t) => total / t <= 6) ?? total / 4
    const out: number[] = []
    for (let t = step; t < total; t += step) out.push(t)
    return out
  }, [total])

  const opts = React.useRef({ loop, speed, holdMs, showTokens, total, live })
  useIsomorphicLayoutEffect(() => { opts.current = { loop, speed, holdMs, showTokens, total, live } })

  const registerRow = React.useCallback((index: number, handle: RowHandle | null) => { rowsRef.current[index] = handle }, [])

  useIsomorphicLayoutEffect(() => {
    const root = rootRef.current
    if (!root) return
    const media = window.matchMedia("(prefers-reduced-motion: reduce)")
    let raf = 0, last = 0, holdUntil = 0, onScreen = true, ariaAt = -1, lastT = "", lastRun = ""
    const paint = () => {
      const t = timeRef.current
      const o = opts.current
      const ratio = (t / o.total).toFixed(5)
      if (ratio !== lastT) { root.style.setProperty("--t", ratio); lastT = ratio }
      for (const row of rowsRef.current) {
        if (!row) continue
        const { span } = row
        const p = span.dur > 0 ? clamp((t - span.start) / span.dur, 0, 1) : t >= span.start ? 1 : 0
        if (p !== row.lastP) { row.el.style.setProperty("--p", p.toFixed(4)); row.lastP = p }
        const state = t < span.start ? "queued" : p < 1 || span.active ? "running" : span.status === "error" ? "error" : "done"
        if (state !== row.lastState) { row.el.dataset.state = state; if (row.status) row.status.textContent = statusWord(span, state); row.lastState = state }
        const dur = state === "queued" ? "" : formatMs(span.dur * p)
        if (row.dur && dur !== row.lastDur) { row.dur.textContent = dur; row.lastDur = dur }
        const meta = state === "queued" ? "" : metaText(span, p, o.showTokens)
        if (row.meta && meta !== row.lastMeta) { row.meta.textContent = meta; row.lastMeta = meta }
      }
      if (clockRef.current) clockRef.current.textContent = `${formatMs(t)} / ${formatMs(o.total)}`
      const runState = o.live && t >= o.total ? "live" : t >= o.total ? "complete" : "running"
      if (runState !== lastRun) {
        root.dataset.run = runState === "complete" ? "complete" : "running"
        if (statusRef.current) statusRef.current.textContent = runState === "live" ? "En vivo" : runState === "complete" ? "Completada" : "Repetición"
        lastRun = runState
      }
      const rail = playingRef.current ? null : railRef.current
      const decis = Math.round(t / 100)
      if (rail && decis !== ariaAt) { ariaAt = decis; rail.setAttribute("aria-valuenow", String(Math.round(t))); rail.setAttribute("aria-valuetext", `${formatMs(t)} de ${formatMs(o.total)}`) }
    }
    const frame = (now: number) => {
      raf = 0
      const o = opts.current
      const dt = Math.min(now - (last || now), 100)
      last = now
      if (holdUntil > 0) {
        if (now >= holdUntil) { holdUntil = 0; timeRef.current = 0 }
      } else {
        // Replays a long mission in a few seconds: minutes become a short sweep.
        timeRef.current += dt * o.speed * Math.max(1, o.total / 8000)
        if (timeRef.current >= o.total) {
          timeRef.current = o.total
          if (o.loop) holdUntil = now + o.holdMs
          else { playingRef.current = false; setPlaying(false) }
        }
      }
      paint()
      if (playingRef.current) raf = requestAnimationFrame(frame)
    }
    const start = () => { if (raf || !playingRef.current || !onScreen || document.hidden) return; last = 0; raf = requestAnimationFrame(frame) }
    const halt = () => { cancelAnimationFrame(raf); raf = 0 }
    runRef.current = start
    haltRef.current = halt
    seekRef.current = (ms: number) => { timeRef.current = clamp(ms, 0, opts.current.total); holdUntil = 0; last = 0; paint() }
    if (media.matches) timeRef.current = opts.current.total
    else if (autoPlay) { playingRef.current = true; setPlaying(true) }
    paint()
    const onVisibility = () => (document.hidden ? halt() : start())
    const onMedia = () => { if (!media.matches) return; playingRef.current = false; setPlaying(false); halt(); seekRef.current(opts.current.total) }
    const io = new IntersectionObserver(([entry]) => { onScreen = entry?.isIntersecting ?? true; if (onScreen) start(); else halt() }, { threshold: 0 })
    io.observe(root)
    document.addEventListener("visibilitychange", onVisibility)
    media.addEventListener("change", onMedia)
    start()
    return () => {
      halt()
      io.disconnect()
      document.removeEventListener("visibilitychange", onVisibility)
      media.removeEventListener("change", onMedia)
      runRef.current = () => {}
      haltRef.current = () => {}
      seekRef.current = () => {}
    }
  }, [autoPlay])

  useIsomorphicLayoutEffect(() => { rowsRef.current.length = rows.length; seekRef.current(timeRef.current) }, [rows, total, showTokens, rowHeight, labelWidth])

  const appliedDefault = React.useRef(defaultTime)
  useIsomorphicLayoutEffect(() => {
    if (appliedDefault.current === defaultTime) return
    appliedDefault.current = defaultTime
    if (!playingRef.current) seekRef.current(defaultTime)
  }, [defaultTime])

  const togglePlay = () => {
    const next = !playingRef.current
    if (next && timeRef.current >= total) timeRef.current = 0
    playingRef.current = next
    setPlaying(next)
    seekRef.current(timeRef.current)
    if (next) runRef.current()
    else haltRef.current()
  }
  const scrubFrom = (clientX: number, el: HTMLElement) => {
    const inset = Number(el.dataset.inset ?? 0)
    const rect = el.getBoundingClientRect()
    const width = rect.width - inset * 2
    if (width > 0) seekRef.current(((clientX - rect.left - inset) / width) * total)
  }
  const onScrubDown = (e: React.PointerEvent<HTMLElement>) => { e.currentTarget.setPointerCapture(e.pointerId); scrubFrom(e.clientX, e.currentTarget) }
  const onScrubMove = (e: React.PointerEvent<HTMLElement>) => { if (e.currentTarget.hasPointerCapture(e.pointerId)) scrubFrom(e.clientX, e.currentTarget) }
  const onScrubUp = (e: React.PointerEvent<HTMLElement>) => { if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId) }
  const onRailKeyDown = (e: React.KeyboardEvent) => {
    const step = total / 50
    const delta: Record<string, number> = { ArrowRight: step, ArrowUp: step, ArrowLeft: -step, ArrowDown: -step, PageUp: step * 10, PageDown: step * -10 }
    if (e.key === "Home") seekRef.current(0)
    else if (e.key === "End") seekRef.current(total)
    else if (e.key in delta) seekRef.current(timeRef.current + (delta[e.key] ?? 0))
    else return
    e.preventDefault()
  }
  const onSpanSelectRef = React.useRef(onSpanSelect)
  onSpanSelectRef.current = onSpanSelect
  const selectSpan = React.useCallback((span: LaidSpan) => { setSelected(span.id); seekRef.current(span.start); onSpanSelectRef.current?.(span) }, [])
  const trackBox = "absolute left-[calc(var(--gutter)+var(--pad))] right-[calc(var(--meta)+var(--pad))]"

  return (
    <div
      ref={(node) => { rootRef.current = node; if (typeof ref === "function") ref(node); else if (ref) ref.current = node }}
      data-slot="agent-trace"
      style={{ "--label-w": `${labelWidth}px`, "--row": `${rowHeight}px`, "--pad": "0.75rem", ...style } as React.CSSProperties}
      className={cn("group/trace @container/trace w-full overflow-hidden rounded-xl border border-border bg-card text-card-foreground shadow-sm", className)}
      {...rest}
    >
      {showHeader ? <div data-slot="trace-header" className="flex items-center gap-2.5 border-b border-border px-3 py-2.5">
        <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-muted-foreground/40 transition-colors duration-300 group-data-[run=running]/trace:bg-primary" />
        <span className="font-mono text-[13px] leading-none font-medium text-foreground">{runId}</span>
        <span className="hidden truncate text-xs leading-none text-muted-foreground @sm/trace:inline">{model ? `${model} · ` : ""}{rows.length} pasos</span>
        <span ref={statusRef} className="ml-auto shrink-0 rounded-full border border-border px-2 py-0.5 font-mono text-[11px] leading-4 text-muted-foreground">Completada</span>
      </div> : null}
      <div className={cn("relative", "[--gutter:96px] [--meta:3.75rem]", "@xs/trace:[--gutter:132px] @xs/trace:[--meta:5rem]", "@md/trace:[--gutter:var(--label-w)] @md/trace:[--meta:9rem]")}>
        {showRuler && (
          <div data-slot="trace-ruler" onPointerDown={onScrubDown} onPointerMove={onScrubMove} onPointerUp={onScrubUp} className="relative h-7 cursor-ew-resize touch-none border-b border-border select-none @max-sm/trace:hidden">
            <div className={cn(trackBox, "inset-y-0")}>
              {ticks.map((t) => <span key={t} className="absolute top-2 -translate-x-1/2 font-mono text-[10px] leading-none text-muted-foreground tabular-nums" style={{ left: `${(t / total) * 100}%` }}>{formatMs(t)}</span>)}
            </div>
          </div>
        )}
        <div className="relative py-1">
          {showRuler && (
            <div aria-hidden="true" className={cn(trackBox, "inset-y-0 @max-sm/trace:hidden")}>
              {ticks.map((t) => <span key={t} className="absolute inset-y-0 w-px bg-border/60" style={{ left: `${(t / total) * 100}%` }} />)}
            </div>
          )}
          <ol aria-label={`Pasos de ${runId}`} className="relative m-0 list-none p-0">
            {rows.map((span, i) => (
              <li key={span.id}>
                <TraceSpanRow span={span} index={i} total={total} showTokens={showTokens} selected={selected === span.id} onSelect={selectSpan} register={registerRow} />
              </li>
            ))}
          </ol>
          <div aria-hidden="true" className={cn(trackBox, "pointer-events-none inset-y-0")}>
            <div className="relative h-full w-full" style={{ transform: "translateX(calc(var(--t,0) * 100%))" }}>
              <span className="absolute inset-y-0 w-px bg-primary/70" />
              <span className="absolute top-0 size-1.5 -translate-x-[2.5px] rotate-45 bg-primary" />
            </div>
          </div>
          <div data-slot="trace-scrub" onPointerDown={onScrubDown} onPointerMove={onScrubMove} onPointerUp={onScrubUp} className={cn(trackBox, "inset-y-0 cursor-ew-resize touch-none select-none")} />
        </div>
      </div>
      {showTransport && (
        <div className="flex items-center gap-3 border-t border-border px-3 py-2">
          <button type="button" data-slot="cta-primary" onClick={togglePlay} aria-label={playing ? "Pausar repetición" : "Reproducir repetición"} className={cn("relative flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50", "shadow-sm transition-[transform,box-shadow] duration-150 hover:shadow-md active:scale-[0.98]", "before:absolute before:-inset-1 before:content-['']")}>
            {playing ? <Pause aria-hidden="true" className="size-3.5 fill-current" /> : <Play aria-hidden="true" className="size-3.5 translate-x-px fill-current" />}
          </button>
          <div ref={railRef} role="slider" tabIndex={0} aria-label="Momento de la ejecución" aria-valuemin={0} aria-valuemax={Math.round(total)} aria-valuenow={Math.round(clamp(defaultTime, 0, total))} data-inset="6" onPointerDown={onScrubDown} onPointerMove={onScrubMove} onPointerUp={onScrubUp} onKeyDown={onRailKeyDown} className="relative h-9 flex-1 cursor-ew-resize touch-none rounded-md outline-none select-none focus-visible:ring-[3px] focus-visible:ring-ring/50">
            <div className="absolute inset-x-1.5 top-1/2 h-1 -translate-y-1/2 overflow-hidden rounded-full bg-foreground/10">
              <div aria-hidden="true" className="h-full w-full origin-left bg-primary" style={{ transform: "scaleX(var(--t,0))" }} />
            </div>
            <div aria-hidden="true" className="pointer-events-none absolute inset-y-0 right-1.5 left-1.5">
              <div className="relative h-full w-full" style={{ transform: "translateX(calc(var(--t,0) * 100%))" }}>
                <span className="absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-card bg-primary shadow-sm" />
              </div>
            </div>
          </div>
          <span ref={clockRef} className="w-[7rem] shrink-0 text-right font-mono text-[11px] text-muted-foreground tabular-nums" />
        </div>
      )}
    </div>
  )
}

export default AgentTrace
