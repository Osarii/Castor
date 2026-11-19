<script lang="ts">
  import { SECTORES_TRABAJO } from '$lib/datos/trabajos';
  import { abrirTrabajo, filtrarSector, trabajos, trabajosFiltrados } from '$lib/estado';
  import type { Trabajo } from '$lib/tipos';

  const lista = $derived(trabajosFiltrados());

  function formatoPresupuesto(t: Trabajo) {
    return `$${t.presupuestoMin.toLocaleString('en-US')} – $${t.presupuestoMax.toLocaleString('en-US')}`;
  }
</script>

<div class="blq">
  <div class="trab-fila">
    <div>
      <span class="mono">Trabajos abiertos</span>
      <h2 class="titulo">Encuentra tu próximo proyecto</h2>
    </div>
    <span class="mono">{lista.length} {lista.length === 1 ? 'resultado' : 'resultados'}</span>
  </div>

  <div class="filtros" role="group" aria-label="Filtrar trabajos por sector">
    {#each SECTORES_TRABAJO as sector (sector)}
      <button
        type="button"
        class="filtro"
        class:activo={trabajos.sectorActivo === sector}
        aria-pressed={trabajos.sectorActivo === sector}
        onclick={() => filtrarSector(sector)}
      >
        {sector}
      </button>
    {/each}
  </div>

  {#if lista.length === 0}
    <div class="vacio">
      <span class="mono">Sin resultados</span>
      <h3>No hay trabajos abiertos en {trabajos.sectorActivo}</h3>
      <p>Prueba con otro sector o limpia el filtro para ver todos los proyectos disponibles.</p>
      <button type="button" class="btn btn-pri" onclick={() => filtrarSector('Todos')}>
        Limpiar filtros
      </button>
    </div>
  {:else}
    <div class="tarjetas">
      {#each lista as t (t.id)}
        <button type="button" class="tarjeta" onclick={() => abrirTrabajo(t.id)}>
          <div class="trab-fila">
            <span class="mono">{t.publicado} · {t.sector}</span>
            <div class="badges">
              {#if t.estado === 'en_curso'}
                <span class="trab-chip v">En curso</span>
              {/if}
              <span class="trab-chip" class:v={t.encaje >= 85}>
                {t.encaje >= 85 ? `Encaja contigo ${t.encaje}%` : `Encaja ${t.encaje}%`}
              </span>
            </div>
          </div>
          <h3>{t.titulo}</h3>
          <p class="desc">{t.resumenCorto}</p>
          <div class="trab-meta">
            <span class="trab-chip">{t.requisitos} requisitos</span>
            {#if t.porAclarar > 0}
              <span class="trab-chip a">{t.porAclarar} por aclarar</span>
            {/if}
            <span class="trab-chip">{t.hitos.length} hitos</span>
            <span class="trab-chip">{formatoPresupuesto(t)}</span>
          </div>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .titulo { font-size: 20px; margin-top: 4px; }
  .filtros { display: flex; gap: 6px; flex-wrap: wrap; margin: 14px 0 18px; }
  .filtro {
    padding: 5px 12px;
    border-radius: 99px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 12.5px;
    font-weight: 500;
    border: 1px solid var(--line);
    transition: background-color 0.16s, color 0.16s;
  }
  .filtro:hover { background: var(--hover); color: var(--tx); }
  .filtro.activo {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    border-color: transparent;
    font-weight: 600;
  }
  .tarjetas { display: flex; flex-direction: column; gap: 10px; }
  .tarjeta {
    width: 100%;
    text-align: left;
    padding: 16px;
    border-radius: var(--r-md);
    background: var(--bloque-2);
    border: 1px solid var(--line);
    transition: border-color 0.18s, background-color 0.18s;
  }
  .tarjeta:hover { border-color: var(--line-2); background: var(--hover); }
  .tarjeta h3 { font-size: 15.5px; font-weight: 600; margin: 8px 0 4px; color: var(--tx); }
  .desc { color: var(--tx-2); font-size: 13.5px; margin: 0; }
  .badges { display: flex; gap: 6px; align-items: center; }
  .vacio {
    padding: 24px;
    border-radius: var(--r-md);
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
  }
  .vacio h3 { margin: 0; font-size: 16px; }
  .vacio p { margin: 0 0 6px; color: var(--tx-2); }
</style>
