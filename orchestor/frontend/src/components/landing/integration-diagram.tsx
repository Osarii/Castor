// Conceptual coordination diagram (adapted from the Integration Card reference): Castor at the
// centre, the agents and the engine's checks around it. It is not a live DAG and shows no activity;
// the travelling beam is decorative and stops under reduced motion.
import type { ReactNode } from "react"
import { AntigravityMark, ClaudeCodeMark, CodexMark } from "@/components/brand/agent-icons"
import { CastorGlyph } from "@/components/brand/castor-emblem"
import { FingerPrintIcon, GitForkIcon, TestTubeIcon } from "@/components/icons/huge"
import { cn } from "@/lib/utils"

type Node = { key: string; label: string; x: number; y: number; icon: ReactNode }
type Layout = { w: number; h: number; center: { x: number; y: number; label: string }; nodes: Node[]; paths: string[]; small?: boolean }

const HERO: Layout = {
  w: 564,
  h: 410,
  center: { x: 282, y: 205, label: "Castor" },
  nodes: [
    { key: "sup", label: "Supervisor", x: 110, y: 90, icon: <ClaudeCodeMark className="size-5" /> },
    { key: "cx", label: "Codex", x: 360, y: 70, icon: <CodexMark className="size-5" /> },
    { key: "ag", label: "Antigravity", x: 160, y: 205, icon: <AntigravityMark className="size-5" /> },
    { key: "au", label: "Auditor", x: 480, y: 205, icon: <ClaudeCodeMark className="size-5" /> },
    { key: "ts", label: "node --test", x: 282, y: 360, icon: <TestTubeIcon size={20} /> },
    { key: "wt", label: "git worktree", x: 460, y: 340, icon: <GitForkIcon size={20} /> },
  ],
  paths: [
    "M 270 205 V 105 Q 270 90 255 90 H 110",
    "M 294 205 V 85 Q 294 70 309 70 H 360",
    "M 250 205 H 160",
    "M 314 205 H 480",
    "M 282 205 V 360",
    "M 314 215 V 325 Q 314 340 329 340 H 460",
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
    "M 86 110 H 190",
    "M 250 104 H 300 Q 315 104 315 89 V 67 Q 315 52 330 52 H 374",
    "M 250 116 H 300 Q 315 116 315 131 V 153 Q 315 168 330 168 H 374",
    "M 426 52 H 470 Q 485 52 485 67 V 95 Q 485 110 500 110 H 546",
    "M 426 168 H 470 Q 485 168 485 153 V 125 Q 485 110 500 110 H 546",
  ],
}

export function IntegrationDiagram({ variant = "hero", className, id }: { variant?: "hero" | "flow"; className?: string; id?: string }) {
  const L = variant === "hero" ? HERO : FLOW
  const pct = (v: number, of: number) => `${(v / of) * 100}%`
  return (
    <div
      id={id}
      role="img"
      aria-label={variant === "hero" ? "Diagrama conceptual: Castor coordina a Claude (supervisor y auditor), Codex, Antigravity, las pruebas y el worktree." : "Recorrido de una orden: Castor fija el S0, ejecuta a Codex y Antigravity uno detrás del otro y luego corre las pruebas."}
      className={cn("relative w-full", className)}
      style={{ aspectRatio: `${L.w} / ${L.h}` }}
    >
      <div aria-hidden="true" className="absolute -inset-[6%] [background-image:radial-gradient(circle,rgba(255,255,255,.14)_1px,transparent_1px)] [background-size:28px_28px] [mask-image:radial-gradient(ellipse_at_center,#000_30%,transparent_72%)]" />
      <div aria-hidden="true" className="absolute inset-[10%_15%] rounded-full bg-[radial-gradient(closest-side,rgba(139,143,240,.16),transparent)] blur-2xl" />
      <svg aria-hidden="true" viewBox={`0 0 ${L.w} ${L.h}`} className="absolute inset-0 size-full overflow-visible" data-diagram-lines>
        {L.paths.map((d, i) => (
          <g key={d}>
            <path d={d} className="cs-integ-line" pathLength={1} />
            <path d={d} className="cs-integ-dash" style={{ animationDelay: `-${i * 0.6}s` }} />
          </g>
        ))}
      </svg>
      {L.nodes.map((n) => (
        <figure key={n.key} aria-hidden="true" className="absolute z-[2] m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-1.5" style={{ left: pct(n.x, L.w), top: pct(n.y, L.h) }}>
          <span className={cn("cs-node grid place-items-center rounded-xl border border-white/12 bg-sheet text-ink shadow-[0_10px_30px_-12px_rgba(0,0,0,.9)]", L.small ? "size-10" : "size-12 sm:size-[52px]")}>{n.icon}</span>
          <figcaption className="rounded bg-paper/70 px-1.5 font-mono text-[11px] whitespace-nowrap text-ink-soft">{n.label}</figcaption>
        </figure>
      ))}
      <figure aria-hidden="true" className="absolute z-[3] m-0 flex -translate-x-1/2 -translate-y-1/2 flex-col items-center gap-2" style={{ left: pct(L.center.x, L.w), top: pct(L.center.y, L.h) }}>
        <span className="rounded-[18px] border border-white/12 bg-sheet p-1.5 shadow-[0_0_0_6px_rgba(139,143,240,.05),0_24px_60px_-20px_rgba(139,143,240,.55)]">
          <span className={cn("grid place-items-center rounded-[13px] bg-[linear-gradient(145deg,#1d1e22,#0f1011)] text-ink", L.small ? "size-11" : "size-14 sm:size-16")}>
            <CastorGlyph className={L.small ? "size-6" : "size-8"} />
          </span>
        </span>
        <figcaption className="text-[13px] font-medium whitespace-nowrap text-ink">{L.center.label}</figcaption>
      </figure>
    </div>
  )
}
