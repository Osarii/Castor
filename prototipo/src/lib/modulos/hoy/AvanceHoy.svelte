<script lang="ts">
  import type { avanceHoy } from './panoramaHoyModelo';
  let { avance }: { avance: ReturnType<typeof avanceHoy> } = $props();
  const partes = $derived(Object.entries(avance).filter(([, valor]) => valor > 0));
  const texto = $derived(partes.map(([nombre, valor]) => `${valor} ${nombre}`).join(' · '));
</script>

{#if partes.length}
  <div class="avance">
    <div class="barra" aria-hidden="true">
      {#each partes as [nombre, valor] (nombre)}
        <span data-estado={nombre} style:flex-grow={valor}></span>
      {/each}
    </div>
    <small>{texto}</small>
  </div>
{/if}

<style>
  .avance { display:grid; gap:5px; }
  .barra { display:flex; gap:2px; height:5px; border-radius:var(--r-control); overflow:hidden; }
  span { flex-basis:0; background:var(--linea2); }
  [data-estado="integradas"] { background:var(--ok); }
  [data-estado="verificadas"] { background:color-mix(in srgb,var(--ok) 48%,var(--panel)); }
  [data-estado="fallidas"] { background:var(--rojo); }
  [data-estado="descartadas"] { background:var(--linea); }
  small { font-size:11px; color:var(--txt3); }
</style>
