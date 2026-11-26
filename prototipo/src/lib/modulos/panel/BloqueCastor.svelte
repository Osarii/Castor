<script lang="ts">
  import { onMount } from 'svelte';
  import { ir } from '$lib/estado';
  import { servicios } from '$lib/servicios';
  import Icono from '$lib/ui/Icono.svelte';

  let recientes = $state<{ q: string; sim: string }[]>([]);
  let cargado = $state(false);
  // Casos reales de tu biblioteca privada (búsqueda del servidor Quimera).
  onMount(async () => {
    try {
      const casos = await servicios.recientesCastor();
      recientes = casos.map((c) => ({ q: c.titulo, sim: c.sim.toFixed(2).replace('.', ',') }));
    } catch { /* sin servidor: queda vacío */ }
    cargado = true;
  });
</script>

<div class="blq castor">
  <div class="blq-cab"><h2>Quimera</h2><span class="mono">PRIVADO</span></div>
  <button class="bus" onclick={() => ir('castor')}><Icono nombre="buscar" />Describe el problema del cliente…</button>
  <div class="lista">
    {#each recientes as r (r.q)}
      <div class="r"><span>{r.q}</span><span class="mono">{r.sim}</span></div>
    {:else}
      {#if cargado}<p class="vacio-c">Sin búsquedas recientes en tu biblioteca.</p>{/if}
    {/each}
  </div>
</div>

<style>
  .castor { grid-column: span 5; display: flex; flex-direction: column; }
  .bus { display: flex; align-items: center; gap: 8px; height: 42px; padding: 0 12px; border-radius: 12px; background: var(--panel); color: var(--txt3); text-align: left; }
  .bus:hover { color: var(--txt2); }
  .lista { margin-top: 8px; }
  .r { display: flex; justify-content: space-between; padding: 10px 2px; border-bottom: 1px solid var(--linea); }
  .r:last-child { border: 0; }
  .r .mono { color: var(--pri); }
.vacio-c { margin: 8px 0 0; color: var(--txt3); }
</style>
