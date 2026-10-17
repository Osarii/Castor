import { vi } from "vitest"

/** Minimal 2D context: enough for the halftone layout and draw loop. */
export function fakeContext(coverage = 255) {
  return {
    font: "",
    fillStyle: "",
    textBaseline: "",
    globalAlpha: 1,
    globalCompositeOperation: "source-over",
    measureText: (text: string) => ({ width: text.length * 60, actualBoundingBoxAscent: 70 }),
    fillText: vi.fn(),
    // Every pixel inked so every grid cell produces a dot.
    getImageData: (_x: number, _y: number, w: number, h: number) => {
      const data = new Uint8ClampedArray(w * h * 4)
      for (let i = 3; i < data.length; i += 4) data[i] = coverage
      return { data }
    },
    createImageData: (w: number, h: number) => ({ data: new Uint8ClampedArray(w * h * 4) }),
    putImageData: vi.fn(),
    setTransform: vi.fn(),
    fillRect: vi.fn(),
    beginPath: vi.fn(),
    arc: vi.fn(),
    fill: vi.fn(),
    createPattern: () => ({}),
  }
}

export function installCanvas(ctx: ReturnType<typeof fakeContext> | null = fakeContext()) {
  return vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((() => ctx) as unknown as HTMLCanvasElement["getContext"])
}

/** Records observers so tests can trigger and inspect them. */
export function installObservers() {
  const resize: { cb: () => void; disconnect: ReturnType<typeof vi.fn> }[] = []
  const intersect: { cb: (e: { isIntersecting: boolean }[]) => void; disconnect: ReturnType<typeof vi.fn> }[] = []
  class RO {
    disconnect = vi.fn()
    constructor(cb: () => void) {
      resize.push({ cb, disconnect: this.disconnect })
    }
    observe() {}
    unobserve() {}
  }
  class IO {
    disconnect = vi.fn()
    constructor(cb: (e: { isIntersecting: boolean }[]) => void) {
      intersect.push({ cb, disconnect: this.disconnect })
    }
    observe() {}
    unobserve() {}
    takeRecords() {
      return []
    }
  }
  vi.stubGlobal("ResizeObserver", RO)
  vi.stubGlobal("IntersectionObserver", IO)
  return { resize, intersect }
}

export function installMatchMedia(reduced: boolean) {
  const listeners = new Set<() => void>()
  const mql = {
    matches: reduced,
    media: "(prefers-reduced-motion: reduce)",
    addEventListener: (_: string, fn: () => void) => listeners.add(fn),
    removeEventListener: (_: string, fn: () => void) => listeners.delete(fn),
    addListener() {},
    removeListener() {},
    onchange: null,
    dispatchEvent: () => false,
  }
  vi.spyOn(window, "matchMedia").mockImplementation(() => mql as unknown as MediaQueryList)
  return { mql, listeners }
}
