import { useId } from "react"
import { cn } from "@/lib/utils"

/**
 * Castor's mark ("Emblema contorno"): an outlined hexagon with a faceted beaver head,
 * ears, nose and the two incisors. Single ink, so it follows the page palette.
 */
export function CastorGlyph({ className }: { className?: string }) {
  const mask = useId().replace(/:/g, "")
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" focusable="false" className={cn("size-5", className)}>
      <path d="M12 1.4 21.4 6.8v10.4L12 22.6 2.6 17.2V6.8Z" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinejoin="round" transform="translate(12 12) scale(.94) translate(-12 -12)" />
      <mask id={mask}>
        <path d="M7.6 6.2 10 7.6 8.3 9.6ZM16.4 6.2 14 7.6l1.7 2Z" fill="#fff" />
        <path d="M12 7l4.4 2 1 4.8-2.8 4.2H9.4l-2.8-4.2 1-4.8Z" fill="#fff" />
        <path d="M12 7l4.4 2-4.4 3.6Z" fill="#000" fillOpacity=".3" />
        <path d="M11.1 14.2h1.8l-.9 1Z" fill="#000" />
        <rect x="11.05" y="15.7" width=".85" height="2" fill="#000" />
        <rect x="12.1" y="15.7" width=".85" height="2" fill="#000" />
      </mask>
      <rect width="24" height="24" fill="currentColor" mask={`url(#${mask})`} />
    </svg>
  )
}

/** The glyph on its dark tile, as used in the nav, the diagram centre and avatars. */
export function CastorTile({ className, glyphClassName }: { className?: string; glyphClassName?: string }) {
  return (
    <span aria-hidden="true" className={cn("castor-tile inline-grid size-7 shrink-0 place-items-center rounded-[9px]", className)}>
      <CastorGlyph className={cn("size-[70%]", glyphClassName)} />
    </span>
  )
}
