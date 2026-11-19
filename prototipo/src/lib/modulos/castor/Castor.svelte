<script lang="ts">
  import { onMount } from 'svelte';
  import { enTauri, servicios } from '$lib/servicios';
  import type { Caso } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';
  import SinCaso from './SinCaso.svelte';

  let consulta = $state('');
  let recientes = $state<Caso[]>([]);
  let resultados = $state<Caso[] | null>(null); // null = sin búsqueda
  let turno = 0;

  onMount(async () => { recientes = await servicios.recientesCastor(); });

  // Búsqueda reactiva; descarta respuestas viejas si se sigue escribiendo
  $effect(() => {
    const q = consulta.trim();
    const mio = ++turno;
    if (!q) { resultados = null; return; }
    servicios.buscarCasos(q).then((r) => { if (mio === turno) resultados = r; });
  });

  const lista = $derived(resultados ?? recientes);
  const formato = (n: number) => n.toFixed(2).replace('.', ',');
  const sugerencias = ['inventario en excel', 'facturación electrónica con Hacienda'];
</script>

<div class="tablero">
  <h1>Castor <span>· biblioteca privada</span></h1>
  {#if !enTauri()}
    <p class="sub">Disponible en la app de escritorio de Castor.</p>
  {:else}
    <div class="hero">
      <label class="bus">
        <Icono nombre="buscar" />
        <input bind:value={consulta} placeholder="¿Qué problema tiene el cliente?" aria-label="Buscar en Castor" />
      </label>
      <div class="stat"><b>{recientes.length}</b><span>casos recientes, solo visibles para ti</span></div>
    </div>
    <div class="prueba">
      Sugerencias:
      {#each sugerencias as s (s)}<button onclick={() => (consulta = s)}>{s}</button>{/each}
      <span class="mono cuenta">{resultados ? `${resultados.length} ${resultados.length === 1 ? 'caso' : 'casos'}` : 'RECIENTES'}</span>
    </div>
  {/if}

  {#if resultados && resultados.length === 0}
    <SinCaso consulta={consulta.trim()} />
  {:else}
    <div class="res">
      {#each lista as c (c.titulo)}
        <div class="caso">
          <span class="sim">{formato(c.sim)}</span>
          <span class="bar"><i style:width="{c.sim * 100}%"></i></span>
          <b>{c.titulo}</b>
          <span class="meta">{c.meta}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .hero { margin-top: 28px; display: grid; grid-template-columns: minmax(0, 1fr) 260px; gap: 12px; }
  .bus { display: flex; align-items: center; gap: 12px; height: 64px; padding: 0 20px; border-radius: var(--r-lg); background: var(--bloque); box-shadow: var(--sombra-blq), 0 0 0 1px var(--line); transition: box-shadow 0.25s; color: var(--tx-3); }
  .bus:focus-within { box-shadow: var(--sombra-blq), 0 0 0 2px var(--lima); }
  .bus :global(.ic) { width: 22px; height: 22px; }
  input { flex: 1; border: 0; background: none; outline: 0; font-size: 20px; font-weight: 500; letter-spacing: -0.01em; color: var(--tx); }
  input::placeholder { color: var(--tx-3); }
  .stat { border-radius: var(--r-lg); background: var(--destacado); color: var(--destacado-tx); padding: 12px 18px; display: flex; align-items: center; gap: 14px; }
  .stat b { font: 700 34px/1 var(--sans); letter-spacing: -0.04em; }
  .stat span { font-size: 12.5px; color: #c7d8c9; line-height: 1.3; }
  .prueba { display: flex; gap: 6px; align-items: center; margin: 12px 0 20px; color: var(--tx-3); font-size: 12.5px; }
  .prueba button { padding: 4px 10px; border-radius: 9px; background: var(--bloque-2); color: var(--tx-2); }
  .prueba button:hover { color: var(--tx); }
  .cuenta { margin-left: auto; }
  .res { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
  .caso { background: var(--bloque); border-radius: var(--r-lg); padding: 18px; box-shadow: var(--sombra-blq), 0 0 0 1px var(--line); display: flex; flex-direction: column; gap: 6px; animation: entra 0.35s var(--e-out); }
  .sim { font: 700 40px/1 var(--sans); letter-spacing: -0.04em; color: var(--ac); }
  .bar { height: 6px; border-radius: 3px; background: var(--bloque-2); overflow: hidden; margin: 4px 0 8px; }
  .bar i { display: block; height: 100%; background: var(--lima); }
  b { font-weight: 600; font-size: 15px; line-height: 1.3; }
  .meta { color: var(--tx-3); font-size: 12.5px; }
</style>
