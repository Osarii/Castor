<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, children }: { titulo?: string; children: Snippet } = $props();
</script>

<section class="tarjeta-herramienta" aria-label={titulo}>
  {#if titulo}<h3>{titulo}</h3>{/if}
  {@render children()}
</section>

<style>
  .tarjeta-herramienta { display:grid; align-content:start; gap:10px; min-width:0; padding:16px; border:1px solid var(--linea); border-top-color:var(--borde-superior-tarjeta); border-radius:12px; background:var(--panel); }
  h3 { margin:0; font-size:var(--f-base); font-weight:650; }
  .tarjeta-herramienta > :global(.estado-panel) { min-height:9rem; border:0; background:transparent; padding:0; align-content:center; justify-items:center; }
  .tarjeta-herramienta > :global(.estado-panel .mensaje) { display:grid; justify-items:center; text-align:center; align-items:center; }
  .tarjeta-herramienta > :global(.estado-panel .recuperacion) { padding:0; justify-content:center; }
</style>
