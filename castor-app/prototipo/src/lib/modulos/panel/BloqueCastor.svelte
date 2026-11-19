<script lang="ts">
  import { ir } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const recientes = [
    { q: 'inventario en Excel por sucursal', sim: '0,78' },
    { q: 'pedidos por WhatsApp sin pago', sim: '0,71' },
    { q: 'facturación electrónica con Hacienda', sim: null },
  ];
</script>

<div class="blq castor">
  <div class="blq-cab"><h2>Castor</h2><span class="mono">PRIVADO</span></div>
  <button class="bus" onclick={() => ir('castor')}><Icono nombre="buscar" />Describe el problema del cliente…</button>
  <div class="lista">
    {#each recientes as r (r.q)}
      <div class="r"><span>{r.q}</span><span class="mono" class:no={!r.sim}>{r.sim ?? 'SIN CASO'}</span></div>
    {/each}
  </div>
</div>

<style>
  .castor { grid-column: span 5; display: flex; flex-direction: column; }
  .bus { display: flex; align-items: center; gap: 8px; height: 42px; padding: 0 12px; border-radius: 12px; background: var(--bloque-2); color: var(--tx-3); text-align: left; }
  .bus:hover { color: var(--tx-2); }
  .lista { margin-top: 8px; }
  .r { display: flex; justify-content: space-between; padding: 10px 2px; border-bottom: 1px solid var(--line); }
  .r:last-child { border: 0; }
  .r .mono { color: var(--ac); }
  .r .mono.no { color: var(--tx-3); }
</style>
