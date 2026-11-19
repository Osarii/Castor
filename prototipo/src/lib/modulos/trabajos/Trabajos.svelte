<script lang="ts">
  import { onMount } from 'svelte';
  import {
    avisos,
    cargarAvisos,
    cargarDispositivos,
    cargarTrabajos,
    conteoAvisosPendientes,
    desconectarEscritorio,
    dispositivos,
    irVistaTrabajos,
    reconectarEscritorio,
    trabajos,
    type VistaTrabajos,
  } from '$lib/estado';
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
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
  let dialogo: HTMLDialogElement | undefined = $state();

  onMount(() => {
    if (!trabajos.cargado) cargarTrabajos();
    if (!avisos.cargado) cargarAvisos();
    if (dispositivos.lista.length === 0) cargarDispositivos();
  });

  function saltar(id: VistaTrabajos) {
    dialogo?.close();
    irVistaTrabajos(id);
  }
</script>

<div class="tablero">
  <div class="trab-flujo">
    <div class="barra-conexion" class:off={!dispositivos.escritorioConectado} role="status">
      <div class="con-txt">
        <i class="punto-estado" class:activo={dispositivos.escritorioConectado} class:esperando={!dispositivos.escritorioConectado}></i>
        {#if dispositivos.escritorioConectado}
          <span>Conectado al escritorio · todo el trabajo pesado corre allá</span>
        {:else}
          <span>Desconectado del escritorio · vista de solo lectura</span>
        {/if}
      </div>
      {#if dispositivos.escritorioConectado}
        <button type="button" class="con-btn" onclick={desconectarEscritorio}>Desconectar</button>
      {:else}
        <button type="button" class="con-btn reco" onclick={reconectarEscritorio}>Reconectar</button>
      {/if}
    </div>

    <BannerAviso />

    <nav class="nav-movil" aria-label="Navegación de Castor Trabajos">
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
      <p class="error" role="alert">{trabajos.error}</p>
    {/if}

    <div class="vista">
      {#if trabajos.vista === 'inicio'}
        <InicioFde />
      {:else if trabajos.vista === 'tablero'}
        <TableroTrabajos />
      {:else if trabajos.vista === 'detalle'}
        <DetalleTrabajo />
      {:else if trabajos.vista === 'avisos'}
        <BandejaAvisos />
      {:else if trabajos.vista === 'vincular'}
        <VincularQr />
      {:else if trabajos.vista === 'privacidad'}
        <PrivacidadFde />
      {:else}
        <PerfilFde />
      {/if}
    </div>

    <div class="pie">
      <button type="button" class="trab-link" onclick={() => dialogo?.showModal()}>
        Índice de pantallas
      </button>
      <button type="button" class="trab-link" onclick={() => irVistaTrabajos('privacidad')}>
        Privacidad
      </button>
    </div>
  </div>
</div>

<HojaNuevoTrabajo />

<dialog class="indice" bind:this={dialogo} aria-labelledby="indice-titulo">
  <div class="indice-cab">
    <h2 id="indice-titulo">Índice de pantallas</h2>
    <button type="button" class="trab-link" onclick={() => dialogo?.close()}>Cerrar</button>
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

<style>
  .barra-conexion {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 8px 12px;
    border-radius: 14px;
    background: var(--bloque);
    border: 1px solid var(--line);
    font-size: 12.5px;
    color: var(--tx-2);
  }
  .barra-conexion.off {
    background: var(--ambar-bg);
    border-color: var(--ambar);
    color: var(--tx);
  }
  .con-txt { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .con-btn {
    min-height: 36px;
    padding: 0 10px;
    border-radius: 9px;
    background: var(--bloque-2);
    color: var(--tx-2);
    font-size: 12px;
    font-weight: 600;
    flex: none;
  }
  .con-btn.reco {
    background: var(--lima);
    color: var(--ac-on);
  }

  .nav-movil {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 4px;
    padding: 6px;
    border-radius: 16px;
    background: var(--bloque);
    border: 1px solid var(--line);
    box-shadow: var(--sombra-blq);
  }
  .tab-btn {
    min-height: 48px;
    padding: 6px 4px;
    border-radius: 12px;
    color: var(--tx-2);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 3px;
    font-size: 11.5px;
    font-weight: 500;
    transition: background-color 0.16s, color 0.16s;
  }
  .tab-btn:hover { background: var(--hover); color: var(--tx); }
  .tab-btn.activa {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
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
    background: var(--ambar);
    color: #fff;
    font: 700 10.5px var(--mono);
    display: grid;
    place-items: center;
  }
  .tab-etq { line-height: 1; }

  .vista { animation: entra 0.18s var(--e-out); }
  .error {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
  }
  .pie { display: flex; justify-content: center; gap: 16px; margin-top: 4px; }

  .indice {
    margin: auto;
    width: min(420px, calc(100% - 28px));
    border: 1px solid var(--line-2);
    border-radius: 18px;
    background: var(--bloque);
    color: var(--tx);
    padding: 18px;
    box-shadow: var(--sombra);
  }
  .indice::backdrop { background: rgba(10, 16, 13, 0.55); }
  .indice-cab { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }
  .indice-cab h2 { font-size: 16px; }
  .indice-lista { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; }
  .indice-lista button {
    width: 100%;
    min-height: 44px;
    padding: 8px 12px;
    text-align: left;
    border-radius: 10px;
    background: var(--bloque-2);
    font-size: 13.5px;
  }
  .indice-lista button[aria-current='page'] {
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    font-weight: 600;
  }

  @media (max-width: 720px) {
    .tablero { padding: 66px 12px 36px; }
  }
</style>
