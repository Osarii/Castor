<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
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
        class="control-vista chip-portada"
        data-fila
        data-buscar-vista={chip.tipo === 'accion' && chip.accion === 'buscar' ? '' : undefined}
        disabled={chip.tipo === 'sugerencia' ? deshabilitarSugerencias : deshabilitarAcciones}
        onclick={() => activar(chip)}
      >
        <Icono nombre={chip.icono} tamano={14} />{chip.texto}
      </button>
    {/each}
  </nav>
{/if}

<p class="nota-privacidad">{NOTA_PRIVACIDAD}</p>

<style>
  .sugerencias {
    display: flex;
    flex-wrap: nowrap;
    align-items: center;
    gap: 6px;
    overflow-x: auto;
    overscroll-behavior-x: contain;
    padding-block: 10px 4px;
    scrollbar-width: thin;
  }

  .chip-portada {
    flex: none;
    border-radius: 999px;
    white-space: nowrap;
    font-size: var(--f-sec);
  }

  .nota-privacidad {
    margin: 6px 0 0;
    text-align: center;
    font-size: var(--f-etiqueta);
    line-height: 1.4;
    color: var(--txt3);
  }
</style>
