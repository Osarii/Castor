import { useEffect, type PointerEvent as ReactPointerEvent, type RefObject } from "react"

const reducedMotion = () => typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches === true

/**
 * Reveals `[data-reveal]` and `[data-split]` descendants once they reach the viewport by setting
 * `data-in`. One IntersectionObserver for the whole page; anything already scrolled past (a jump
 * to an anchor) is revealed too, so content is never left hidden.
 */
export function useReveal(root: RefObject<HTMLElement | null>) {
  useEffect(() => {
    const host = root.current
    if (!host) return
    const targets = () => host.querySelectorAll<HTMLElement>("[data-reveal]:not([data-in]), [data-split]:not([data-in])")
    if (reducedMotion() || typeof IntersectionObserver === "undefined") {
      targets().forEach((el) => el.setAttribute("data-in", ""))
      return
    }
    const io = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting || entry.boundingClientRect.top < 0) {
            entry.target.setAttribute("data-in", "")
            io.unobserve(entry.target)
          }
        }
      },
      { threshold: 0.15 },
    )
    targets().forEach((el) => io.observe(el))
    const sweep = () => targets().forEach((el) => { if (el.getBoundingClientRect().top < window.innerHeight * 0.85) el.setAttribute("data-in", "") })
    window.addEventListener("scroll", sweep, { passive: true })
    return () => {
      io.disconnect()
      window.removeEventListener("scroll", sweep)
    }
  }, [root])
}

type ScrollProbe = { el: HTMLElement | null; apply: (progress: number) => void }

/**
 * Scroll-linked CSS variables. `probes` receive how far each element has travelled through the
 * viewport (0 entering at the bottom, 1 leaving at the top). Updates are batched per animation
 * frame and only touch custom properties, so the browser composites transforms off the main path.
 */
export function useScrollProgress(build: () => ScrollProbe[], deps: unknown[] = []) {
  useEffect(() => {
    if (reducedMotion()) return
    const probes = build()
    let queued = false
    const update = () => {
      queued = false
      const vh = window.innerHeight
      for (const { el, apply } of probes) {
        if (!el) continue
        const r = el.getBoundingClientRect()
        apply(Math.min(1, Math.max(0, (vh - r.top) / (vh + r.height))))
      }
    }
    const onScroll = () => {
      if (!queued) {
        queued = true
        requestAnimationFrame(update)
      }
    }
    window.addEventListener("scroll", onScroll, { passive: true })
    window.addEventListener("resize", onScroll)
    update()
    return () => {
      window.removeEventListener("scroll", onScroll)
      window.removeEventListener("resize", onScroll)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps)
}

/** Pointer position as --x/--y on the element under the cursor, for spotlight borders. */
export function trackPointer(event: ReactPointerEvent<HTMLElement>) {
  const el = event.currentTarget
  const r = el.getBoundingClientRect()
  el.style.setProperty("--x", `${event.clientX - r.left}px`)
  el.style.setProperty("--y", `${event.clientY - r.top}px`)
}

export const prefersReducedMotion = reducedMotion
