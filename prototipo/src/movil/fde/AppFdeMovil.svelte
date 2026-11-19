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
  import DetalleFdeMovil from './DetalleFdeMovil.svelte';
  import HojaNuevoFde from './HojaNuevoFde.svelte';
  import InicioFdeMovil from './InicioFdeMovil.svelte';
  import TrabajosFdeMovil from './TrabajosFdeMovil.svelte';
  import YoFdeMovil from './YoFdeMovil.svelte';

  type TabFde = 'inicio' | 'trabajos' | 'avisos' | 'yo';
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
    { id: 'trabajos', etiqueta: 'Trabajos', icono: 'maletin' },
    { id: 'avisos', etiqueta: 'Avisos', icono: 'campana', insignia: pendientes },
    { id: 'yo', etiqueta: 'Yo', icono: 'usuario' },
  ]);

  function irTab(dest: TabFde) {
    tab = dest;
    enDetalle = false;
  }

  async function abrirDetalle(id: string) {
    await abrirTrabajoFde(id);
    tab = 'trabajos';
    enDetalle = true;
  }

  onMount(() => {
    iniciarMonitorConexion();
    if (sesion.perfil?.id) void cargarDatosFde(sesion.perfil.id);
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
    <InicioFdeMovil onirTab={irTab} onabrirTrabajo={(id) => void abrirDetalle(id)} />
  {:else if tab === 'trabajos'}
    {#if enDetalle}
      <DetalleFdeMovil onvolver={() => (enDetalle = false)} />
    {:else}
      <TrabajosFdeMovil onabrir={(id) => void abrirDetalle(id)} />
    {/if}
  {:else if tab === 'avisos'}
    <AvisosFdeMovil />
  {:else}
    <YoFdeMovil />
  {/if}
</main>

<HojaNuevoFde oncreado={() => { tab = 'trabajos'; enDetalle = true; }} />
<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => irTab(id as TabFde)} />

<style>
  .barra-conexion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 8px 12px;
    border-radius: 14px;
    background: var(--bloque);
    border: 1px solid var(--line);
    font-size: 12px;
    color: var(--tx-2);
  }
  .barra-conexion.off { background: var(--ambar-bg); border-color: var(--ambar); color: var(--tx); }
  .con-txt { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .punto { width: 9px; height: 9px; border-radius: 50%; background: var(--ambar); flex: none; }
  .punto.vivo { background: var(--lima); }
  .con-btn {
    min-height: 36px; padding: 0 10px; border-radius: 9px;
    background: var(--bloque-2); color: var(--tx-2); font-size: 12px; font-weight: 600; flex: none;
  }
  .con-btn.reco { background: var(--lima); color: var(--ac-on); }
  .err-fde { margin: 0; padding: 10px 12px; border-radius: 11px; background: var(--ambar-bg); color: var(--ambar); font-size: 13px; }
</style>
