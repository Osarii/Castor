<script lang="ts">
  import { onMount } from 'svelte';
  import { avisoAutomatizaciones, automatizaciones, iniciarAutomatizaciones } from './estado';
  import { abrirPanel } from '$lib/shell/escritorio.svelte';
  const pendientes = $derived($automatizaciones.lista.filter(a => a.historial.some(e => e.estado === 'pendiente' || e.estado === 'enviada')).length);
  onMount(iniciarAutomatizaciones);
</script>

{#if $avisoAutomatizaciones || pendientes || $automatizaciones.error}
  <aside aria-label="Aviso de automatizaciones">
    <p role="status">{$automatizaciones.error || (pendientes ? `${pendientes} trabajos requieren tu decisión.` : $avisoAutomatizaciones)}</p>
    <button class="b" onclick={() => { abrirPanel('automatizaciones'); avisoAutomatizaciones.set(''); }}>Revisar automatizaciones</button>
    {#if $avisoAutomatizaciones && !pendientes}<button class="b" onclick={() => avisoAutomatizaciones.set('')}>Entendido</button>{/if}
  </aside>
{/if}

<style>
  aside{padding:14px;background:var(--superficie);border:1px solid var(--linea2);border-radius:var(--r-panel);display:flex;flex-wrap:wrap;gap:8px}p{width:100%;margin:0;color:var(--txt);font-size:var(--f-sec);overflow-wrap:anywhere}.b{height:auto;min-height:36px;white-space:normal}
</style>
