// Conceptual coordination diagram (adapted from the Integration Card reference): Castor at the
// centre, the agents and the engine's checks around it. It is not a live DAG and shows no activity;
// the travelling beams (adapted from Magic UI's Animated Beam, MIT) are decorative and stop under
// reduced motion.
import { useEffect, useRef, type ReactNode, type RefObject } from "react"
import { AntigravityMark, ClaudeCodeMark, CodexMark } from "@/components/brand/agent-icons"
import { CastorGlyph } from "@/components/brand/castor-emblem"
import { FingerPrintIcon, TestTubeIcon } from "@/components/icons/huge"
import { cn } from "@/lib/utils"

// Same drawing as GitForkIcon, split so it can be built from the bottom up while the worktree works:
// the base, the trunk, the two branches and the two tips (data-step 1 to 4).
function WorktreeMark() {
  return (
    <svg viewBox="0 0 24 24" width={20} height={20} fill="none" stroke="currentColor" strokeWidth={1.5} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className="cs-worktree">
      <circle data-step="1" cx="12" cy="18" r="2" pathLength={1} transform="rotate(-90 12 18)" />
      <path data-step="2" d="M12 16 V12" pathLength={1} />
      <path data-step="3" d="M12 12 H9.22 C5.78 12.2 6.02 10.41 6.02 8.74" pathLength={1} />
      <path data-step="3" d="M12 12 H15.79 C16.92 11.76 18.13 11.99 17.99 8.58" pathLength={1} />
      <circle data-step="4" cx="6" cy="6" r="2" pathLength={1} transform="rotate(90 6 6)" />
      <circle data-step="4" cx="18" cy="6" r="2" pathLength={1} transform="rotate(90 18 6)" />
    </svg>
  )
}

type Node = { key: string; label: string; x: number; y: number; icon: ReactNode }
// Each path starts at the sender (Castor, or an agent towards the tests): the beam travels to the
// other end and comes back, as information is sent and received. `work` is how long, in ms, the
// node keeps the message before replying (agents take longer than the checks); `to` is that node.
type Path = { d: string; to: string; work: number }
type Layout = { w: number; h: number; center: { x: number; y: number; label: string }; nodes: Node[]; paths: Path[]; small?: boolean }

const HERO: Layout = {
  w: 564,
  h: 410,
  center: { x: 282, y: 205, label: "Castor" },
  nodes: [
    { key: "sup", label: "Supervisor", x: 84, y: 78, icon: <ClaudeCodeMark className="size-5" /> },
    { key: "cx", label: "Codex", x: 84, y: 205, icon: <CodexMark className="size-5" /> },
    { key: "ag", label: "Antigravity", x: 84, y: 332, icon: <AntigravityMark className="size-5" /> },
    { key: "au", label: "Auditor", x: 480, y: 78, icon: <ClaudeCodeMark className="size-5" /> },
    { key: "ts", label: "node --test", x: 480, y: 205, icon: <TestTubeIcon size={20} /> },
    { key: "wt", label: "git worktree", x: 480, y: 332, icon: <WorktreeMark /> },
  ],
  paths: [
    { d: "M 282 205 C 190 205 190 78 84 78", to: "sup", work: 2200 },
    { d: "M 282 205 L 84 205", to: "cx", work: 2800 },
    { d: "M 282 205 C 190 205 190 332 84 332", to: "ag", work: 2800 },
    { d: "M 282 205 C 374 205 374 78 480 78", to: "au", work: 2200 },
    { d: "M 282 205 L 480 205", to: "ts", work: 1300 },
    { d: "M 282 205 C 374 205 374 332 480 332", to: "wt", work: 2600 },
  ],
}

const FLOW: Layout = {
  w: 640,
  h: 220,
  center: { x: 220, y: 110, label: "Castor · S0" },
  small: true,
  nodes: [
    { key: "you", label: "Orden", x: 60, y: 110, icon: <FingerPrintIcon size={18} /> },
    { key: "cx", label: "Codex", x: 400, y: 52, icon: <CodexMark className="size-[18px]" /> },
    { key: "ag", label: "Antigravity", x: 400, y: 168, icon: <AntigravityMark className="size-[18px]" /> },
    { key: "ts", label: "node --test", x: 572, y: 110, icon: <TestTubeIcon size={18} /> },
  ],
  paths: [
    { d: "M 220 110 L 60 110", to: "you", work: 1300 },
    { d: "M 220 110 C 310 110 310 52 400 52", to: "cx", work: 2800 },
    { d: "M 220 110 C 310 110 310 168 400 168", to: "ag", work: 2800 },
    { d: "M 400 52 C 486 52 486 110 572 110", to: "ts", work: 1300 },
    { d: "M 400 168 C 486 168 486 110 572 110", to: "ts", work: 1300 },
  ],
}

const EASE = "cubic-bezier(.45,.05,.55,.95)"
const TRAVEL = 1400 // ms for one way
const PULSE = 1200 // ms between two dispatches
const ROUND_REST = 2400 // ms of calm after every node got its message
const IN_FLIGHT = 2 // at most this many messages out at once, so the diagram never feels busy
const ORBIT_SPEED = 70 // deg/s of the arc around Castor at rest
const ORBIT_BOOST = 520 // deg/s right after a dispatch; it eases back to ORBIT_SPEED
// Small jitter (±15 %) keeps the motion alive without breaking the rhythm.
const jitter = (ms: number, amount = 0.15) => ms * (1 - amount + Math.random() * 2 * amount)

// Castor conducts: it dispatches one beam at a time, in path order and on an even pulse; each node
// keeps the message for its own `work` time (its tile shows .is-working) and sends it back when done.
// Paths use pathLength 100.
function useTravellingBeams(svg: RefObject<SVGSVGElement | null>) {
  useEffect(() => {
    const root = svg.current?.parentElement
    if (!root || window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return
    const beams = [...root.querySelectorAll<SVGPathElement>(".cs-integ-dash")]
    if (!beams.length || typeof beams[0].animate !== "function") return
    let alive = true
    const timers = new Set<number>()
    const animations = new Set<Animation>()
    const busy = new Set<SVGPathElement>()
    // Two lines can reach the same node (both agents send to the tests): count the messages it holds.
    const holding = new Map<HTMLElement, number>()
    const hold = (tile: HTMLElement | null, delta: number) => {
      if (!tile) return
      const count = (holding.get(tile) ?? 0) + delta
      holding.set(tile, count)
      tile.classList.toggle("is-working", count > 0)
    }
    const wait = (ms: number) => new Promise<void>((done) => { const t = window.setTimeout(() => { timers.delete(t); done() }, ms); timers.add(t) })
    const move = async (beam: SVGPathElement, from: number, to: number, duration: number) => {
      const animation = beam.animate([{ strokeDashoffset: from }, { strokeDashoffset: to }], { duration, easing: EASE })
      animations.add(animation)
      // Hold the end position in the inline style, so finished animations do not pile up.
      beam.style.strokeDashoffset = String(to)
      try { await animation.finished } catch { /* cancelled on unmount */ } finally { animations.delete(animation); animation.cancel() }
    }
    // Castor itself: an arc of light orbits it (--castor-orbit). On every dispatch the emblem taps and
    // the orbit speeds up, then eases back; when a receipt comes back a wave flows in and the arc glows.
    const castor = root.querySelector<HTMLElement>("[data-castor]")
    let orbit = 0, speed = ORBIT_SPEED, frame = 0, last = performance.now()
    const spin = (now: number) => {
      const dt = Math.min(now - last, 64) / 1000
      last = now
      speed = ORBIT_SPEED + (speed - ORBIT_SPEED) * Math.exp(-dt * 2.2)
      orbit = (orbit + speed * dt) % 360
      castor?.style.setProperty("--castor-orbit", `${orbit}deg`)
      frame = requestAnimationFrame(spin)
    }
    frame = requestAnimationFrame(spin)
    const flash = (name: "is-sending" | "is-receiving") => {
      if (!castor) return
      castor.classList.remove(name)
      void castor.offsetWidth // restart the CSS animation
      castor.classList.add(name)
    }
    const trip = async (beam: SVGPathElement) => {
      busy.add(beam)
      const length = 16
      const fromCastor = beam.dataset.from === "castor"
      if (fromCastor) {
        speed = ORBIT_BOOST
        flash("is-sending")
      }
      await move(beam, length, length - 100, jitter(TRAVEL))
      const tile = root.querySelector<HTMLElement>(`[data-node="${beam.dataset.to}"] .cs-node`)
      hold(tile, 1)
      if (alive) await wait(jitter(Number(beam.dataset.work), 0.25))
      hold(tile, -1)
      if (alive) await move(beam, length - 100, length, jitter(TRAVEL))
      if (alive && fromCastor) flash("is-receiving")
      busy.delete(beam)
    }
    const conduct = async () => {
      await wait(600)
      while (alive) {
        for (const beam of beams) {
          if (!alive) return
          while (alive && busy.size >= IN_FLIGHT) await wait(150)
          if (alive && !busy.has(beam)) void trip(beam)
          await wait(jitter(PULSE))
        }
        await wait(jitter(ROUND_REST))
      }
    }
    void conduct()
    return () => {
      alive = false
      timers.forEach((t) => window.clearTimeout(t))
      animations.forEach((a) => a.cancel())
      root.querySelectorAll(".is-working").forEach((tile) => tile.classList.remove("is-working"))
      cancelAnimationFrame(frame)
      castor?.classList.remove("is-sending", "is-receiving")
    }
  }, [svg])
}

export function IntegrationDiagram({ variant = "hero", className, id }: { variant?: "hero" | "flow"; className?: string; id?: string }) {
  const L = variant === "hero" ? HERO : FLOW
  const pct = (v: number, of: number) => `${(v / of) * 100}%`
  const lines = useRef<SVGSVGElement>(null)
  useTravellingBeams(lines)
  return (
    <div
      id={id}
      role="img"
      aria-label={variant === "hero" ? "Diagrama conceptual: Castor coordina a Claude (supervisor y auditor), Codex, Antigravity, las pruebas y el worktree." : "Recorrido de una orden: Castor fija el S0, Codex y Antigravity trabajan en paralelo y se ejecutan las pruebas."}
      className={cn("relative w-full", className)}
      style={{ aspectRatio: `${L.w} / ${L.h}` }}
    >
      {variant === "flow" ? <div aria-hidden="true" className="absolute -inset-[6%] [background-image:radial-gradient(circle,rgba(255,255,255,.14)_1px,transparent_1px)] [background-size:28px_28px] [mask-image:radial-gradient(ellipse_at_center,#000_30%,transparent_72%)]" /> : null}
      <div aria-hidden="true" className="absolute inset-[10%_15%] rounded-full bg-[radial-gradient(closest-side,rgba(139,143,240,.16),transparent)] blur-2xl" />
      <svg ref={lines} aria-hidden="true" viewBox={`0 0 ${L.w} ${L.h}`} className="absolute inset-0 size-full overflow-visible" data-diagram-lines>
        {L.paths.map(({ d, to, work }) => (
          <g key={d}>
            <path d={d} className="cs-integ-line" />
            <path d={d} className="cs-integ-dash" pathLength={100} data-to={to} data-work={work} data-from={d.startsWith(`M ${L.center.x} ${L.center.y} `) ? "castor" : undefined} />
          </g>
        ))}
      </svg>
      {L.nodes.map((n) => (
        <figure key={n.key} data-node={n.key} aria-hidden="true" className="absolute z-[2] m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-1.5" style={{ left: pct(n.x, L.w), top: pct(n.y, L.h) }}>
          <span className={cn("cs-node grid place-items-center rounded-xl border border-white/12 bg-sheet text-ink shadow-[0_10px_30px_-12px_rgba(0,0,0,.9)]", L.small ? "size-10" : "size-12 sm:size-[52px]")}>{n.icon}</span>
          <figcaption className="rounded bg-paper/70 px-1.5 font-mono text-[11px] whitespace-nowrap text-ink-soft">{n.label}</figcaption>
        </figure>
      ))}
      <figure aria-hidden="true" className="absolute z-[3] m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-2" style={{ left: pct(L.center.x, L.w), top: pct(L.center.y, L.h) }}>
        <span data-castor className="cs-castor relative rounded-[18px] border border-white/12 bg-sheet p-1.5 shadow-[0_0_0_6px_rgba(139,143,240,.05),0_24px_60px_-20px_rgba(139,143,240,.55)]">
          <span className={cn("grid place-items-center rounded-[13px] bg-[linear-gradient(145deg,#1d1e22,#0f1011)] text-ink", L.small ? "size-11" : "size-14 sm:size-16")}>
            <CastorGlyph className={L.small ? "size-6" : "size-8"} />
          </span>
        </span>
        <figcaption className="text-[13px] font-medium whitespace-nowrap text-ink">{L.center.label}</figcaption>
      </figure>
    </div>
  )
}
