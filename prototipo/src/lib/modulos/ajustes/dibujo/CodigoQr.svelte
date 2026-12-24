<script lang="ts">
  let { matriz, etiqueta, apagado = false }: { matriz: readonly (readonly boolean[])[]; etiqueta: string; apagado?: boolean } = $props();
</script>
<svg viewBox="-3 -3 35 35" role="img" aria-label={etiqueta} class:apagado>
  <rect x="-3" y="-3" width="35" height="35" fill="var(--blanco-qr)" />
  {#each matriz as fila, r (r)}{#each fila as oscuro, c (c)}{#if oscuro}<rect x={c} y={r} width="1" height="1" fill="var(--tinta-qr)" />{/if}{/each}{/each}
</svg>
<style>
  svg { display:block; flex:none; width:232px; max-width:100%; aspect-ratio:1; shape-rendering:crispEdges; }
  .apagado { opacity:.35; }
</style>
