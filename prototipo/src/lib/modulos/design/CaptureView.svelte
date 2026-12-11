<script lang="ts">
  import type { Capture } from "./service";
  import DrawingLayer from "./DrawingLayer.svelte";
  let { capture }: { capture: Capture } = $props();
</script>

<svg
  viewBox={`0 0 ${capture.original.width} ${capture.original.height}`}
  role="img"
  aria-label={capture.comment || capture.original.title}
>
  {#if capture.original.screenshot}<image
      href={`data:image/png;base64,${capture.original.screenshot}`}
      width={capture.original.width}
      height={capture.original.height}
    />{:else}<rect
      width="100%"
      height="100%"
      fill="var(--blanco-tecnico)"
    />{#each capture.original.paint as p}{#if p.text !== null}<text
          x={p.rect.x}
          y={p.rect.y + (p.font_size ?? 16)}
          font-size={p.font_size ?? 16}
          fill={p.color}>{p.text}</text
        >{:else}<rect {...p.rect} fill={p.color} />{/if}{/each}{/if}
  <DrawingLayer drawings={capture.drawings} />
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    background: var(--blanco-tecnico);
  }
</style>
