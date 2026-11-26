<script lang="ts">
  import { onMount } from 'svelte';
  import { proyectos, reuniones, cargarReuniones } from '$lib/estado';
  import Propuesta from '$lib/modulos/propuesta/Propuesta.svelte';
  import BloqueProxima from './BloqueProxima.svelte';
  import BloqueHoy from './BloqueHoy.svelte';
  import BloqueLlamada from './BloqueLlamada.svelte';
  import BloqueCastor from './BloqueCastor.svelte';
  import BloqueProyectos from './BloqueProyectos.svelte';

  onMount(async () => {
    if (!reuniones.cargado) {
      await cargarReuniones();
    }
  });

  // Fecha real del equipo, en español: «martes 17 de noviembre».
  const fecha = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long' }).formatToParts(new Date());
  const parte = (t: string) => fecha.find((x) => x.type === t)?.value ?? '';
  const dia = `${parte('weekday')} ${parte('day')}`.replace(/^./, (c) => c.toUpperCase());
  const resto = `de ${parte('month')}`;
  const nHoy = $derived(reuniones.lista.filter((r) => r.cuando.startsWith('HOY')).length);
  const hayErrorServidor = $derived(Boolean(proyectos.error || reuniones.error));
  const resumen = $derived(
    hayErrorServidor
      ? 'No se pudo conectar con el servidor de Quimera. Revisa el aviso en la barra lateral.'
      : reuniones.lista.length || proyectos.lista.length
        ? `${nHoy} ${nHoy === 1 ? 'sesión' : 'sesiones'} hoy · ${reuniones.lista.length} en total · ${proyectos.lista.length} ${proyectos.lista.length === 1 ? 'proyecto' : 'proyectos'}.`
        : 'Todavía no hay sesiones ni proyectos. Cuando llegue una entrevista aparecerá aquí.'
  );
</script>

<div class="tablero">
  <h1>{dia} <span>{resto}</span></h1>
  <p class="sub" class:error={hayErrorServidor}>{resumen}</p>
  <div class="rejilla">
    <Propuesta />
    <BloqueProxima reuniones={reuniones.lista} />
    <BloqueHoy reuniones={reuniones.lista} />
    <BloqueLlamada reuniones={reuniones.lista} />
    <BloqueCastor />
    <BloqueProyectos />
  </div>
</div>

<style>
  .rejilla { display: grid; grid-template-columns: repeat(12, minmax(0, 1fr)); gap: 12px; margin-top: 28px; }
  .tablero { container-type: inline-size; }
  .sub.error { color: #d9776f; }
  /* Ventana estrecha: los bloques pares pasan a ocupar todo el ancho */
  @container (max-width: 1060px) {
    .rejilla > :global(.blq) { grid-column: span 12; }
  }
</style>
