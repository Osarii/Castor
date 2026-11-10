<script>
  import { BaseEdge, EdgeLabel, getBezierPath } from '@xyflow/svelte';
  let { id, sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition, data, selected = false } = $props();
  const geometry = $derived(getBezierPath({ sourceX, sourceY, targetX, targetY, sourcePosition, targetPosition }));
</script>
<BaseEdge {id} path={geometry[0]} style="stroke: var(--edge-line); stroke-width: 1"/>
<EdgeLabel x={geometry[1] + (data.desplazamiento ?? 0) * 28} y={geometry[2]}><span class="edge-number {data.estado}" class:shown={selected || data.selected} title={data.nombre}>{data.numero}</span></EdgeLabel>
{#if data.estado === 'activo' || data.estado === 'reparando'}
  <circle r="2" class="cable-pulse" fill="var(--accent)"><animateMotion dur="3s" repeatCount="indefinite" path={geometry[0]}/></circle>
{/if}
