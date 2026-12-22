<script lang="ts">
  import { BrowserInputQueue } from "./inputQueue";
  import { previewPoint } from "./previewGeometry";
  import { onDestroy, onMount } from "svelte";
  import { nombreElemento } from "./edicionModelo";
  import { command, type Snapshot, type Element } from "./service";
  let {
    page,
    project,
    dispatch = command,
    enabled,
    selected,
    onselect,
    onpage,
    onscroll = onpage,
    onerror,
    onactivity = () => {},
    ontamano = () => {},
  }: {
    page: Snapshot;
    project: string;
    dispatch?: typeof command;
    enabled: boolean;
    selected: Element | null;
    onselect: (e: Element, styles: unknown) => void;
    onpage: (p: Snapshot) => void;
    /** La página se detuvo tras desplazarse: es la misma, con otra posición. */
    onscroll?: (p: Snapshot) => void;
    onerror: (e: string) => void;
    onactivity?: (active: boolean) => void;
    ontamano?: (ancho: number, alto: number) => void;
  } = $props();
  let stage: HTMLDivElement | undefined;
  let space = $state({ width: 0, height: 0 });
  const validSize = $derived(page.width > 0 && page.height > 0);
  const fittedWidth = $derived(
    !validSize ? 0 : space.width > 0 && space.height > 0
      ? Math.min(space.width, (space.height * page.width) / page.height)
      : page.width,
  );
  onMount(() => {
    if (!stage) return;
    const observer = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      if (width !== space.width || height !== space.height) { space = { width, height }; ontamano(Math.round(width), Math.round(height)); }
    });
    observer.observe(stage);
    return () => observer.disconnect();
  });
  let keyboardCapture: HTMLTextAreaElement | undefined;
  let disposed = false;
  let reposo: ReturnType<typeof setTimeout> | undefined;
  let interacting = false;
  onDestroy(() => {
    disposed = true;
    clearTimeout(reposo);
    queue.dispose();
    if (interacting) onactivity(false);
  });
  let hover = $state<Element | null>(null),
    inspecting = false,
    selecting = false,
    lastHover = 0,
    hoverSequence = 0,
    selectionSequence = 0;
  $effect(() => {
    page.session_id;
    hover = null;
    hoverSequence++;
    selectionSequence++;
  });
  function point(e: MouseEvent | PointerEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return previewPoint(page, r, e);
  }
  async function inspect(p: { x: number; y: number }, select = false) {
    if (!select && (inspecting || selecting || cuadro)) return;
    if (select) selecting = true;
    else inspecting = true;
    // Hover responses are intentionally independent from selection responses:
    // a slow pointer move must never invalidate (or replace) a click selection.
    const ticket = select ? ++selectionSequence : ++hoverSequence;
    const generation = page.session_id;
    try {
      const r = await dispatch<{ element: Element; styles: unknown }>(
        project,
        "inspect",
        { point: p, session_id: generation },
      );
      const latest = select ? ticket === selectionSequence : ticket === hoverSequence;
      if (!disposed && latest && generation === page.session_id) {
        if (select) {
          hover = null;
          onselect(r.element, r.styles);
        } else if (!selecting) {
          hover = r.element;
        }
      }
    } catch (e) {
      if (!disposed && select) onerror(String(e));
    } finally {
      if (select) selecting = false;
      else inspecting = false;
    }
  }
  // Mientras se desplaza llegan imágenes ligeras en continuo; al detenerse, una nítida.
  let cuadro = $state.raw<string | null>(null), movimientos = 0, desplazada = false;
  // La foto nítida ocupa el navegador: se pide solo al parar, no entre un giro de rueda y otro.
  const REPOSO_SCROLL = 320;
  async function asentar() {
    const ticket = movimientos;
    try {
      const { page: nitida } = await dispatch<{ page: Snapshot }>(project, "scroll_end");
      if (disposed || ticket !== movimientos) return;
      desplazada = false;
      cuadro = null;
      onscroll(nitida);
    } catch (e) { if (!disposed) { desplazada = false; cuadro = null; onerror(String(e)); } }
    if (!disposed && ticket === movimientos) { interacting = false; onactivity(false); }
  }
  const queue = new BrowserInputQueue(
    async ({ kind, data }) => {
      if (kind === "scroll") {
        desplazada = true;
        const { image } = await dispatch<{ image: string | null }>(project, "scroll", data);
        if (!disposed && image) cuadro = image;
        return;
      }
      const next = await dispatch<Snapshot>(project, "input", { kind, ...data });
      if (!disposed) { desplazada = false; cuadro = null; onpage(next); }
    },
    (error) => { if (!disposed) onerror(String(error)); },
    (active) => {
      if (disposed) return;
      clearTimeout(reposo);
      if (active) {
        if (!interacting) { interacting = true; onactivity(true); }
      } else reposo = setTimeout(() => { if (desplazada) void asentar(); else { interacting = false; onactivity(false); } }, desplazada ? REPOSO_SCROLL : 150);
    },
  );
  function input(kind: string, data: Record<string, unknown>) {
    queue.push(kind, data);
  }
  function click(e: MouseEvent) {
    const p = point(e);
    if (!p) return;
    if (enabled) void inspect(p, true);
    else {
      input("click", p);
      keyboardCapture?.focus({ preventScroll: true });
    }
  }
  function composition(e: CompositionEvent) {
    if (!enabled && e.data) input("text", { text: e.data });
    if (keyboardCapture) keyboardCapture.value = "";
  }
  function key(e: KeyboardEvent) {
    if (e.isComposing) return;
    if (enabled || e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.key.length === 1 && e.key !== "Dead") {
      e.preventDefault();
      input("text", { text: e.key });
    } else if (
      [
        "Backspace",
        "Tab",
        "Enter",
        "Escape",
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "Delete",
      ].includes(e.key)
    ) {
      e.preventDefault();
      input("key", { key: e.key });
    }
  }
  function wheel(e: WheelEvent) {
    e.preventDefault();
    const p = point(e);
    if (!p || !e.deltaY) return;
    movimientos++;
    hover = null;
    input("scroll", {
      ...p,
      delta:
        e.deltaY *
        (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? page.height : 1),
    });
  }
</script>

<div class="viewport-stage" bind:this={stage}>
  <div
    class="viewport"
    style={`width:min(100%,${fittedWidth}px);aspect-ratio:${validSize ? `${page.width}/${page.height}` : "1/1"}`}
    role="button"
    aria-label="Navegador del proyecto"
    tabindex="0"
    onpointermove={(e) => {
      if (enabled && performance.now() - lastHover > 100) {
        lastHover = performance.now();
        const p = point(e);
        if (p) void inspect(p);
      }
    }}
    onpointerleave={() => (hover = null)}
    onclick={click}
    onkeydown={key}
    oncompositionend={composition}
    onpaste={(e) => {
      if (!enabled) {
        e.preventDefault();
        input("text", { text: e.clipboardData?.getData("text/plain") ?? "" });
      }
    }}
    onwheel={wheel}
  >
    <textarea
      class="keyboard-capture"
      bind:this={keyboardCapture}
      aria-label="Escritura en la página"
      tabindex="-1"
      spellcheck="false"
    ></textarea>
    <img
      src={cuadro ? `data:image/jpeg;base64,${cuadro}` : `data:image/png;base64,${page.screenshot}`}
      alt={page.title}
      draggable="false"
      decoding={cuadro ? "sync" : "async"}
    />
    {#each validSize && !cuadro ? [selected, enabled && hover?.selector !== selected?.selector ? hover : null] : [] as element, i (i)}{#if element}
      <div
        class="highlight" class:tentativo={i === 1}
        style={`left:${(100 * element.rect.x) / page.width}%;top:${(100 * element.rect.y) / page.height}%;width:${(100 * element.rect.width) / page.width}%;height:${(100 * element.rect.height) / page.height}%`}
      >
        <span
          >{nombreElemento(element)}</span
        >
      </div>{/if}{/each}
  </div>
</div>

<style>
  .viewport-stage {
    height: 100%;
    width: 100%;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    box-sizing: border-box;
    overflow: hidden;
  }
  .keyboard-capture {
    position: absolute;
    width: 1px;
    height: 1px;
    opacity: 0;
    pointer-events: none;
    left: 0;
    top: 0;
    padding: 0;
    border: 0;
  }
  .viewport {
    position: relative;
    border-radius: 12px;
    width: 100%;
    background: var(--centro);
    overflow: hidden;
    outline-offset: -2px;
    touch-action: none;
    contain: layout paint;
  }
  img {
    width: 100%;
    height: 100%;
    display: block;
    pointer-events: none;
  }
  .highlight {
    position: absolute;
    box-sizing: border-box;
    pointer-events: none;
    border: 2px solid var(--inspeccion);
    border-radius: 3px;
  }
  .tentativo { border-width: 1px; }
  .highlight span {
    position: absolute;
    bottom: 100%;
    left: 0;
    background: var(--inspeccion);
    color: var(--sobre-inspeccion);
    font-size: 13px;
    font-weight: 600;
    line-height: 1;
    padding: 4px 6px;
    border-radius: 4px 4px 0 0;
    white-space: nowrap;
    max-width: 300px;
    overflow: hidden;
  }
  .viewport:focus-visible {
    outline: 2px solid var(--inspeccion);
    outline-offset: -2px;
  }
</style>
