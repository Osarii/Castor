<script lang="ts">
  import { textoHumano } from './textoHumanoModelo';
  import { mensajeDeTraza } from './trazaHumanaModelo';
  import Portal from '$lib/ui/Portal.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import { onMount } from 'svelte';
  import BarraPestanas from '$lib/ui/BarraPestanas.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    servicioObjetivos,
    type EventoObjetivo,
  } from '$lib/servicios/objetivos';

  let {
    objetivoId,
    titulo,
    alCerrar,
  }: {
    objetivoId: string;
    titulo: string;
    alCerrar: () => void;
  } = $props();

  let cargando = $state(true);
  let eventos = $state<EventoObjetivo[]>([]);
  let reporte = $state<Record<string, unknown> | null>(null);
  let error = $state<string | null>(null);
  let pestana = $state<'eventos' | 'reporte'>('eventos');

  onMount(() => {
    void cargar();
  });

  async function cargar() {
    cargando = true;
    error = null;
    try {
      const [evs, rep] = await Promise.all([
        servicioObjetivos.eventos(objetivoId),
        servicioObjetivos.reporte(objetivoId),
      ]);
      eventos = Array.isArray(evs) ? evs : [];
      reporte = rep && typeof rep === 'object' ? rep : null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      cargando = false;
    }
  }
</script>

<Portal>
<div class="modal-telon" role="dialog" tabindex="-1" use:focoDialogo={alCerrar} aria-modal="true" aria-labelledby="ev-titulo">
  <div class="modal-caja">
    <div class="modal-cab">
      <div>
        <span class="mono">HISTORIAL Y AUDITORÍA</span>
        <h2 id="ev-titulo">{titulo}</h2>
      </div>
      <button type="button" class="btn-ic" onclick={alCerrar} aria-label="Cerrar modal">
        <Icono nombre="cerrar" />
      </button>
    </div>

    <BarraPestanas etiqueta="Historial y auditoría" activa={pestana}
      filas={[{ id: 'eventos', titulo: `Línea de eventos (${eventos.length})` }, { id: 'reporte', titulo: 'Reporte consolidado' }]}
      seleccionar={id => { pestana = id === 'reporte' ? 'reporte' : 'eventos'; }} />

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{textoHumano(error).mensaje}</span>
      </div>
    {/if}

    {#if cargando}
      <div class="vacio">
        <Icono nombre="girando" clase="gira" />
        <p>Cargando eventos y auditoría del objetivo…</p>
      </div>
    {:else if pestana === 'eventos'}
      {#if eventos.length === 0}
        <div class="vacio">
          <Icono nombre="reloj" />
          <b>Sin eventos registrados</b>
          <p>Aún no se han producido eventos ni transiciones en este objetivo.</p>
        </div>
      {:else}
        <ul class="lista-eventos">
          {#each [...new Set(eventos.map(ev => mensajeDeTraza(ev.detalle ?? '')).filter(Boolean))].slice(-8) as hecho (hecho)}
            <li class="item-evento"><p class="detalle-ev">{hecho}</p></li>
          {:else}<li>La actividad del objetivo quedó guardada. Consulta Fases para ver el avance y los resultados.</li>{/each}
        </ul>
      {/if}
    {:else if pestana === 'reporte'}
      {#if !reporte || Object.keys(reporte).length === 0}
        <div class="vacio">
          <Icono nombre="libro" />
          <b>Sin reporte consolidado</b>
          <p>No hay datos acumulados de reporte para este objetivo todavía.</p>
        </div>
      {:else}
        <div class="reporte-cuerpo">
          <p>Consulta Fases para revisar los resultados, los archivos cambiados y las comprobaciones del objetivo.</p>
        </div>
      {/if}
    {/if}

    <div class="modal-pie">
      <button type="button" class="btn-sec" onclick={alCerrar}>Cerrar</button>
      <button type="button" class="btn-sec" disabled={cargando} onclick={cargar}>
        <Icono nombre="girando" clase={cargando ? "gira" : ""} /> Actualizar
      </button>
    </div>
  </div>
</div>
</Portal>

<style>
  .modal-telon {
    position: fixed;
    inset: 0;
    background: var(--velo-eventos);
    display: grid;
    place-items: center;
    padding: 20px;
    z-index: 1000;
  }
  .modal-caja {
    width: 100%;
    max-width: 680px;
    max-height: 85vh;
    display: flex;
    flex-direction: column;
    background: var(--panel);
    border-radius: 16px;
    box-shadow: 0 16px 36px var(--sombra-eventos);
    padding: 24px;
    gap: 16px;
    border: 1px solid var(--linea2);
  }
  .modal-cab {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .modal-cab h2 {
    font-size: 1.125rem;
    margin: 4px 0 0;
    color: var(--txt);
  }
  .alerta.error {
    padding: 10px 14px;
    border-radius: var(--r-sm);
    background: var(--atnf);
    color: var(--atn);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 0.8125rem;
  }
  .vacio {
    padding: 40px 20px;
    text-align: center;
    display: grid;
    place-items: center;
    gap: 8px;
    color: var(--txt2);
  }
  .lista-eventos {
    list-style: none;
    padding: 0;
    margin: 0;
    overflow-y: auto;
    display: grid;
    gap: 10px;
  }
  .item-evento {
    background: var(--panel);
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    padding: 12px 14px;
    display: grid;
    gap: 4px;
  }
  .detalle-ev {
    margin: 4px 0 0;
    font-size: 0.8125rem;
    color: var(--txt2);
  }
  .reporte-cuerpo {
    overflow-y: auto;
    padding: 8px;
  }
  .modal-pie {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    border-top: 1px solid var(--linea);
    padding-top: 12px;
  }
  .btn-sec {
    height: 34px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
</style>
