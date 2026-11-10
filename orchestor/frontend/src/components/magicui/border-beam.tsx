// Adapted from Magic UI's Border Beam (MIT, https://magicui.design/docs/components/border-beam): a short
// glowing segment travels around its parent's border. The parent needs `relative` and a border radius;
// the beam stops under reduced motion.
import type { CSSProperties } from "react"
import { cn } from "@/lib/utils"

export function BorderBeam({ size = 90, duration = 9, delay = 0, className }: { size?: number; duration?: number; delay?: number; className?: string }) {
  return (
    <span aria-hidden="true" className={cn("cs-border-beam pointer-events-none absolute inset-0 rounded-[inherit]", className)}>
      <span className="cs-border-beam-dot" style={{ "--beam-size": `${size}px`, "--beam-duration": `${duration}s`, "--beam-delay": `-${delay}s` } as CSSProperties} />
    </span>
  )
}
