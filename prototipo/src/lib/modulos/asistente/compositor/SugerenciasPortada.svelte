<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { plegable } from '$lib/ui/transicion';
  import {
    NOTA_PRIVACIDAD,
    chipsPortada,
    type ChipPortada,
    type SugerenciaReal,
  } from './compositorModelo';

  let {
    sugerencias,
    hayProyectos = false,
    deshabilitarSugerencias = false,
    deshabilitarAcciones = false,
    alElegirSugerencia,
    alBuscar,
    alResumir,
    alPreparar,
  }: {
    sugerencias: readonly SugerenciaReal[];
    hayProyectos?: boolean;
    deshabilitarSugerencias?: boolean;
    deshabilitarAcciones?: boolean;
    alElegirSugerencia: (sugerencia: SugerenciaReal) => void;
    alBuscar: () => void;
    alResumir: () => void;
    alPreparar: () => void;
  } = $props();

  const chips = $derived(chipsPortada(sugerencias, hayProyectos));

  function activar(chip: ChipPortada) {
    if (chip.tipo === 'sugerencia') {
      alElegirSugerencia({ texto: chip.texto, proyecto: chip.proyecto });
      return;
    }
    if (chip.accion === 'buscar') alBuscar();
    else if (chip.accion === 'resumir') alResumir();
    else alPreparar();
  }
</script>

{#if chips.length}
  <nav class="sugerencias" aria-label="Sugerencias de tus proyectos y tareas" use:navegarFilas>
    {#each chips as chip (chip.tipo === 'accion' ? chip.accion : chip.texto)}
      <button
        type="button"
        class="chip-portada"
        data-fila
        data-buscar-vista={chip.tipo === 'accion' && chip.accion === 'buscar' ? '' : undefined}
        disabled={chip.tipo === 'sugerencia' ? deshabilitarSugerencias : deshabilitarAcciones}
        onclick={() => activar(chip)}
      >
        <Icono nombre={chip.icono} tamano={14} /><span>{chip.texto}</span>
      </button>
    {/each}
  </nav>
{/if}

<details class="privacidad" use:plegable>
  <summary>Qué se envía a la IA al preguntar</summary>
  <p class="nota-privacidad">{NOTA_PRIVACIDAD}</p>
</details>

<style>
  .sugerencias {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 8px;
    padding-block: 16px 8px;
  }

  .chip-portada {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    min-height: 36px;
    padding: 7px 14px;
    border: 0;
    border-radius: 999px;
    background: var(--hoy-suave) !important;
    color: var(--txt) !important;
    font: 500 14px/1.3 var(--sans);
    text-align: start;
    cursor: pointer;
    overflow-wrap: anywhere;
  }

  .chip-portada:hover:not(:disabled) {
    background: var(--hoy-suave-hover) !important;
  }

  .chip-portada:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .chip-portada:disabled {
    opacity: 0.55;
    cursor: default;
  }

  .privacidad {
    margin: 10px auto 0;
    max-width: 56ch;
    text-align: center;
    color: var(--txt3);
    font-size: 12.5px;
    line-height: 1.45;
  }

  .privacidad summary {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    list-style: none;
    color: var(--txt3);
    padding: 2px 6px;
    border-radius: 6px;
  }

  .privacidad summary::-webkit-details-marker {
    display: none;
  }

  .privacidad summary:hover {
    color: var(--txt2);
  }

  .privacidad summary:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .privacidad summary::after {
    content: '▾';
    font-size: 10px;
    opacity: 0.7;
  }

  .privacidad[open] summary::after {
    content: '▴';
  }

  .nota-privacidad {
    margin: 6px 0 0;
    text-align: center;
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--txt2);
  }
</style>
