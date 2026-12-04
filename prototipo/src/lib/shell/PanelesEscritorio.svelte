<script lang="ts">
  import { authFde, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
  import { nav } from '$lib/estado';
  import { cargadoresPaneles, mensajesPaneles } from '$lib/modulos/registro';
  import { untrack, type Component } from 'svelte';
  import { datosPanel, escritorio, cerrarPanel } from './escritorio.svelte';
  import VentanaEscritorio from './VentanaEscritorio.svelte';
  import PanelDiferido from './PanelDiferido.svelte';
  import { esTerminal } from '$lib/modulos/terminal/modelo';
  import type { Limites } from './ventanasModelo';
  let { area }: { area: Limites } = $props();

  type CargadorPanel = () => Promise<{ default: Component<{ visible?: boolean; id?: string }> }>;
  type PanelAdicional = {
    cargar: CargadorPanel;
    mensajes: readonly [string, string];
    soloFde?: boolean;
    soloVisible?: boolean;
  };

  const panelesAdicionales: Record<string, PanelAdicional> = {
    tablero: {
      cargar: (() => import('$lib/modulos/tablero/Tablero.svelte')) as CargadorPanel,
      mensajes: ['Abriendo tablero…', 'No se pudo abrir el tablero. Ciérralo y vuelve a intentarlo.'],
      soloVisible: true,
    },
    navegador: {
      cargar: (() => import('$lib/modulos/internet/Navegador.svelte')) as CargadorPanel,
      mensajes: ['Abriendo navegador…', 'No se pudo abrir el navegador.'],
    },
    ajustes: {
      cargar: (() => import('$lib/modulos/ajustes/Ajustes.svelte')) as CargadorPanel,
      mensajes: ['Abriendo ajustes…', 'No se pudieron abrir los ajustes.'],
    },
    reuniones: {
      cargar: (() => import('$lib/modulos/reuniones/Reuniones.svelte')) as CargadorPanel,
      mensajes: ['Abriendo reuniones…', 'No se pudieron abrir las reuniones.'],
    },
    reportes: {
      cargar: (() => import('$lib/modulos/escucha/Escucha.svelte')) as CargadorPanel,
      mensajes: ['Abriendo reportes…', 'No se pudieron abrir los reportes.'],
      soloFde: true,
    },
    trabajos: {
      cargar: (() => import('$lib/modulos/trabajos/Trabajos.svelte')) as CargadorPanel,
      mensajes: ['Abriendo trabajos…', 'No se pudieron abrir los trabajos.'],
      soloFde: true,
    },
    concentracion: {
      cargar: (() => import('./Concentracion.svelte')) as CargadorPanel,
      mensajes: ['Abriendo concentración…', 'No se pudo abrir concentración.'],
    },
    actividad: {
      cargar: (() => import('./Actividad.svelte')) as CargadorPanel,
      mensajes: ['Abriendo actividad…', 'No se pudo abrir la actividad.'],
    },
    consumo: {
      cargar: (() => import('$lib/modulos/ajustes/PanelConsumo.svelte')) as CargadorPanel,
      mensajes: ['Abriendo consumo…', 'No se pudo abrir el consumo.'],
    },
    biblioteca: {
      cargar: (() => import('$lib/modulos/quimera/Quimera.svelte')) as CargadorPanel,
      mensajes: ['Abriendo biblioteca…', 'No se pudo abrir la biblioteca.'],
    },
  };

  // Una sola instancia de cada vista evita duplicar formularios e identificadores.
  $effect(() => {
    const actual = nav.proyecto ? null : nav.seccion === 'ajustes' ? 'ajustes' : nav.seccion === 'biblioteca' ? 'biblioteca' : nav.seccion === 'entradas' ? nav.entrada : null;
    untrack(() => { if (actual && escritorio.paneles.some(p => p.id === actual)) cerrarPanel(actual); });
  });
</script>

{#each escritorio.paneles as panel (panel.id)}
  {@const app = datosPanel(panel.id)}
  <VentanaEscritorio id={panel.id} titulo={app.nombre} icono={app.icono} {area} minimizada={panel.minimizada} alCerrar={() => cerrarPanel(panel.id)}>
    <div class="panel-escritorio" class:panel-navegador={panel.id === 'navegador'} class:panel-pagina={panel.id === 'cerebro' || panel.id === 'biblioteca' || esTerminal(panel.id)}>
      {#if esTerminal(panel.id) || panel.id in cargadoresPaneles}
        {@const id = (esTerminal(panel.id) ? 'terminal' : panel.id) as keyof typeof cargadoresPaneles}
        {@const cargar = cargadoresPaneles[id] as CargadorPanel}
        <PanelDiferido {cargar} mensajes={mensajesPaneles[id]} visible={!panel.minimizada} id={panel.id} />
      {:else}
        {@const extra = panelesAdicionales[panel.id] ?? panelesAdicionales.biblioteca}
        {#if extra.soloFde && !authFde.usuario?.esFde}
          <p role="status">{AVISO_CONSULTOR}</p>
        {:else if !extra.soloVisible || !panel.minimizada}
          <PanelDiferido cargar={extra.cargar} mensajes={extra.mensajes} visible={!panel.minimizada} id={panel.id} />
        {/if}
      {/if}
    </div>
  </VentanaEscritorio>
{/each}

<style>
  .panel-navegador { height:100%; min-height:0!important; padding:10px!important; overflow:hidden; }
  .panel-escritorio { padding:18px; min-height:100%; }
  .panel-pagina { padding:0; height:100%; min-height:0; }
</style>
