<script lang="ts">
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import { getContext, onMount } from 'svelte';
  import { cargarProyectos, cargarTareas, proyectos, tareasUI } from '$lib/estado';
  import { irSeccion } from '$lib/estado/navegacion.svelte';
  import { enTauri } from '$lib/util/tauri';
  import Icono from '$lib/ui/Icono.svelte';
  import Tablero from './Tablero.svelte';

  const crear = getContext<((evento: MouseEvent) => void) | undefined>('quimera:crear-proyecto');
  let actualizando = $state(false);
  const disponible = enTauri();

  onMount(() => {
    if (disponible && !proyectos.cargado && !proyectos.cargando) void cargarProyectos();
    if (disponible && !tareasUI.cargado && !tareasUI.cargando) void cargarTareas();
  });
  async function actualizar() {
    if (actualizando) return;
    actualizando = true;
    try { await cargarProyectos(); await cargarTareas(true); }
    finally { actualizando = false; }
  }
</script>

<section class="panel-aplicacion vista-escritorio" aria-label="Fases por proyecto">
  <PaginaHerramienta titulo="Fases por proyecto" soloBarra>
    {#snippet controles()}
    <button class="control-vista" onclick={() => irSeccion('consumo')}>Ver consumo</button>
    <button class="control-vista" disabled={!disponible || actualizando || proyectos.cargando || tareasUI.cargando} onclick={actualizar}>
      <Icono nombre="girando" />{proyectos.error || tareasUI.error ? 'Reintentar' : 'Actualizar'}
    </button>
    {/snippet}
  </PaginaHerramienta>
  <Tablero reintentar={actualizar} {crear} />
</section>
