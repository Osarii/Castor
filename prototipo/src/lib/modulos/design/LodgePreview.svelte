<script lang="ts">
  import { hitTest, type Snapshot, type Element } from "./service";
  let {
    page,
    enabled,
    selected,
    onselect,
  }: {
    page: Snapshot;
    enabled: boolean;
    selected: Element | null;
    onselect: (e: Element | null) => void;
  } = $props();
  let hover = $state<Element | null>(null);
  let active = $derived(hover ?? selected);
  function point(event: PointerEvent | MouseEvent) {
    const svg = event.currentTarget as SVGSVGElement;
    const matrix = svg.getScreenCTM()?.inverse();
    if (!matrix) return null;
    const p = new DOMPoint(event.clientX, event.clientY).matrixTransform(
      matrix,
    );
    return hitTest(page, p.x, p.y);
  }
</script>

<div class="preview">
  <svg
    xmlns="http://www.w3.org/2000/svg"
    width={page.width}
    height={Math.max(page.height, 600)}
    viewBox={`0 0 ${page.width} ${Math.max(page.height, 600)}`}
    role="button"
    tabindex="0"
    onkeydown={(e) => {
      if (e.key === "Escape") onselect(null);
      if (e.key === "Enter" && hover) onselect(hover);
    }}
    aria-label={`Vista estática Lodge: ${page.title}`}
    onpointermove={(e) => {
      if (enabled) hover = point(e);
    }}
    onpointerleave={() => (hover = null)}
    onclick={(e) => {
      if (enabled) onselect(point(e));
    }}
  >
    <rect width="100%" height="100%" fill="var(--blanco-tecnico)" />
    {#each page.paint as item, i (i)}
      {#if item.text !== null}
        <text
          x={item.rect.x}
          y={item.rect.y + (item.font_size ?? 16)}
          fill={item.color}
          font-size={item.font_size ?? 16}
          font-family="sans-serif">{item.text}</text
        >
      {:else}
        <rect
          x={item.rect.x}
          y={item.rect.y}
          width={item.rect.width}
          height={item.rect.height}
          fill={item.color}
        />
      {/if}
    {/each}
    {#if enabled && active}
      <rect
        class="selection"
        x={active.rect.x}
        y={active.rect.y}
        width={active.rect.width}
        height={active.rect.height}
      />
      <title
        >{active.selector} · {Math.round(active.rect.width)} × {Math.round(
          active.rect.height,
        )}</title
      >
    {/if}
  </svg>
</div>

<style>
  .preview {
    overflow: auto;
    background: var(--panel-2);
    min-height: 0;
    height: 100%;
  }
  svg {
    display: block;
  }
  .selection {
    fill: var(--prif);
    stroke: var(--focus-line);
    stroke-width: 2;
    pointer-events: none;
  }
</style>
