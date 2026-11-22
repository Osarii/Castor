<script lang="ts">
  import { drawingBounds, type Drawing } from "./service";
  let {
    drawings,
    onremove,
  }: { drawings: Drawing[]; onremove?: (id: string) => void } = $props();
</script>

<defs
  ><marker
    id="design-arrow"
    viewBox="0 0 10 10"
    refX="8"
    refY="5"
    markerWidth="6"
    markerHeight="6"
    orient="auto-start-reverse"
    ><path d="M 0 0 L 10 5 L 0 10 z" fill="context-stroke" /></marker
  ></defs
>
{#each drawings as d (d.id)}
  {@const bounds = drawingBounds(d)}
  <g
    stroke={d.color}
    stroke-width="3"
    fill="none"
    role="presentation"
    onclick={(e) => {
      if (onremove) {
        e.stopPropagation();
        onremove(d.id);
      }
    }}
  >
    {#if d.tool === "rect" || d.tool === "highlight"}<rect
        {...bounds}
        fill={d.tool === "highlight" ? d.color : "none"}
        fill-opacity="0.25"
      />
    {:else if d.tool === "text"}<text
        x={d.points[0].x}
        y={d.points[0].y}
        fill={d.color}
        stroke="none"
        font-size="20">{d.text}</text
      >
    {:else if d.tool === "pencil"}<polyline
        points={d.points.map((p) => `${p.x},${p.y}`).join(" ")}
        stroke-linecap="round"
        stroke-linejoin="round"
      />
    {:else}<line
        x1={d.points[0].x}
        y1={d.points[0].y}
        x2={d.points.at(-1)?.x}
        y2={d.points.at(-1)?.y}
        marker-end={d.tool === "arrow" ? "url(#design-arrow)" : undefined}
      />{/if}
  </g>
{/each}
