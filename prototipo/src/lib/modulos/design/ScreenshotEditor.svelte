<script lang="ts">
  import { COLOR_TRAZO_INICIAL } from '$lib/ui/tokensContenido';
  import { drawingBounds, type Drawing, type Snapshot } from "./service";
  import DrawingLayer from "./DrawingLayer.svelte";
  let {
    page,
    onsave,
    onclose,
  }: {
    page: Snapshot;
    onsave: (drawings: Drawing[], comment: string) => Promise<void>;
    onclose: () => void;
  } = $props();
  let tool = $state<Drawing["tool"] | "select" | "erase">("rect"),
    color = $state(COLOR_TRAZO_INICIAL),
    text = $state(""),
    comment = $state("");
  // Los trazos confirmados se reemplazan; el historial comparte sus puntos inmutables.
  let drawings = $state.raw<Drawing[]>([]),
    past = $state.raw<Drawing[][]>([]),
    future = $state.raw<Drawing[][]>([]),
    draft = $state<Drawing | null>(null),
    selected = $state<string | null>(null),
    error = $state(""),
    saving = $state(false);
  const tools = [
    ["select", "Selección"],
    ["rect", "Rectángulo"],
    ["arrow", "Flecha"],
    ["line", "Línea"],
    ["pencil", "Lápiz"],
    ["text", "Texto"],
    ["highlight", "Resaltado"],
    ["erase", "Borrar"],
  ] as const;
  function commit(next: Drawing[]) {
    past = [...past, drawings];
    drawings = next;
    future = [];
  }
  function undo() {
    if (!past.length) return;
    future = [drawings, ...future];
    drawings = past.at(-1)!;
    past = past.slice(0, -1);
  }
  function redo() {
    if (!future.length) return;
    past = [...past, drawings];
    drawings = future[0];
    future = future.slice(1);
  }
  function position(e: PointerEvent) {
    const svg = e.currentTarget as SVGSVGElement;
    const matrix = svg.getScreenCTM()?.inverse();
    if (!matrix) return { x: 0, y: 0 };
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(matrix);
    return {
      x: Math.max(0, Math.min(page.width, p.x)),
      y: Math.max(0, Math.min(page.height, p.y)),
    };
  }
  function down(e: PointerEvent) {
    if (tool === "erase") return;
    const p = position(e);
    if (tool === "select") {
      selected =
        [...drawings].reverse().find((d) => {
          const b = drawingBounds(d);
          return (
            p.x >= b.x - 8 &&
            p.x <= b.x + b.width + 8 &&
            p.y >= b.y - 8 &&
            p.y <= b.y + b.height + 8
          );
        })?.id ?? null;
      return;
    }
    (e.currentTarget as SVGSVGElement).setPointerCapture(e.pointerId);
    draft = {
      id: crypto.randomUUID(),
      tool: tool as Drawing["tool"],
      points: [p],
      text,
      color,
    };
  }
  function move(e: PointerEvent) {
    if (!draft) return;
    const p = position(e);
    draft = {
      ...draft,
      points:
        draft.tool === "pencil"
          ? [...draft.points.slice(-3998), p]
          : [draft.points[0], p],
    };
  }
  function up() {
    if (!draft) return;
    const next = draft;
    draft = null;
    if (next.tool === "text" && !next.text.trim()) {
      error = "Escribe el texto antes de colocarlo.";
      return;
    }
    commit([...drawings, next]);
  }
</script>

<div class="scrim" role="presentation">
  <div
    role="dialog"
    tabindex="-1"
    aria-modal="true"
    aria-label="Dibujar sobre captura"
    class="editor"
  >
    <header>
      <h2>Dibujar sobre captura</h2>
      <button onclick={onclose} disabled={saving}>Cerrar</button>
    </header>
    <div class="tools">
      {#each tools as [id, label]}<button
          aria-pressed={tool === id}
          onclick={() => (tool = id)}>{label}</button
        >{/each}<label
        >Color<input
          aria-label="Color del trazo"
          type="color"
          bind:value={color}
        /></label
      ><input
        aria-label="Texto para colocar"
        bind:value={text}
        maxlength="200"
        placeholder="Texto"
      /><button onclick={undo} disabled={!past.length}>Deshacer</button><button
        onclick={redo}
        disabled={!future.length}>Rehacer</button
      ><button
        disabled={!selected}
        onclick={() => {
          commit(drawings.filter((d) => d.id !== selected));
          selected = null;
        }}>Eliminar selección</button
      >
    </div>
    <div class="canvas">
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox={`0 0 ${page.width} ${page.height}`}
        width={page.width}
        height={page.height}
        role="application"
        aria-label="Lienzo de anotaciones; usa las herramientas para dibujar"
        onpointerdown={down}
        onpointermove={move}
        onpointerup={up}
        onpointercancel={() => (draft = null)}
      >
        {#if page.screenshot}<image
            href={`data:image/png;base64,${page.screenshot}`}
            width={page.width}
            height={page.height}
          />{:else}<rect
            width="100%"
            height="100%"
            fill="var(--blanco-tecnico)"
          />{#each page.paint as item}{#if item.text !== null}<text
                x={item.rect.x}
                y={item.rect.y + (item.font_size ?? 16)}
                fill={item.color}
                font-size={item.font_size ?? 16}>{item.text}</text
              >{:else}<rect {...item.rect} fill={item.color} />{/if}{/each}{/if}
        <DrawingLayer
          drawings={draft ? [...drawings, draft] : drawings}
          onremove={tool === "erase"
            ? (id) => commit(drawings.filter((d) => d.id !== id))
            : undefined}
        />
        {#if selected}{@const d = drawings.find(
            (d) => d.id === selected,
          )}{#if d}<rect
              {...drawingBounds(d)}
              fill="none"
              stroke="var(--focus-line)"
              stroke-dasharray="4"
            />{/if}{/if}
      </svg>
    </div>
    <footer>
      <label
        >Instrucción para esta zona<textarea
          bind:value={comment}
          maxlength="8000"
          placeholder="Describe el cambio y su resultado esperado"
        ></textarea></label
      >{#if error}<p role="alert">{error}</p>{/if}<button
        disabled={saving || !comment.trim()}
        onclick={async () => {
          saving = true;
          error = "";
          try {
            await onsave($state.snapshot(drawings), comment);
            onclose();
          } catch (e) {
            error = String(e);
          } finally {
            saving = false;
          }
        }}>Guardar captura y trazos</button
      >
    </footer>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    z-index: 1000;
    background: var(--velo-captura);
    display: grid;
    place-items: center;
    padding: 20px;
  }
  .editor {
    background: var(--bg);
    color: var(--txt);
    width: min(1200px, 95vw);
    height: 90vh;
    display: flex;
    flex-direction: column;
    border-radius: 14px;
    padding: 16px;
    gap: 12px;
  }
  header,
  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  header {
    justify-content: space-between;
  }
  h2 {
    font-size: 1.125rem;
    margin: 0;
  }
  .canvas {
    flex: 1;
    overflow: auto;
    background: var(--panel-2);
  }
  svg {
    display: block;
    touch-action: none;
  }
  button,
  input,
  textarea {
    font: inherit;
    padding: 8px;
    border: 1px solid var(--linea);
    background: var(--panel);
    color: inherit;
    border-radius: 6px;
  }
  button[aria-pressed="true"] {
    outline: 2px solid var(--focus-line);
  }
  button:disabled {
    opacity: 0.4;
  }
  label {
    font-size: 0.75rem;
  }
  footer label {
    display: flex;
    gap: 12px;
  }
  textarea {
    flex: 1;
  }
  footer button {
    margin-top: 8px;
  }
</style>
