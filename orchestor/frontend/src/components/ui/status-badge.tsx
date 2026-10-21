import type { ReactNode } from "react"
import { cn } from "@/lib/utils"

export type BadgeTone = "ok" | "run" | "gate" | "alert" | "idle"

/** Status label with a shape-coded glyph (check, hourglass, diamond, cross, dashed ring). */
export function StatusBadge({ tone = "idle", children, className }: { tone?: BadgeTone; children: ReactNode; className?: string }) {
  return (
    <span data-tone={tone === "idle" ? undefined : tone} className={cn("cs-badge", className)}>
      <i aria-hidden="true" />
      {children}
    </span>
  )
}
