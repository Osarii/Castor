<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Portal from '$lib/ui/Portal.svelte';
  import { focoDialogo } from '$lib/modulos/escucha/focoDialogo';
  import { onMount } from 'svelte';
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
<div class="modal-telon" transition:suave|global role="dialog" tabindex="-1" use:focoDialogo={alCerrar} aria-modal="true" aria-labelledby="ev-titulo">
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

    <div class="pestanas">
      <button
        type="button"
        class="btn-pestana"
        class:activo={pestana === 'eventos'}
        onclick={() => (pestana = 'eventos')}
      >
        Línea de eventos ({eventos.length})
      </button>
      <button
        type="button"
        class="btn-pestana"
        class:activo={pestana === 'reporte'}
        onclick={() => (pestana = 'reporte')}
      >
        Reporte consolidado
      </button>
    </div>

    {#if error}
      <div class="alerta error" role="alert">
        <Icono nombre="alerta" />
        <span>{error}</span>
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
        <ol class="lista-eventos">
          {#each eventos as ev, idx (idx)}
            <li class="item-evento">
              <div class="cab-item">
                <strong class="tipo-ev">{ev.tipo ?? 'evento'}</strong>
                {#if ev.at || ev.fecha}
                  <span class="mono">{ev.at || ev.fecha}</span>
                {/if}
              </div>
              {#if ev.mision}
                <div class="meta-mision">
                  <span class="mono">Misión: {ev.mision}</span>
                </div>
              {/if}
              {#if ev.detalle}
                <p class="detalle-ev">{ev.detalle}</p>
              {/if}
              {#if ev.payload}
                <pre class="codigo-payload">{JSON.stringify(ev.payload, null, 2)}</pre>
              {/if}
            </li>
          {/each}
        </ol>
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
          <pre class="codigo-payload">{JSON.stringify(reporte, null, 2)}</pre>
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
    background: rgba(0, 0, 0, 0.65);
    backdrop-filter: var(--blur, blur(12px));
    -webkit-backdrop-filter: var(--blur, blur(12px));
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
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.35);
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
  .pestanas {
    display: flex;
    gap: 8px;
    border-bottom: 1px solid var(--linea2);
    padding-bottom: 8px;
  }
  .btn-pestana {
    padding: 6px 12px;
    border-radius: 8px;
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--txt2);
  }
  .btn-pestana.activo {
    background: var(--panel);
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
  .cab-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .tipo-ev {
    font-size: 0.84375rem;
    color: var(--txt);
  }
  .detalle-ev {
    margin: 4px 0 0;
    font-size: 0.8125rem;
    color: var(--txt2);
  }
  .meta-mision {
    font-size: 0.75rem;
    color: var(--pri-t);
  }
  .codigo-payload {
    margin: 6px 0 0;
    padding: 8px 10px;
    background: var(--bg);
    border-radius: 8px;
    font: 0.6875rem var(--mono);
    color: var(--txt);
    overflow-x: auto;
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
