<script lang="ts">
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';

  let { orbe }: { orbe: EstadoOrbe } = $props();
</script>

<div class="vacio-conversacion">
  <Orbe estado={orbe} tamano={48} decorativo />
  <h3>¿En qué te ayudo con tus proyectos?</h3>
</div>

<style>
  .vacio-conversacion {
    display: grid;
    justify-items: center;
    gap: 10px;
    text-align: center;
    padding-block: 12px 6px;
  }

  .vacio-conversacion h3 {
    margin: 0;
    font-size: var(--f-vista);
    font-weight: 600;
    color: var(--txt);
  }
</style>
