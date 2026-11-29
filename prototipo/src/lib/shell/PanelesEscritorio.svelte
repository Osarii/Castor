<script lang="ts">
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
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
    <div class="panel-escritorio" class:panel-navegador={panel.id === 'navegador' || panel.id === 'terminal'}>
      {#if panel.id === 'automatizaciones'}
        {#await import('$lib/modulos/automatizaciones/Automatizaciones.svelte')}<p role="status">Abriendo automatizaciones…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las automatizaciones.</p>{/await}
      {:else if panel.id === 'terminal'}
        {#await import('$lib/modulos/terminal/TerminalPanel.svelte')}<p role="status">Abriendo terminales…</p>{:then modulo}<modulo.default visible={!panel.minimizada} />{:catch}<p role="alert">No se pudieron abrir las terminales.</p>{/await}
      {:else if panel.id === 'skills'}
        {#await import('$lib/modulos/skills/Skills.svelte')}<p role="status">Abriendo skills y plugins…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir la galería. Ciérrala y vuelve a intentarlo.</p>{/await}
      {:else if panel.id === 'inspector'}
        {#await import('$lib/modulos/inspector/PanelInspector.svelte')}<p role="status">Abriendo inspector…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el inspector.</p>{/await}
      {:else if panel.id === 'tablero'}
        {#if !panel.minimizada}
          {#await import('$lib/modulos/tablero/Tablero.svelte')}<p role="status">Abriendo tablero…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el tablero. Ciérralo y vuelve a intentarlo.</p>{/await}
        {/if}
      {:else if panel.id === 'navegador'}
        {#await import('./NavegadorInternet.svelte')}<p role="status">Abriendo navegador…</p>{:then modulo}<modulo.default visible={!panel.minimizada} />{:catch}<p role="alert">No se pudo abrir el navegador.</p>{/await}
      {:else if panel.id === 'ajustes'}
        {#await import('$lib/modulos/ajustes/Ajustes.svelte')}<p role="status">Abriendo ajustes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los ajustes.</p>{/await}
      {:else if panel.id === 'reuniones'}
        {#await import('$lib/modulos/reuniones/Reuniones.svelte')}<p role="status">Abriendo reuniones…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las reuniones.</p>{/await}
      {:else if panel.id === 'reportes'}
        {#if authFde.usuario?.esFde}{#await import('$lib/modulos/escucha/Escucha.svelte')}<p role="status">Abriendo reportes…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir los reportes.</p>{/await}{:else}<p role="status">{AVISO_CONSULTOR}</p>{/if}
      {:else if panel.id === 'trabajos'}
        {#if authFde.usuario?.esFde}{#await import('$lib/modulos/trabajos/Trabajos.svelte')}<p role="status">Abriendo trabajos…</p>{:then modulo}<modulo.default visible={!panel.minimizada} />{:catch}<p role="alert">No se pudieron abrir los trabajos.</p>{/await}{:else}<p role="status">{AVISO_CONSULTOR}</p>{/if}
      {:else if panel.id === 'concentracion'}
        {#await import('./Concentracion.svelte')}<p role="status">Abriendo concentración…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir concentración.</p>{/await}
      {:else if panel.id === 'actividad'}
        {#await import('./Actividad.svelte')}<p role="status">Abriendo actividad…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir la actividad.</p>{/await}
      {:else if panel.id === 'cuotas'}
        {#await import('$lib/modulos/cuotas/PanelCuotas.svelte')}<p role="status">Abriendo cuotas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las cuotas.</p>{/await}
      {:else if panel.id === 'consumo'}
        {#await import('$lib/modulos/ajustes/PanelConsumo.svelte')}<p role="status">Abriendo consumo…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir el consumo.</p>{/await}
      {:else if panel.id === 'notas'}
        {#await import('./Notas.svelte')}<p role="status">Abriendo notas…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudieron abrir las notas.</p>{/await}
      {:else}
        {#await import('$lib/modulos/quimera/Quimera.svelte')}<p role="status">Abriendo biblioteca…</p>{:then modulo}<modulo.default />{:catch}<p role="alert">No se pudo abrir la biblioteca.</p>{/await}
      {/if}
    </div>
  </VentanaEscritorio>
{/each}

<style>
  .panel-navegador { height:100%; min-height:0!important; padding:10px!important; overflow:hidden; }
  .panel-escritorio { padding:18px; min-height:100%; }
</style>
