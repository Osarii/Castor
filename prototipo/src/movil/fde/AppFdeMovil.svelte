<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import {
    detenerMonitorConexion,
    estaEnLinea,
    iniciarMonitorConexion,
    reintentarConexion,
  } from '$lib/estado/conexion.svelte';
  import BannerAvisoReal from '../componentes/BannerAvisoReal.svelte';
  import BarraInferior, { type DestinoBarra } from '../componentes/BarraInferior.svelte';
  import {
    abrirTrabajoFde,
    cargarDatosFde,
    cerrarBannerFde,
    detenerRealtimeFde,
    fde,
    resolverAvisoFde,
  } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';
  import AvisosFdeMovil from './AvisosFdeMovil.svelte';
  import ComputadorasFdeMovil from './ComputadorasFdeMovil.svelte';
  import DetalleFdeMovil from './DetalleFdeMovil.svelte';
  import HojaNuevoFde from './HojaNuevoFde.svelte';
  import InicioFdeMovil from './InicioFdeMovil.svelte';
  import TrabajosFdeMovil from './TrabajosFdeMovil.svelte';
  import YoFdeMovil from './YoFdeMovil.svelte';

  type TabFde = 'inicio' | 'compus' | 'trabajos' | 'avisos' | 'yo';
  let tab = $state<TabFde>('inicio');
  let enDetalle = $state(false);

  const pendientes = $derived(fde.avisos.filter((a) => !a.resuelto).length);
  const enLinea = $derived(estaEnLinea());

  async function reintentar() {
    await reintentarConexion(async () => {
      if (sesion.perfil?.id) await cargarDatosFde(sesion.perfil.id);
    });
  }

  const DESTINOS: DestinoBarra[] = $derived([
    { id: 'inicio', etiqueta: 'Inicio', icono: 'panel' },
    { id: 'compus', etiqueta: 'Dispositivos', icono: 'portatil' },
    { id: 'avisos', etiqueta: 'Bandeja', icono: 'chat', insignia: pendientes },
    { id: 'trabajos', etiqueta: 'Trabajos', icono: 'maletin' },
  ]);

  function irTab(dest: TabFde) {
    if (tab === dest && !enDetalle) return;
    tab = dest;
    enDetalle = false;
    history.pushState({ castorMovil: true, tab: dest, detalle: false }, '');
  }

  function abrirHoja() {
    if (!enLinea || fde.hojaNuevoAbierta) return;
    fde.hojaNuevoAbierta = true;
    history.pushState({ castorMovil: true, tab, detalle: enDetalle, hoja: true }, '');
  }

  async function abrirDetalle(id: string) {
    await abrirTrabajoFde(id);
    tab = 'trabajos';
    enDetalle = true;
    history.pushState({ castorMovil: true, tab: 'trabajos', detalle: true }, '');
  }

  $effect(() => {
    if (!fde.hojaNuevoAbierta && history.state?.castorMovil && history.state.hoja) history.back();
  });

  onMount(() => {
    const alVolver = (e: PopStateEvent) => {
      fde.hojaNuevoAbierta = false;
      tab = e.state?.castorMovil ? e.state.tab : 'inicio';
      enDetalle = e.state?.castorMovil ? Boolean(e.state.detalle) : false;
    };
    window.addEventListener('popstate', alVolver);
    iniciarMonitorConexion();
    if (sesion.perfil?.id) void cargarDatosFde(sesion.perfil.id);
    return () => window.removeEventListener('popstate', alVolver);
  });

  onDestroy(() => {
    detenerRealtimeFde();
    detenerMonitorConexion();
  });
</script>

<main class="movil-cuerpo">
  <div class="barra-conexion" class:off={!enLinea} role="status">
    <div class="con-txt">
      <i class="punto" class:vivo={enLinea}></i>
      {#if enLinea}
        <span>En línea</span>
      {:else}
        <span>Sin conexión · solo lectura</span>
      {/if}
    </div>
    {#if !enLinea}
      <button type="button" class="con-btn reco" onclick={() => void reintentar()}>
        Reintentar
      </button>
    {/if}
  </div>

  <BannerAvisoReal
    aviso={fde.bannerAviso}
    onresolver={(id) => void resolverAvisoFde(id)}
    oncerrar={cerrarBannerFde}
    onverBandeja={() => irTab('avisos')}
  />

  {#if fde.error}
    <p class="err-fde" role="alert">{fde.error}</p>
  {/if}

  {#if tab === 'inicio'}
    <InicioFdeMovil onirTab={irTab} onabrirTrabajo={(id) => void abrirDetalle(id)} onnuevo={abrirHoja} />
  {:else if tab === 'compus'}
    <ComputadorasFdeMovil />
  {:else if tab === 'trabajos'}
    {#if enDetalle}
      <DetalleFdeMovil onvolver={() => history.back()} />
    {:else}
      <TrabajosFdeMovil onabrir={(id) => void abrirDetalle(id)} />
    {/if}
  {:else if tab === 'avisos'}
    <AvisosFdeMovil />
  {:else}
    <YoFdeMovil />
  {/if}
</main>

<HojaNuevoFde oncreado={() => { tab = 'trabajos'; enDetalle = true; history.pushState({ castorMovil: true, tab: 'trabajos', detalle: true }, ''); }} />
<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => irTab(id as TabFde)} oncastor={abrirHoja} />

<style>
  .barra-conexion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 12px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    font-size: 0.75rem;
    color: var(--txt2);
  }
  .barra-conexion.off { background: var(--atnf); border-color: var(--atn); color: var(--txt); }
  .con-txt { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .punto { width: 9px; height: 9px; border-radius: 50%; background: var(--atn); flex: none; }
  .punto.vivo { background: var(--pri); }
  .con-btn {
    min-height: 36px; padding: 0 10px; border-radius: 9px;
    background: var(--panel-2); color: var(--txt2); font-size: 0.75rem; font-weight: 600; flex: none;
  }
  .con-btn.reco { background: var(--pri); color: var(--sobre-pri); }
  .err-fde { margin: 0; padding: 10px 12px; border-radius: 11px; background: var(--atnf); color: var(--atn); font-size: 0.8125rem; }
</style>
