<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import {
    cargarAvisos, cargarDispositivos, cargarTrabajos, detenerMonitorConexion, detenerRealtimeAvisos, estaEnLinea,
    iniciarMonitorConexion, iniciarRealtimeAvisos, irVistaTrabajos, reintentarConexion, reportarEstadoRealtime,
    trabajos, trabajoSeleccionado,
  } from '$lib/estado';
  import { actualizarDispositivosVinculados, authFde } from '$lib/estado/authEscritorio.svelte';
  import { servicioIphone, type TelefonoVinculado } from '$lib/servicios/iphone';
  import { enTauri } from '$lib/util/tauri';
  import BandejaAvisos from './BandejaAvisos.svelte';
  import BannerAviso from './BannerAviso.svelte';
  import DetalleTrabajo from './DetalleTrabajo.svelte';
  import DispositivosFde from './DispositivosFde.svelte';
  import InicioFde from './InicioFde.svelte';
  import PerfilFde from './PerfilFde.svelte';
  import PrivacidadFde from './PrivacidadFde.svelte';
  import TableroTrabajos from './TableroTrabajos.svelte';
  import VincularIphone from './VincularIphone.svelte';

  // Mantiene la conexión y los datos; cada pantalla de Teléfono solo los muestra.
  let { visible = true }: { visible?: boolean } = $props();
  const enLinea = $derived(estaEnLinea());
  const trabajo = $derived(trabajoSeleccionado());
  let montado = $state(false);
  let cargando = $state(true);
  let cargandoEquipos = $state(false);
  let errorMoviles = $state('');
  let iphones = $state.raw<TelefonoVinculado[]>([]);
  let raiz = $state<HTMLElement>();
  const ocupado = $derived(cargando || cargandoEquipos);

  async function leerEquipos() {
    if (cargandoEquipos) return;
    cargandoEquipos = true;
    errorMoviles = '';
    try {
      await Promise.all([
        enTauri() ? cargarDispositivos() : undefined,
        actualizarDispositivosVinculados(),
        enTauri() ? servicioIphone.estado().then(e => { iphones = e.telefonos; }) : undefined,
      ]);
    } catch (err) {
      errorMoviles = err instanceof Error ? err.message : 'No se pudieron leer los teléfonos vinculados.';
    } finally { cargandoEquipos = false; }
  }

  async function actualizarTrabajos() {
    cargando = true;
    try { await Promise.all([cargarTrabajos(), cargarAvisos()]); }
    finally { cargando = false; }
  }

  async function reintentar() {
    if (enLinea) await Promise.all([actualizarTrabajos(), leerEquipos()]);
    else await reintentarConexion(async () => {
      await Promise.all([actualizarTrabajos(), leerEquipos()]);
      await iniciarRealtimeAvisos(reportarEstadoRealtime);
    });
  }

  onMount(() => {
    montado = true;
    iniciarMonitorConexion();
    void actualizarTrabajos();
    void leerEquipos();
  });

  $effect(() => {
    if (!montado) return;
    if (visible) void iniciarRealtimeAvisos(reportarEstadoRealtime);
    else detenerRealtimeAvisos();
  });

  onDestroy(() => {
    detenerMonitorConexion();
    detenerRealtimeAvisos();
  });

  /** Al volver, el foco queda en el trabajo que estaba abierto. */
  async function volverALista() {
    const id = trabajo?.id;
    irVistaTrabajos('tablero');
    await tick();
    (raiz?.querySelector<HTMLElement>(`[data-trabajo-fila="${CSS.escape(id ?? '')}"]`) ?? raiz?.querySelector<HTMLElement>('[data-buscar-trabajo]'))?.focus();
  }

  function tecla(e: KeyboardEvent) {
    if (visible && e.key === 'Escape' && trabajos.vista === 'detalle' && !e.defaultPrevented && raiz?.contains(e.target as Node)
      && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement)) {
      e.preventDefault();
      void volverALista();
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<div class="telefono" bind:this={raiz}>
  <BannerAviso />
  {#key trabajos.vista}
    {#if trabajos.vista === 'inicio'}<InicioFde {enLinea} {cargando} {cargandoEquipos} {errorMoviles} {iphones} {reintentar} />
    {:else if trabajos.vista === 'detalle' && trabajo}{#key trabajo.id}<DetalleTrabajo alVolver={volverALista} />{/key}
    {:else if trabajos.vista === 'tablero' || trabajos.vista === 'detalle'}<TableroTrabajos {cargando} {enLinea} {reintentar} />
    {:else if trabajos.vista === 'dispositivos'}<DispositivosFde cargando={ocupado} error={errorMoviles} {iphones} {reintentar} />
    {:else if trabajos.vista === 'avisos'}<BandejaAvisos {cargando} alActualizar={reintentar} />
    {:else if trabajos.vista === 'vincular'}<VincularIphone {visible} />
    {:else if trabajos.vista === 'privacidad'}<PrivacidadFde telefonos={iphones.length + authFde.dispositivosReales.length} />
    {:else}<PerfilFde {cargando} alReintentar={reintentar} />{/if}
  {/key}
</div>

<style>
  .telefono { min-width:0; }
</style>
