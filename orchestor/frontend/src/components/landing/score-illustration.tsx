import { m, useReducedMotion } from "motion/react"

// The hero image: ORCHESTOR's model drawn as an engraved score. One staff per
// actor, notes are tasks, amber bar lines are human approval gates, the double
// bar is local integration. A single playhead sweep on load is the page's one
// orchestrated motion; with reduced motion the score is simply drawn.

const LEFT = 150
const RIGHT = 590
const STAVES = [
  { id: "director", label: "Castor", note: "dirige", y: 92, accent: true },
  { id: "claude", label: "Claude Code", note: "propone", y: 210, accent: false },
  { id: "codex", label: "Codex CLI", note: "propone", y: 328, accent: false },
] as const
const GATES = [278, 446]
type Note = { staff: number; x: number; label: string; hollow?: boolean }
const NOTES: Note[] = [
  { staff: 0, x: 186, label: "objetivo" },
  { staff: 0, x: 238, label: "plan v2" },
  { staff: 1, x: 318, label: "contrato" },
  { staff: 2, x: 352, label: "servidor" },
  { staff: 1, x: 404, label: "cliente" },
  { staff: 2, x: 492, label: "pruebas", hollow: true },
  { staff: 1, x: 532, label: "auditoría", hollow: true },
]
const SWEEP_S = 3.4
const at = (x: number) => ((x - LEFT) / (RIGHT - LEFT)) * SWEEP_S

export function ScoreIllustration() {
  const reduce = useReducedMotion()
  const appear = (x: number) =>
    reduce ? {} : { initial: { opacity: 0, y: 4 }, animate: { opacity: 1, y: 0 }, transition: { delay: 0.25 + at(x), duration: 0.45, ease: [0.2, 0.7, 0.1, 1] as const } }

  return (
    <figure className="m-0">
      {/* Below sm the score keeps a legible size and scrolls inside its own region. */}
      <div className="-mx-4 overflow-x-auto px-4 sm:mx-0 sm:overflow-visible sm:px-0" tabIndex={0} role="region" aria-label="Partitura ilustrativa, desplazable en pantallas pequeñas">
      <svg
        viewBox="0 0 620 400"
        role="img"
        aria-labelledby="score-title score-desc"
        className="h-auto w-full min-w-[34rem] overflow-visible sm:min-w-0"
      >
        <title id="score-title">El modelo de Castor (ORCHESTOR) dibujado como una partitura</title>
        <desc id="score-desc">
          Tres pentagramas: Castor dirige con un objetivo y un plan; Claude Code y Codex CLI reciben tareas. Dos barras ámbar marcan las
          aprobaciones humanas y la doble barra final, la integración local.
        </desc>

        {STAVES.map((s) => (
          <g key={s.id}>
            <text x={0} y={s.y - 6} fontSize="17" fontWeight={s.accent ? 700 : 600} style={{ fontStretch: "78%" }} fill={s.accent ? "var(--color-cobalt)" : "var(--color-ink)"}>
              {s.label}
            </text>
            <text x={0} y={s.y + 16} fontSize="13.5" fill="var(--color-ink-soft)">
              {s.note}
            </text>
            {[-10, 0, 10].map((dy) => (
              <line key={dy} x1={LEFT} x2={RIGHT} y1={s.y + dy} y2={s.y + dy} stroke="var(--color-ink)" strokeOpacity={0.55} strokeWidth={0.9} />
            ))}
            <line x1={LEFT} x2={LEFT} y1={s.y - 10} y2={s.y + 10} stroke="var(--color-ink)" strokeWidth={1.4} />
          </g>
        ))}

        {/* Assignment ties from the plan to each agent's first task */}
        <g fill="none" stroke="var(--color-cobalt)" strokeWidth={1.1} strokeOpacity={0.7}>
          <m.path d="M 246 95 C 290 100, 300 170, 318 204" {...(reduce ? {} : { initial: { pathLength: 0 }, animate: { pathLength: 1 }, transition: { delay: 0.25 + at(260), duration: 0.6 } })} />
          <m.path d="M 244 99 C 258 210, 296 318, 344 322" {...(reduce ? {} : { initial: { pathLength: 0 }, animate: { pathLength: 1 }, transition: { delay: 0.25 + at(270), duration: 0.7 } })} />
        </g>

        {GATES.map((x) => (
          <m.g key={x} {...appear(x)}>
            <line x1={x} x2={x} y1={64} y2={338} stroke="var(--color-gate)" strokeWidth={2.2} />
            <rect x={x - 5} y={50} width={10} height={10} fill="var(--color-gate)" transform={`rotate(45 ${x} 55)`} />
          </m.g>
        ))}
        <m.text x={GATES[0] + 9} y={58} fontSize="13" fill="var(--color-gate-ink)" fontWeight={600} {...appear(GATES[0])}>
          tu aprobación
        </m.text>

        {NOTES.map((n) => {
          const y = STAVES[n.staff].y
          return (
            <m.g key={n.label} {...appear(n.x)}>
              <ellipse
                cx={n.x}
                cy={y - 5}
                rx={7.2}
                ry={5.2}
                transform={`rotate(-18 ${n.x} ${y - 5})`}
                fill={n.hollow ? "var(--color-paper)" : n.staff === 0 ? "var(--color-cobalt)" : "var(--color-ink)"}
                stroke={n.staff === 0 ? "var(--color-cobalt)" : "var(--color-ink)"}
                strokeWidth={1.6}
              />
              <line x1={n.x + 6.6} x2={n.x + 6.6} y1={y - 7} y2={y - 36} stroke={n.staff === 0 ? "var(--color-cobalt)" : "var(--color-ink)"} strokeWidth={1.3} />
              <text x={n.x} y={y + 30} fontSize="13" textAnchor="middle" fill="var(--color-ink-soft)">
                {n.label}
              </text>
            </m.g>
          )
        })}

        {/* Final double bar: local integration, never a push */}
        <g>
          <line x1={RIGHT - 6} x2={RIGHT - 6} y1={82} y2={338} stroke="var(--color-ink)" strokeWidth={1.2} />
          <line x1={RIGHT} x2={RIGHT} y1={82} y2={338} stroke="var(--color-ink)" strokeWidth={4} />
          <text x={RIGHT} y={58} fontSize="13" textAnchor="end" fill="var(--color-ink-soft)">
            integración local
          </text>
        </g>

        {reduce ? null : (
          // Playhead moves by transform (compositor-friendly), not by attribute.
          <m.line
            x1={LEFT}
            x2={LEFT}
            y1={64}
            y2={346}
            stroke="var(--color-cobalt)"
            strokeWidth={1.5}
            initial={{ x: 0, opacity: 0.9 }}
            animate={{ x: RIGHT - LEFT, opacity: [0.9, 0.9, 0] }}
            transition={{ delay: 0.25, duration: SWEEP_S, ease: "linear", opacity: { delay: 0.25, duration: SWEEP_S + 0.4, times: [0, 0.9, 1] } }}
          />
        )}
      </svg>
      </div>
      <figcaption className="mt-3 text-sm text-ink-soft">Ilustración del modelo. No representa tareas reales en curso.</figcaption>
    </figure>
  )
}
