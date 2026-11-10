// Adapted from Magic UI's Hexagon Pattern (MIT, https://magicui.design/docs/components/hexagon-pattern):
// a tiled field of pointy-top hexagons. `lit` cells (column, row) glow in and out one after another,
// echoing Castor's hexagonal emblem. Decorative only; the glow stops under reduced motion.
import { useId } from "react"
import { cn } from "@/lib/utils"

const SQRT3 = Math.sqrt(3)

function hexPoints(cx: number, cy: number, r: number) {
  return Array.from({ length: 6 }, (_, i) => {
    const a = (Math.PI / 3) * i - Math.PI / 2
    return `${(cx + r * Math.cos(a)).toFixed(2)},${(cy + r * Math.sin(a)).toFixed(2)}`
  }).join(" ")
}

export function HexagonPattern({ radius = 26, gap = 3, lit = [], className }: { radius?: number; gap?: number; lit?: [number, number][]; className?: string }) {
  const id = useId()
  const r = radius - gap / 2
  const w = SQRT3 * radius // column step
  const h = 1.5 * radius // row step; odd rows shift half a column
  const centre = (col: number, row: number) => ({ x: col * w + (row % 2 ? w : w / 2), y: row * h + radius })
  return (
    <svg aria-hidden="true" className={cn("pointer-events-none absolute inset-0 size-full", className)}>
      <defs>
        <pattern id={id} width={w} height={h * 2} patternUnits="userSpaceOnUse">
          <g fill="none" stroke="rgba(255,255,255,.07)" strokeWidth={1}>
            <polygon points={hexPoints(w / 2, radius, r)} />
            <polygon points={hexPoints(0, radius + h, r)} />
            <polygon points={hexPoints(w, radius + h, r)} />
          </g>
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill={`url(#${id})`} />
      {lit.map(([col, row], i) => {
        const c = centre(col, row)
        return <polygon key={`${col}-${row}`} points={hexPoints(c.x, c.y, r)} className="cs-hex-lit" style={{ animationDelay: `${i * 1.3}s` }} />
      })}
    </svg>
  )
}
