<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import CuentaCorreoMovil from '../componentes/CuentaCorreoMovil.svelte';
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
    fde,
    reiniciarEstadoFde,
    resolverAvisoFde,
  } from '../estado/fde.svelte';
  import { sesion } from '../estado/sesion.svelte';
  import { iniciarNavegacionMovil } from '../navegacion';
  import AvisosFdeMovil from './AvisosFdeMovil.svelte';
  import DetalleFdeMovil from './DetalleFdeMovil.svelte';
  import HojaNuevoFde from './HojaNuevoFde.svelte';
  import InicioFdeMovil from './InicioFdeMovil.svelte';
  import TrabajosFdeMovil from './TrabajosFdeMovil.svelte';
  import YoFdeMovil from './YoFdeMovil.svelte';

  type TabFde = 'inicio' | 'trabajos' | 'avisos' | 'yo';
  let tab = $state<TabFde>('inicio');
  let enDetalle = $state(false);
  let navegacion: ReturnType<typeof iniciarNavegacionMovil> | null = null;
  let usuarioCargado: string | null = null;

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
    { id: 'yo', etiqueta: 'Cuenta', icono: 'usuario' },
  ]);

  function irTab(dest: TabFde) {
    navegacion?.ir(dest);
  }

  function abrirDetalle(id: string) {
    if (fde.seleccionadoId === id) void abrirTrabajoFde(id);
    navegacion?.ir(`trabajos/${id}`);
  }

  function aplicarRuta(ruta: string) {
    const [destino, id] = ruta.split('/');
    if (destino === 'nuevo') {
      fde.hojaNuevoAbierta = true;
      return;
    }
    if (!['inicio', 'trabajos', 'avisos', 'yo'].includes(destino)) return;
    fde.hojaNuevoAbierta = false;
    tab = destino as TabFde;
    enDetalle = destino === 'trabajos' && Boolean(id);
    if (enDetalle && id && fde.seleccionadoId !== id) void abrirTrabajoFde(id);
  }

  $effect(() => {
    if (fde.hojaNuevoAbierta && navegacion) navegacion.ir(`nuevo/${tab}`);
  });

  $effect(() => {
    const id = sesion.perfil?.rol === 'fde' ? sesion.perfil.id : null;
    if (id && id !== usuarioCargado) {
      usuarioCargado = id;
      void cargarDatosFde(id);
    }
  });

  onMount(() => {
    navegacion = iniciarNavegacionMovil('fde', 'inicio', aplicarRuta);
    iniciarMonitorConexion();
  });

  onDestroy(() => {
    navegacion?.destruir();
    reiniciarEstadoFde();
    detenerMonitorConexion();
  });
</script>

<CuentaCorreoMovil abrir={() => irTab('yo')} />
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
    onresolver={resolverAvisoFde}
    oncerrar={cerrarBannerFde}
    onverBandeja={() => irTab('avisos')}
  />

  {#if fde.error}
    <p transition:suave|global class="err-fde" role="alert">{fde.error}</p>
  {/if}

  <div class="vistas-moviles">
  {#if tab === 'inicio'}
    <InicioFdeMovil onirTab={irTab} onabrirTrabajo={abrirDetalle} />
  {:else if tab === 'trabajos'}
    {#if enDetalle}
      <DetalleFdeMovil onvolver={() => navegacion?.volver()} />
    {:else}
      <TrabajosFdeMovil onabrir={abrirDetalle} />
    {/if}
  {:else if tab === 'avisos'}
    <AvisosFdeMovil onabrirTrabajo={abrirDetalle} />
  {:else}
    <YoFdeMovil />
  {/if}
  </div>
</main>

<HojaNuevoFde
  oncerrar={() => navegacion?.volver()}
  oncreado={() => { if (fde.seleccionadoId) navegacion?.reemplazar(`trabajos/${fde.seleccionadoId}`); }}
/>
<BarraInferior items={DESTINOS} activo={tab} onelegir={(id) => irTab(id as TabFde)} />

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
