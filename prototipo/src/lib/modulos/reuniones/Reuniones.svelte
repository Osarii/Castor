<script lang="ts">
  import { onMount } from 'svelte';
  import { ir } from '$lib/estado';
  import { servicios } from '$lib/servicios';
  import type { Reunion } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';

  let reuniones = $state<Reunion[]>([]);
  onMount(async () => { reuniones = await servicios.listarReuniones(); });
</script>

<div class="tablero">
  <h1>Reuniones <span>esta semana</span></h1>
  <p class="sub">El bot graba cada llamada en dos pistas: la tuya y la del empresario.</p>
  <div class="reus">
    {#each reuniones as r, i (r.id ?? `${r.cuando}|${r.hora}|${i}`)}
      <div class="reu" class:ahora={r.ahora}>
        <span class="d mono">{r.cuando}</span>
        <span class="h">{r.hora}</span>
        <b>{r.cliente}</b>
        <span class="det">{r.detalle}</span>
        {#if r.ahora}<button class="btn btn-pri"><Icono nombre="video" />Unirse</button>{:else}<button class="btn">Preparar</button>{/if}
      </div>
    {/each}
    <div class="reu">
      <span class="d mono">DOMINGO 16 · 42 MIN</span>
      <span class="h">Hecha</span>
      <b>Ferretería El Roble</b>
      <span class="det">Sesión inicial, transcrita</span>
      <button class="btn" onclick={() => ir('transcripciones')}>Ver transcripción</button>
    </div>
  </div>
</div>

<style>
  .reus { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; margin-top: 28px; }
  .reu { background: var(--bloque); border-radius: var(--r-lg); padding: 18px; box-shadow: var(--sombra-blq), 0 0 0 1px var(--line); display: flex; flex-direction: column; gap: 6px; }
  .h { font: 700 34px/1 var(--sans); letter-spacing: -0.04em; }
  .d { color: var(--tx-3); letter-spacing: 0.04em; }
  b { font-weight: 600; font-size: 15px; margin-top: 8px; }
  .det { color: var(--tx-3); }
  .btn { margin-top: 12px; align-self: flex-start; }
  .reu.ahora { background: var(--destacado); color: var(--destacado-tx); }
  .reu.ahora .d, .reu.ahora .det { color: var(--destacado-2); }
</style>
