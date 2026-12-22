<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { rebotarConfirmacion } from '$lib/ui/movimiento';

  let {
    texto,
    fija = false,
    alReintentar,
    deshabilitarReintentar = false,
  }: {
    texto: string;
    fija?: boolean;
    alReintentar?: () => void;
    deshabilitarReintentar?: boolean;
  } = $props();

  let copiado = $state(false);
  let iconoCheck = $state<HTMLSpanElement>();
  let temporizador: number | undefined;

  async function copiar() {
    if (!texto) return;
    try {
      await navigator.clipboard.writeText(texto);
      copiado = true;
      window.clearTimeout(temporizador);
      await tick();
      if (iconoCheck) rebotarConfirmacion(iconoCheck);
      temporizador = window.setTimeout(() => { copiado = false; }, 1500);
    } catch {
      /* El portapapeles puede no estar disponible en entornos sin foco. */
    }
  }

  onDestroy(() => {
    window.clearTimeout(temporizador);
  });
</script>

<div class="acciones-mensaje" class:fija role="toolbar" aria-label="Acciones del mensaje">
  <button
    class="control-vista fantasma icono-vista accion-hilo"
    type="button"
    aria-label={copiado ? 'Copiado' : 'Copiar respuesta'}
    title={copiado ? 'Copiado' : 'Copiar'}
    onclick={copiar}
  >
    {#if copiado}
      <span class="icono-confirmado" bind:this={iconoCheck}>
        <Icono nombre="check" tamano={14} />
      </span>
    {:else}
      <Icono nombre="copiar" tamano={14} />
    {/if}
  </button>
  {#if copiado}
    <span class="aviso-copiado" role="status">Copiado</span>
  {/if}
  {#if alReintentar}
    <button
      class="control-vista fantasma icono-vista accion-hilo"
      type="button"
      aria-label="Reintentar respuesta"
      title="Reintentar"
      disabled={deshabilitarReintentar}
      onclick={alReintentar}
    >
      <Icono nombre="reintentar" tamano={14} />
    </button>
  {/if}
</div>

<style>
  .acciones-mensaje {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    min-height: 28px;
    margin-inline-start: -6px;
    opacity: 0;
  }

  .acciones-mensaje.fija {
    opacity: 1;
  }

  :global(.mensaje-hilo:hover) .acciones-mensaje,
  :global(.mensaje-hilo:focus-within) .acciones-mensaje {
    opacity: 1;
  }

  @media (pointer: coarse) {
    .acciones-mensaje {
      opacity: 1;
    }
  }

  .accion-hilo {
    border: 0 !important;
    background: transparent !important;
    color: var(--txt3);
    border-radius: 999px;
  }

  .accion-hilo:hover:not(:disabled) {
    background: var(--hoy-suave-hover) !important;
    color: var(--hoy-titulo);
  }

  .accion-hilo:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .icono-confirmado {
    display: grid;
    place-items: center;
    color: var(--ok);
  }

  .aviso-copiado {
    font-size: var(--f-etiqueta);
    color: var(--ok);
    -webkit-user-select: none;
    user-select: none;
  }
</style>
