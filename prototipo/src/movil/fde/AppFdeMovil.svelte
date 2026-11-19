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
  } from '$lib/estado';
  import '$lib/modulos/trabajos/trabajos.css';
  import BandejaAvisos from '$lib/modulos/trabajos/BandejaAvisos.svelte';
  import BannerAviso from '$lib/modulos/trabajos/BannerAviso.svelte';
  import DetalleTrabajo from '$lib/modulos/trabajos/DetalleTrabajo.svelte';
  import HojaNuevoTrabajo from '$lib/modulos/trabajos/HojaNuevoTrabajo.svelte';
  import InicioFde from '$lib/modulos/trabajos/InicioFde.svelte';
  import TableroTrabajos from '$lib/modulos/trabajos/TableroTrabajos.svelte';
  import BarraInferior, { type DestinoBarra } from '../componentes/BarraInferior.svelte';
  import { sesion } from '../estado/sesion.svelte';
  import YoFdeMovil from './YoFdeMovil.svelte';

  type TabFde = 'inicio' | 'trabajos' | 'avisos' | 'yo';

  const pendientes = $derived(conteoAvisosPendientes());

  const tabActiva = $derived.by<TabFde>(() => {
    if (trabajos.vista === 'inicio') return 'inicio';
    if (trabajos.vista === 'tablero' || trabajos.vista === 'detalle') return 'trabajos';
    if (trabajos.vista === 'avisos') return 'avisos';
    return 'yo';
  });

  const DESTINOS: DestinoBarra[] = $derived([
    { id: 'inicio', etiqueta: 'Inicio', icono: 'panel' },
    { id: 'trabajos', etiqueta: 'Trabajos', icono: 'maletin' },
    { id: 'avisos', etiqueta: 'Avisos', icono: 'campana', insignia: pendientes },
    { id: 'yo', etiqueta: 'Yo', icono: 'usuario' },
  ]);

  function elegirTab(id: string) {
    if (id === 'inicio') irVistaTrabajos('inicio');
    else if (id === 'trabajos') irVistaTrabajos('tablero');
    else if (id === 'avisos') irVistaTrabajos('avisos');
    else irVistaTrabajos('vincular');
  }

  onMount(async () => {
    if (!trabajos.cargado) await cargarTrabajos();
    if (!avisos.cargado) await cargarAvisos();
    if (dispositivos.lista.length === 0) await cargarDispositivos();
    if (trabajos.perfil && sesion.usuario?.nombre) {
      trabajos.perfil = { ...trabajos.perfil, nombre: sesion.usuario.nombre };
    }
    irVistaTrabajos('inicio');
  });
</script>

<main class="movil-cuerpo trab-flujo">
  <div class="barra-conexion" class:off={!dispositivos.escritorioConectado} role="status">
    <div class="con-txt">
      <i
        class="punto-estado"
        class:activo={dispositivos.escritorioConectado}
        class:esperando={!dispositivos.escritorioConectado}
      ></i>
      {#if dispositivos.escritorioConectado}
        <span>Conectado al escritorio · el trabajo pesado corre allá</span>
      {:else}
        <span>Desconectado · vista de solo lectura</span>
      {/if}
    </div>
    {#if dispositivos.escritorioConectado}
      <button type="button" class="con-btn" onclick={desconectarEscritorio}>Desconectar</button>
    {:else}
      <button type="button" class="con-btn reco" onclick={reconectarEscritorio}>Reconectar</button>
    {/if}
  </div>

  <BannerAviso />

  {#if trabajos.error}
    <p class="err-fde" role="alert">{trabajos.error}</p>
  {/if}

  {#if trabajos.vista === 'inicio'}
    <InicioFde />
  {:else if trabajos.vista === 'tablero'}
    <TableroTrabajos />
  {:else if trabajos.vista === 'detalle'}
    <DetalleTrabajo />
  {:else if trabajos.vista === 'avisos'}
    <BandejaAvisos />
  {:else}
    <YoFdeMovil />
  {/if}
</main>

<HojaNuevoTrabajo />
<BarraInferior items={DESTINOS} activo={tabActiva} onelegir={elegirTab} />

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
  .con-btn.reco { background: var(--lima); color: var(--ac-on); }
  .err-fde {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--ambar-bg);
    color: var(--ambar);
    font-size: 13px;
  }
</style>
