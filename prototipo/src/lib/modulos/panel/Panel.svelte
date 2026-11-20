<script lang="ts">
  import { onMount } from 'svelte';
  import { servicios } from '$lib/servicios';
  import { proyectos } from '$lib/estado';
  import type { Reunion } from '$lib/tipos';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import BloqueProxima from './BloqueProxima.svelte';
  import BloqueHoy from './BloqueHoy.svelte';
  import BloqueLlamada from './BloqueLlamada.svelte';
  import BloqueCastor from './BloqueCastor.svelte';
  import BloqueProyectos from './BloqueProyectos.svelte';

  let reuniones = $state<Reunion[]>([]);
  onMount(async () => { reuniones = await servicios.listarReuniones().catch(() => []); });

  // Fecha real del equipo, en español: «martes 17 de noviembre».
  const fecha = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long' }).formatToParts(new Date());
  const parte = (t: string) => fecha.find((x) => x.type === t)?.value ?? '';
  const dia = `${parte('weekday')} ${parte('day')}`.replace(/^./, (c) => c.toUpperCase());
  const resto = `de ${parte('month')}`;
  const nHoy = $derived(reuniones.filter((r) => r.cuando.startsWith('HOY')).length);
  const resumen = $derived(
    reuniones.length || proyectos.lista.length
      ? `${nHoy} ${nHoy === 1 ? 'sesión' : 'sesiones'} hoy · ${reuniones.length} en total · ${proyectos.lista.length} ${proyectos.lista.length === 1 ? 'proyecto' : 'proyectos'}.`
      : 'Todavía no hay sesiones ni proyectos. Cuando llegue una entrevista aparecerá aquí.'
  );
</script>

<div class="tablero">
  <h1>{dia} <span>{resto}</span></h1>
  <p class="sub">{resumen}</p>
  <div class="rejilla">
    <Propuesta />
    <BloqueProxima {reuniones} />
    <BloqueHoy {reuniones} />
    <BloqueLlamada {reuniones} />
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
