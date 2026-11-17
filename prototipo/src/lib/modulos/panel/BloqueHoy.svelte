<script lang="ts">
  import { ir } from '$lib/estado';
  import type { Reunion } from '$lib/tipos';

  let { reuniones }: { reuniones: Reunion[] } = $props();
  const hoy = $derived(reuniones.filter((r) => r.cuando.startsWith('HOY')));
</script>

<div class="blq hoy">
  <div class="blq-cab"><h2>Hoy</h2><button class="mono" onclick={() => ir('reuniones')}>VER TODO</button></div>
  <div class="linea">
    {#each hoy as r (r.hora)}
      <div class="r" class:ahora={r.ahora}>
        <span class="mono">{r.hora}</span>
        <div><b>{r.cliente}</b><span>{r.detalle.split(' · ')[0]}</span></div>
        {#if r.ahora}<span class="mono pronto">PRONTO</span>{:else}<button class="btn">Preparar</button>{/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .hoy { grid-column: span 5; }
  .linea { display: grid; gap: 4px; }
  .r { display: grid; grid-template-columns: 52px 1fr auto; gap: 12px; align-items: center; padding: 10px; border-radius: 12px; transition: background-color 0.2s; }
  .r:hover { background: var(--hover); }
  .r.ahora { background: var(--bloque-2); }
  b { font-weight: 600; display: block; }
  .r span:not(.mono) { color: var(--tx-3); font-size: 12.5px; }
  .pronto { color: var(--ac); }
</style>
