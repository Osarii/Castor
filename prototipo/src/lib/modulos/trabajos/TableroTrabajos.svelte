<script lang="ts">
  import {
    abrirTrabajo,
    alternarSector,
    buscarTrabajos,
    trabajos,
    trabajosFiltrados,
  } from '$lib/estado';
  import type { SectorTrabajo, Trabajo } from '$lib/tipos';

  const SECTORES: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística'];
  const lista = $derived(trabajosFiltrados());

  function formatoPrecio(t: Trabajo) {
    return `$${t.presupuestoMin.toLocaleString('en-US')} – $${t.presupuestoMax.toLocaleString('en-US')}`;
  }
</script>

<div class="trab-hoja">
  <span class="mono">Consultor FDE</span>
  <h2 class="trab-h2">Trabajos para ti</h2>

  <label for="trab-buscar" class="sr-only">Buscar trabajo por tema o sector</label>
  <input
    id="trab-buscar"
    class="buscar"
    type="search"
    placeholder="Buscar por tema o sector…"
    value={trabajos.busqueda}
    oninput={(e) => buscarTrabajos((e.currentTarget as HTMLInputElement).value)}
  />

  <div class="sectores" role="group" aria-label="Filtrar por sector">
    {#each SECTORES as sector (sector)}
      <button
        type="button"
        class="sector"
        aria-pressed={trabajos.sectorActivo === sector}
        onclick={() => alternarSector(sector)}
      >
        {sector}
      </button>
    {/each}
  </div>

  {#if lista.length === 0}
    <p class="vacio">No hay trabajos que coincidan con tu búsqueda.</p>
  {:else}
    <div class="tarjetas">
      {#each lista as t (t.id)}
        <button type="button" class="tarjeta" onclick={() => abrirTrabajo(t.id)}>
          <div class="tarjeta-top">
            <span class="mono">{t.sector}</span>
            <span class="encaje">{t.encaje}% encaje</span>
          </div>
          <h3>{t.titulo}</h3>
          <span class="precio">{formatoPrecio(t)}</span>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .buscar {
    width: 100%;
    min-height: 44px;
    padding: 0 14px;
    margin-top: 8px;
    border-radius: 12px;
    border: 1px solid var(--line-2);
    background: var(--bloque-2);
    color: var(--tx);
  }
  .buscar::placeholder { color: var(--tx-3); }
  .sectores { display: flex; gap: 8px; flex-wrap: wrap; margin: 12px 0 16px; }
  .sector {
    min-height: 44px;
    padding: 0 14px;
    border-radius: 99px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 13.5px;
    font-weight: 500;
    border: 1px solid var(--line);
  }
  .sector[aria-pressed='true'] {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    border-color: transparent;
    font-weight: 600;
  }
  .tarjetas { display: grid; gap: 10px; }
  .tarjeta {
    width: 100%;
    text-align: left;
    padding: 16px;
    border-radius: 16px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: grid;
    gap: 8px;
    transition: border-color 0.16s, background-color 0.16s;
  }
  .tarjeta:hover { border-color: var(--line-2); background: var(--hover); }
  .tarjeta-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .tarjeta h3 { margin: 0; font-size: 15.5px; font-weight: 600; line-height: 1.3; }
  .encaje {
    font: 600 11.5px var(--mono);
    color: var(--t-lima-tx);
    background: var(--t-lima-bg);
    padding: 3px 9px;
    border-radius: 99px;
    white-space: nowrap;
  }
  .precio { font-weight: 600; color: var(--t-punt); font-size: 14.5px; }
  .vacio { color: var(--tx-2); margin: 8px 0 0; }
</style>
