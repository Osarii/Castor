<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { alternarMovimiento } from '$lib/ui/movimiento';
  import { etiquetaPildoraBajar, textoBajarAlFinal } from './partesModelo';

  let {
    visible,
    sinLeer = 0,
    alBajar,
  }: {
    visible: boolean;
    sinLeer?: number;
    alBajar: () => void;
  } = $props();

  const transicionPildora = { vars: { opacidad: 0, y: 4 }, dur: 0.14, durSalida: 0.11, fundirReducido: true };
  const etiquetaAccesible = $derived(textoBajarAlFinal(sinLeer));
  const textoVisible = $derived(etiquetaPildoraBajar(sinLeer));
</script>

{#if visible}
  <div class="contenedor-bajar" transition:alternarMovimiento={transicionPildora}>
    <button
      class="control-vista pildora-bajar"
      type="button"
      aria-label={etiquetaAccesible}
      onclick={alBajar}
    >
      <Icono nombre="bajar" tamano={14} />
      <span class="etiqueta-bajar">{textoVisible}</span>
    </button>
  </div>
{/if}

<style>
  .contenedor-bajar {
    position: absolute;
    inset-inline: 0;
    inset-block-end: 12px;
    z-index: 2;
    display: flex;
    justify-content: center;
    pointer-events: none;
  }

  .pildora-bajar {
    pointer-events: auto;
    border-radius: 999px;
    padding: 6px 14px;
    border: 0 !important;
    background: var(--hoy-suave) !important;
    color: var(--hoy-titulo) !important;
    font-size: 13px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .pildora-bajar:hover {
    background: var(--hoy-suave-hover) !important;
  }

  .pildora-bajar:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 2px;
  }

  .etiqueta-bajar {
    white-space: nowrap;
  }
</style>
