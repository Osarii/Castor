import { describe, expect, it, vi } from "vitest"
import { render, screen } from "@testing-library/react"
import HalftoneWordmarkFooter, { hwfDpr, hwfFitSize, hwfGap, hwfHex, hwfRadius, hwfStep, hwfWarmth } from "@/components/ui/halftone-wordmark-footer"
import { fakeContext, installCanvas, installMatchMedia, installObservers } from "@/test/canvas"

describe("halftone pure helpers", () => {
  it("hwfHex parses #rgb and #rrggbb and rejects anything else", () => {
    expect(hwfHex("#16237f")).toEqual([22, 35, 127])
    expect(hwfHex("e6e")).toEqual([238, 102, 238])
    expect(hwfHex("#12")).toBeNull()
    expect(hwfHex("rgb(0,0,0)")).toBeNull()
    expect(hwfHex("")).toBeNull()
  })
  it("hwfRadius is area-true and clamps coverage", () => {
    expect(hwfRadius(0, 6)).toBe(0)
    expect(hwfRadius(1, 6)).toBeCloseTo(3.36)
    expect(hwfRadius(0.25, 6)).toBeCloseTo(hwfRadius(1, 6) / 2)
    expect(hwfRadius(2, 6)).toBe(hwfRadius(1, 6))
    expect(hwfRadius(-1, 6)).toBe(0)
  })
  it("hwfStep pushes away from the pointer and settles home without it", () => {
    const [x] = hwfStep(10, 10, 0, 0, 10, 10, 5, 10, 80)
    expect(x).toBeGreaterThan(10)
    let s = [30, 30, 4, -3]
    for (let i = 0; i < 400; i++) s = hwfStep(s[0], s[1], s[2], s[3], 10, 10, -1e5, -1e5, 80)
    expect(s[0]).toBeCloseTo(10, 3)
    expect(s[1]).toBeCloseTo(10, 3)
  })
  it("hwfStep ignores a zero radius", () => {
    expect(hwfStep(10, 10, 0, 0, 10, 10, 10, 10, 0)).toEqual([10, 10, 0, 0])
  })
  it("hwfWarmth grows with displacement and saturates at 1", () => {
    expect(hwfWarmth(0, 0, 0, 0, 28)).toBe(0)
    expect(hwfWarmth(14, 0, 0, 0, 28)).toBeCloseTo(0.5)
    expect(hwfWarmth(100, 0, 0, 0, 28)).toBe(1)
    expect(hwfWarmth(5, 5, 0, 0, 0)).toBe(0)
  })
  it("hwfFitSize scales the 100px measurement to the width", () => {
    expect(hwfFitSize(400, 1200)).toBe(300)
    expect(hwfFitSize(0, 1200)).toBe(0)
  })
  it("hwfDpr caps at 2 and respects the pixel budget", () => {
    expect(hwfDpr(3, 390, 440)).toBe(2)
    expect(hwfDpr(1, 1440, 600)).toBe(1)
    expect(hwfDpr(2, 3840, 1200, 4_200_000)).toBeLessThan(2)
    expect(hwfDpr(2, 3840, 1200, 4_200_000) ** 2 * 3840 * 1200).toBeLessThanOrEqual(4_200_001)
  })
  it("hwfGap widens the grid only when it would exceed the cell budget", () => {
    expect(hwfGap(6, 1440, 600)).toBe(6)
    expect(hwfGap(2, 100, 100)).toBe(3)
    expect((3840 / hwfGap(6, 3840, 1200)) * (1200 / hwfGap(6, 3840, 1200))).toBeLessThanOrEqual(60_000)
  })
})

describe("HalftoneWordmarkFooter", () => {
  it("renders the osarii wordmark semantically with an aria-hidden canvas and real links", () => {
    installCanvas()
    installObservers()
    installMatchMedia(false)
    const { container } = render(<HalftoneWordmarkFooter />)
    expect(container.querySelector("canvas")).toHaveAttribute("aria-hidden", "true")
    expect(container.querySelector(".hwf-sr")).toHaveTextContent("osarii")
    expect(screen.getByText("OSARII")).toBeInTheDocument()
    expect(container.textContent).not.toMatch(/halden|Halden|Oslo|Lisbon|\+47/)
    const hrefs = [...container.querySelectorAll("a")].map((a) => a.getAttribute("href"))
    expect(hrefs.length).toBeGreaterThan(0)
    expect(hrefs).not.toContain("#")
    expect(screen.getByRole("button", { name: /Volver arriba/ })).toBeInTheDocument()
  })

  it("draws dots, caps the backing store on resize, and cleans up on unmount", () => {
    const ctx = fakeContext()
    installCanvas(ctx)
    const obs = installObservers()
    const media = installMatchMedia(false)
    const raf = vi.spyOn(window, "requestAnimationFrame").mockImplementation((cb) => {
      cb(performance.now())
      return 1
    })
    const caf = vi.spyOn(window, "cancelAnimationFrame").mockImplementation(() => {})
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 300, height: 120, top: 0, left: 0, right: 300, bottom: 120, x: 0, y: 0, toJSON() {} } as DOMRect)
    Object.defineProperty(window, "devicePixelRatio", { value: 3, configurable: true })
    const removeSpy = vi.spyOn(HTMLElement.prototype, "removeEventListener")

    const { container, unmount } = render(<HalftoneWordmarkFooter dotGap={6} />)
    const canvas = container.querySelector("canvas")!
    expect(canvas.width).toBe(600)
    expect(canvas.height).toBe(240)
    expect(ctx.arc).toHaveBeenCalled()

    vi.mocked(HTMLElement.prototype.getBoundingClientRect).mockReturnValue({ width: 500, height: 200, top: 0, left: 0, right: 500, bottom: 200, x: 0, y: 0, toJSON() {} } as DOMRect)
    obs.resize[0].cb()
    expect(canvas.width).toBe(1000)
    expect(raf).toHaveBeenCalled()

    unmount()
    expect(obs.resize[0].disconnect).toHaveBeenCalled()
    expect(obs.intersect[0].disconnect).toHaveBeenCalled()
    expect(caf).toHaveBeenCalled()
    expect(removeSpy.mock.calls.map((c) => c[0])).toEqual(expect.arrayContaining(["pointermove", "pointerleave", "pointerdown"]))
    expect(media.listeners.size).toBe(0)
  })

  it("with reduced motion the pointer never wakes the animation loop", () => {
    const ctx = fakeContext()
    installCanvas(ctx)
    installObservers()
    installMatchMedia(true)
    let frames = 0
    vi.spyOn(window, "requestAnimationFrame").mockImplementation((cb) => {
      if (frames++ < 20) cb(performance.now())
      return frames
    })
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({ width: 300, height: 120, top: 0, left: 0, right: 300, bottom: 120, x: 0, y: 0, toJSON() {} } as DOMRect)
    const { container } = render(<HalftoneWordmarkFooter />)
    const settled = frames
    const root = container.querySelector("footer")!
    root.dispatchEvent(new PointerEvent("pointermove", { clientX: 40, clientY: 60 }))
    root.dispatchEvent(new PointerEvent("pointerdown", { clientX: 40, clientY: 60 }))
    expect(frames).toBe(settled)
    expect(ctx.arc).toHaveBeenCalled()
  })

  it("falls back to a readable text wordmark when no 2D canvas exists", () => {
    installCanvas(null)
    installObservers()
    installMatchMedia(false)
    const { container } = render(<HalftoneWordmarkFooter />)
    expect(container.querySelector("footer")).toHaveClass("hwf-nocanvas")
    expect(container.querySelector(".hwf-fallback")).toHaveTextContent("osarii")
  })
})
