<script lang="ts">
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';

  let { orbe }: { orbe: EstadoOrbe } = $props();
</script>

<div class="vacio-conversacion">
  <div class="figura-orbe">
    <Orbe estado={orbe} tamano={96} decorativo />
  </div>
  <h1 class="titulo-portada" tabindex="-1">¿En qué te ayudo con tus proyectos?</h1>
</div>

<style>
  .vacio-conversacion {
    display: grid;
    justify-items: center;
    gap: 18px;
    text-align: center;
    padding-block: clamp(8px, 3vh, 28px) clamp(10px, 2vh, 20px);
  }

  .figura-orbe {
    display: grid;
    place-items: center;
    inline-size: 96px;
    block-size: 96px;
  }

  .titulo-portada {
    margin: 0;
    max-width: 18ch;
    font: 700 clamp(38px, 6.4cqi, 66px)/1.02 var(--titulo);
    letter-spacing: -0.03em;
    text-wrap: balance;
    color: var(--hoy-titulo);
  }

  .titulo-portada:focus-visible {
    outline: 2px solid var(--hoy-titulo);
    outline-offset: 4px;
    border-radius: 6px;
  }

  @container (max-height: 620px) {
    .vacio-conversacion { gap: 12px; padding-block: 4px 10px; }
  }
</style>
