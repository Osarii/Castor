<script lang="ts">
  import { onMount } from 'svelte';
  import { servicios } from '$lib/servicios';
  import type { Reunion } from '$lib/tipos';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import BloqueProxima from './BloqueProxima.svelte';
  import BloqueHoy from './BloqueHoy.svelte';
  import BloqueLlamada from './BloqueLlamada.svelte';
  import BloqueCastor from './BloqueCastor.svelte';
  import BloqueProyectos from './BloqueProyectos.svelte';

  let reuniones = $state<Reunion[]>([]);
  onMount(async () => { reuniones = await servicios.listarReuniones(); });
</script>

<div class="tablero">
  <h1>Martes 17 <span>de noviembre</span></h1>
  <p class="sub">Una transcripción nueva lista para convertirse en proyecto, 3 reuniones y un piloto listo para lanzar.</p>
  <div class="rejilla">
    <Propuesta />
    <BloqueProxima />
    <BloqueHoy {reuniones} />
    <BloqueLlamada />
    <BloqueCastor />
    <BloqueProyectos />
  </div>
</div>

<style>
  .rejilla { display: grid; grid-template-columns: repeat(12, minmax(0, 1fr)); gap: 12px; margin-top: 28px; }
  .tablero { container-type: inline-size; }
  /* Ventana estrecha: los bloques pares pasan a ocupar todo el ancho */
  @container (max-width: 1060px) {
    .rejilla > :global(.blq) { grid-column: span 12; }
  }
</style>
