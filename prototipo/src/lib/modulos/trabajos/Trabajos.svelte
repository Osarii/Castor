<script lang="ts">
  import { onMount } from 'svelte';
  import { cargarTrabajos, irVistaTrabajos, trabajos, type VistaTrabajos } from '$lib/estado';
  import './trabajos.css';
  import TableroTrabajos from './TableroTrabajos.svelte';
  import DetalleTrabajo from './DetalleTrabajo.svelte';
  import PerfilFde from './PerfilFde.svelte';
  import NuevoTrabajoAudio from './NuevoTrabajoAudio.svelte';
  import ChatHitos from './ChatHitos.svelte';
  import AprobarHito from './AprobarHito.svelte';
  import CalificarCierre from './CalificarCierre.svelte';
  import EstadosTrabajo from './EstadosTrabajo.svelte';

  const pestanas: { id: VistaTrabajos; etiqueta: string }[] = [
    { id: 'tablero', etiqueta: 'Tablero' },
    { id: 'detalle', etiqueta: 'Detalle' },
    { id: 'perfil', etiqueta: 'Perfil FDE' },
    { id: 'audio', etiqueta: 'Nuevo audio' },
    { id: 'chat', etiqueta: 'Chat e hitos' },
    { id: 'aprobar', etiqueta: 'Aprobar hito' },
    { id: 'calificar', etiqueta: 'Calificar' },
    { id: 'estados', etiqueta: 'Vacíos y errores' },
  ];

  let botones: (HTMLButtonElement | undefined)[] = [];

  onMount(() => {
    if (!trabajos.cargado) cargarTrabajos();
  });

  function teclado(idx: number, e: KeyboardEvent) {
    let sig: number | null = null;
    if (e.key === 'ArrowRight') sig = (idx + 1) % pestanas.length;
    else if (e.key === 'ArrowLeft') sig = (idx - 1 + pestanas.length) % pestanas.length;
    else if (e.key === 'Home') sig = 0;
    else if (e.key === 'End') sig = pestanas.length - 1;
    if (sig !== null) {
      e.preventDefault();
      irVistaTrabajos(pestanas[sig].id);
      botones[sig]?.focus();
    }
  }
</script>

<div class="tablero trab-wrap">
  <h1>Castor <span>Trabajos</span></h1>
  <p class="sub">Mercado de consultoría con datos de ejemplo: del audio del empresario al cierre con puntuación.</p>

  <div class="subnav" role="tablist" aria-label="Vistas de Castor Trabajos">
    {#each pestanas as p, idx (p.id)}
      <button
        type="button"
        role="tab"
        id={`tab-trab-${p.id}`}
        aria-selected={trabajos.vista === p.id}
        tabindex={trabajos.vista === p.id ? 0 : -1}
        bind:this={botones[idx]}
        onclick={() => irVistaTrabajos(p.id)}
        onkeydown={(e) => teclado(idx, e)}
      >
        {p.etiqueta}
      </button>
    {/each}
  </div>

  {#if trabajos.error}
    <div class="trab-aviso warn" role="alert">{trabajos.error}</div>
  {/if}

  <div class="panel-vista" role="tabpanel" aria-labelledby={`tab-trab-${trabajos.vista}`}>
    {#if trabajos.vista === 'tablero'}
      <TableroTrabajos />
    {:else if trabajos.vista === 'detalle'}
      <DetalleTrabajo />
    {:else if trabajos.vista === 'perfil'}
      <PerfilFde />
    {:else if trabajos.vista === 'audio'}
      <NuevoTrabajoAudio />
    {:else if trabajos.vista === 'chat'}
      <ChatHitos />
    {:else if trabajos.vista === 'aprobar'}
      <AprobarHito />
    {:else if trabajos.vista === 'calificar'}
      <CalificarCierre />
    {:else}
      <EstadosTrabajo />
    {/if}
  </div>
</div>

<style>
  .subnav {
    display: flex;
    gap: 6px;
    margin: 22px 0 18px;
    overflow-x: auto;
    padding-bottom: 4px;
    scrollbar-width: none;
  }
  .subnav::-webkit-scrollbar { display: none; }
  .subnav [role='tab'] {
    position: relative;
    flex: none;
    height: 34px;
    padding: 0 13px;
    border-radius: 10px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 13px;
    font-weight: 500;
    border: 1px solid var(--line);
    transition: background-color 0.16s, color 0.16s;
  }
  .subnav [role='tab']:hover { background: var(--hover); color: var(--tx); }
  .subnav [role='tab'][aria-selected='true'] {
    background: var(--destacado);
    color: var(--destacado-tx);
    border-color: transparent;
  }
  .subnav [role='tab'][aria-selected='true']::after {
    content: '';
    position: absolute;
    inset: auto 10px 3px;
    border-block-end: 2px solid var(--lima);
    border-radius: 2px;
  }
  .panel-vista { animation: entra 0.18s var(--e-out); }
</style>
