// Adapted from Magic UI's Animated Shiny Text (MIT, https://magicui.design/docs/components/animated-shiny-text):
// a band of light sweeps across the text now and then. It stays still under reduced motion.
import type { ReactNode } from "react"
import { cn } from "@/lib/utils"

export function ShinyText({ children, className }: { children: ReactNode; className?: string }) {
  return <span className={cn("cs-shiny", className)}>{children}</span>
}
