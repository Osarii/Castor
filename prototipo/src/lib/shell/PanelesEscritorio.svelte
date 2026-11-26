<script lang="ts">
  import NavegadorInternet from './NavegadorInternet.svelte';
  import Ajustes from '$lib/modulos/ajustes/Ajustes.svelte';
  import Reuniones from '$lib/modulos/reuniones/Reuniones.svelte';
  import Escucha from '$lib/modulos/escucha/Escucha.svelte';
  import Biblioteca from '$lib/modulos/castor/Castor.svelte';
  import Trabajos from '$lib/modulos/trabajos/Trabajos.svelte';
  import Concentracion from './Concentracion.svelte';
  import { nav } from '$lib/estado';
  import { untrack } from 'svelte';
  import { aplicaciones, escritorio, cerrarPanel } from './escritorio.svelte';
  import VentanaEscritorio from './VentanaEscritorio.svelte';
  import type { Limites } from './ventanasModelo';
  let { area }: { area: Limites } = $props();
  // Una sola instancia de cada vista evita duplicar formularios e identificadores.
  $effect(() => {
    const actual = nav.proyecto ? null : nav.seccion === 'ajustes' ? 'ajustes' : nav.seccion === 'biblioteca' ? 'biblioteca' : nav.seccion === 'entradas' ? nav.entrada : null;
    untrack(() => { if (actual && escritorio.paneles.some(p => p.id === actual)) cerrarPanel(actual); });
  });
</script>

{#each escritorio.paneles as panel, i (panel.id)}
  {@const app = aplicaciones.find(a => a.id === panel.id)!}
  <VentanaEscritorio id={panel.id} titulo={app.nombre} icono={app.icono} {area} indice={i + 1} minimizada={panel.minimizada} alCerrar={() => cerrarPanel(panel.id)}>
    <div class="panel-escritorio" class:panel-navegador={panel.id === 'navegador'}>
      {#if panel.id === 'navegador'}<NavegadorInternet />
      {:else if panel.id === 'ajustes'}<Ajustes />
      {:else if panel.id === 'reuniones'}<Reuniones />
      {:else if panel.id === 'reportes'}<Escucha />
      {:else if panel.id === 'trabajos'}<Trabajos />
      {:else if panel.id === 'concentracion'}<Concentracion />
      {:else}<Biblioteca />{/if}
    </div>
  </VentanaEscritorio>
{/each}

<style>
  .panel-navegador { height:100%; min-height:0!important; padding:10px!important; overflow:hidden; }
  .panel-escritorio { padding:18px; min-height:100%; }
</style>
