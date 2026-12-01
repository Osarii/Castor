<script lang="ts">
  import { suave, modalNativo } from '$lib/ui/transicion';
  import { onDestroy, onMount } from 'svelte';
  import {
    avisos,
    cargarAvisos,
    cargarDispositivos,
    cargarTrabajos,
    conteoAvisosPendientes,
    detenerMonitorConexion,
    detenerRealtimeAvisos,
    dispositivos,
    estaEnLinea,
    iniciarMonitorConexion,
    irVistaTrabajos,
    reintentarConexion,
    reportarEstadoRealtime,
    trabajos,
    type VistaTrabajos,
  } from '$lib/estado';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  import { servicioSupabaseMovil } from '../../../movil/datos/supabaseMovil';
  import './trabajos.css';
  import BandejaAvisos from './BandejaAvisos.svelte';
  import BannerAviso from './BannerAviso.svelte';
  import DetalleTrabajo from './DetalleTrabajo.svelte';
  import HojaNuevoTrabajo from './HojaNuevoTrabajo.svelte';
  import InicioFde from './InicioFde.svelte';
  import PerfilFde from './PerfilFde.svelte';
  import PrivacidadFde from './PrivacidadFde.svelte';
  import TableroTrabajos from './TableroTrabajos.svelte';
  import VincularQr from './VincularQr.svelte';
  let { visible = true }: { visible?: boolean } = $props();

  const PANTALLAS: readonly { id: VistaTrabajos; titulo: string }[] = [
    { id: 'inicio', titulo: '1 · Inicio (Bienvenido de nuevo)' },
    { id: 'tablero', titulo: '2 · Lista de trabajos' },
    { id: 'detalle', titulo: '3 · Detalle y línea de tiempo' },
    { id: 'avisos', titulo: '4 · Necesitan tu decisión' },
    { id: 'vincular', titulo: '5 · Vincular mi celular (QR)' },
    { id: 'privacidad', titulo: '6 · Privacidad' },
    { id: 'perfil', titulo: '7 · Perfil del FDE' },
  ];

  const TABS: readonly { id: VistaTrabajos; etiqueta: string; icono: NombreIcono }[] = [
    { id: 'inicio', etiqueta: 'Inicio', icono: 'panel' },
    { id: 'tablero', etiqueta: 'Trabajos', icono: 'maletin' },
    { id: 'avisos', etiqueta: 'Avisos', icono: 'campana' },
    { id: 'vincular', etiqueta: 'Vincular', icono: 'qr' },
    { id: 'perfil', etiqueta: 'Perfil', icono: 'usuario' },
  ];

  const pendientes = $derived(conteoAvisosPendientes());
  const enLinea = $derived(estaEnLinea());
  let indiceAbierto = $state(false);
  let cancelarRealtime: (() => void) | null = null;
  let montado = $state(false);
  let suscripcionVersion = 0;

  async function suscribirRealtimeEscritorio() {
    const version = ++suscripcionVersion;
    if (cancelarRealtime) {
      cancelarRealtime();
      cancelarRealtime = null;
    }
    try {
      const ses = await servicioSupabaseMovil.obtenerSesion();
      if (!ses || version !== suscripcionVersion || !visible) return;
      cancelarRealtime = servicioSupabaseMovil.suscribirAvisos(
        ses.userId,
        () => {
          void cargarAvisos();
        },
        (conectado) => {
          reportarEstadoRealtime(conectado);
        }
      );
    } catch {
      // Sin sesión o sin configuración; se mantiene estado según navigator.onLine.
    }
  }

  async function reintentar() {
    await reintentarConexion(async () => {
      await Promise.all([cargarTrabajos(), cargarAvisos()]);
      await suscribirRealtimeEscritorio();
    });
  }

  onMount(() => {
    montado = true;
    iniciarMonitorConexion();
    if (!trabajos.cargado) cargarTrabajos();
    if (!avisos.cargado) cargarAvisos();
    if (dispositivos.lista.length === 0) cargarDispositivos();
  });

  $effect(() => {
    if (!montado) return;
    if (visible) void suscribirRealtimeEscritorio();
    else {
      suscripcionVersion++;
      cancelarRealtime?.();
      cancelarRealtime = null;
    }
  });

  onDestroy(() => {
    suscripcionVersion++;
    if (cancelarRealtime) cancelarRealtime();
    detenerMonitorConexion();
    detenerRealtimeAvisos();
  });

  function saltar(id: VistaTrabajos) {
    indiceAbierto = false;
    irVistaTrabajos(id);
  }
</script>

<div class="tablero">
  <div class="trab-flujo">
    <div class="barra-conexion" class:off={!enLinea} role="status">
      <div class="con-txt">
        <i class="punto-estado" class:activo={enLinea} class:esperando={!enLinea}></i>
        {#if enLinea}
          <span>En línea</span>
        {:else}
          <span>Sin conexión · solo lectura</span>
        {/if}
      </div>
      {#if !enLinea}
        <button type="button" class="con-btn reco" onclick={() => void reintentar()}>Reintentar</button>
      {/if}
    </div>

    <BannerAviso />

    <nav class="nav-movil" aria-label="Navegación de Quimera Trabajos">
      {#each TABS as tab (tab.id)}
        {@const activa = trabajos.vista === tab.id || (tab.id === 'tablero' && trabajos.vista === 'detalle')}
        <button
          type="button"
          class="tab-btn"
          class:activa
          aria-current={activa ? 'page' : undefined}
          onclick={() => irVistaTrabajos(tab.id)}
        >
          <span class="tab-ic">
            <Icono nombre={tab.icono} />
            {#if tab.id === 'avisos' && pendientes > 0}
              <span class="insignia" aria-label={`${pendientes} pendientes`}>{pendientes}</span>
            {/if}
          </span>
          <span class="tab-etq">{tab.etiqueta}</span>
        </button>
      {/each}
    </nav>

    {#if trabajos.error}
      <p transition:suave|global class="error" role="alert">{trabajos.error}</p>
    {/if}

    <div class="vista">
      {#key trabajos.vista}<div class="contenido-vista" transition:suave={{ soloOpacidad:true }}>
      {#if trabajos.vista === 'inicio'}
        <InicioFde />
      {:else if trabajos.vista === 'tablero'}
        <TableroTrabajos />
      {:else if trabajos.vista === 'detalle'}
        <DetalleTrabajo />
      {:else if trabajos.vista === 'avisos'}
        <BandejaAvisos />
      {:else if trabajos.vista === 'vincular'}
        <VincularQr {visible} />
      {:else if trabajos.vista === 'privacidad'}
        <PrivacidadFde />
      {:else}
        <PerfilFde />
      {/if}
      </div>{/key}
    </div>

    <div class="pie">
      <button type="button" class="trab-link" onclick={() => indiceAbierto = true}>
        Índice de pantallas
      </button>
      <button type="button" class="trab-link" onclick={() => irVistaTrabajos('privacidad')}>
        Privacidad
      </button>
    </div>
  </div>
</div>

<HojaNuevoTrabajo />

{#if indiceAbierto}
<dialog class="indice" use:modalNativo transition:suave|global aria-labelledby="indice-titulo" oncancel={(e) => { e.preventDefault(); indiceAbierto = false; }}>
  <div class="indice-cab">
    <h2 id="indice-titulo">Índice de pantallas</h2>
    <button type="button" class="trab-link" onclick={() => indiceAbierto = false}>Cerrar</button>
  </div>
  <ol class="indice-lista">
    {#each PANTALLAS as p (p.id)}
      <li>
        <button
          type="button"
          aria-current={trabajos.vista === p.id ? 'page' : undefined}
          onclick={() => saltar(p.id)}
        >
          {p.titulo}
        </button>
      </li>
    {/each}
  </ol>
</dialog>
{/if}

<style>
  .barra-conexion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    font-size: 0.78125rem;
    color: var(--txt2);
  }
  .barra-conexion.off {
    background: var(--atnf);
    border-color: var(--atn);
    color: var(--txt);
  }
  .con-txt { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .con-btn {
    min-height: 36px;
    padding: 0 10px;
    border-radius: 9px;
    background: var(--panel);
    color: var(--txt2);
    font-size: 0.75rem;
    font-weight: 600;
    flex: none;
  }
  .con-btn.reco {
    background: var(--pri);
    color: var(--sobre-pri);
  }

  .nav-movil {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 4px;
    padding: 6px;
    border-radius: 16px;
    background: var(--panel);
    border: 1px solid var(--linea);
    box-shadow: none;
  }
  .tab-btn {
    min-height: 48px;
    padding: 6px 4px;
    border-radius: 12px;
    color: var(--txt2);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 3px;
    font-size: 0.71875rem;
    font-weight: 500;
    transition:none;
  }
  .tab-btn:hover { background: var(--hover); color: var(--txt); }
  .tab-btn.activa {
    background: var(--sel);
    color: var(--pri-t);
    font-weight: 700;
  }
  .tab-ic { position: relative; display: grid; place-items: center; }
  .insignia {
    position: absolute;
    top: -6px;
    right: -11px;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 99px;
    background: var(--atn);
    color: var(--sobre-aviso);
    font: 700 0.65625rem var(--mono);
    display: grid;
    place-items: center;
  }
  .tab-etq { line-height: 1; }

  .vista { display:grid; grid-template-columns:minmax(0,1fr); align-content:start; }
  .contenido-vista { grid-area:1/1; min-width:0; }
  .error {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--atnf);
    color: var(--atn);
  }
  .pie { display: flex; justify-content: center; gap: 16px; margin-top: 4px; }

  .indice {
    margin: auto;
    width: min(420px, calc(100% - 28px));
    border: 1px solid var(--linea2);
    border-radius: 18px;
    background: var(--panel);
    color: var(--txt);
    padding: 18px;
    box-shadow: var(--sombra-panel);
  }
  .indice::backdrop { background: rgba(0, 0, 0, 0.65); backdrop-filter:none; }
  .indice-cab { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .indice-cab h2 { font-size: 1rem; }
  .indice-lista { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; }
  .indice-lista button {
    width: 100%;
    min-height: 44px;
    padding: 8px 12px;
    text-align: left;
    border-radius: 10px;
    background: var(--panel);
    font-size: 0.84375rem;
  }
  .indice-lista button[aria-current='page'] {
    background: var(--sel);
    color: var(--pri-t);
    font-weight: 600;
  }

  @media (max-width: 720px) {
    .tablero { padding: 66px 12px 36px; }
  }
</style>
