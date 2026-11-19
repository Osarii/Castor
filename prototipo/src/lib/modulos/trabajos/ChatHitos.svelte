<script lang="ts">
  import { enviarMensajeLocal, irVistaTrabajos, trabajoSeleccionado } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const trabajo = $derived(trabajoSeleccionado());
  let borrador = $state('');

  const aprobados = $derived(trabajo ? trabajo.hitos.filter((h) => h.estado === 'aprobado').length : 0);
  const avance = $derived(
    trabajo && trabajo.hitos.length > 0
      ? Math.max(33, Math.round((aprobados / trabajo.hitos.length) * 100))
      : 0
  );

  function enviar(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || !borrador.trim()) return;
    enviarMensajeLocal(trabajo.id, borrador);
    borrador = '';
  }
</script>

{#if trabajo}
  <div class="blq">
    <div class="trab-fila" style="margin-bottom:16px">
      <div>
        <span class="mono">Trabajo en curso · {trabajo.empresario.nombre}</span>
        <h2 class="titulo">{trabajo.titulo}</h2>
      </div>
      <div class="acciones">
        <span class="trab-chip v">En ejecución · Hito 1 de {trabajo.hitos.length}</span>
        <button type="button" class="btn" onclick={() => irVistaTrabajos('detalle')}>Ver brief</button>
      </div>
    </div>

    <div class="trab-grid2">
      <div class="caja chat-caja">
        <div class="trab-fila chat-cab">
          <div class="fde-row">
            <div class="trab-avatar sm" aria-hidden="true">AM</div>
            <div>
              <h3>Ana Mora</h3>
              <span class="sub-tx">FDE verificado · respondió hace 12 min</span>
            </div>
          </div>
          <button
            type="button"
            class="btn-ic"
            aria-label="Ver detalles del trabajo"
            onclick={() => irVistaTrabajos('detalle')}
          >
            <Icono nombre="escudo" />
          </button>
        </div>

        <div class="chat-log" role="log" aria-live="polite" aria-label="Mensajes del trabajo">
          <span class="mono dia">Hoy</span>
          {#if trabajo.mensajes.length === 0}
            <div class="msg-sys">Aún no hay mensajes en este trabajo. Escribe para iniciar el hilo.</div>
          {:else}
            {#each trabajo.mensajes as m (m.id)}
              {#if m.quien === 'sistema'}
                <div class="msg-sys">{m.texto}</div>
              {:else}
                <div class="msg" class:in={m.quien === 'fde'} class:out={m.quien === 'emp'}>
                  {m.texto}
                  {#if m.adjunto}
                    <div class="adjunto">
                      <div>
                        <b>{m.adjunto.nombre}</b>
                        <div class="sub-tx">{m.adjunto.detalle}</div>
                      </div>
                      <button
                        type="button"
                        class="btn-ic"
                        aria-label={`Descargar ${m.adjunto.nombre}`}
                        onclick={() => irVistaTrabajos('aprobar')}
                      >
                        <Icono nombre="descargar" />
                      </button>
                    </div>
                  {/if}
                  <span class="msg-meta">{m.autor} · {m.hora}</span>
                </div>
              {/if}
            {/each}
          {/if}
        </div>

        <form class="chat-form" onsubmit={enviar}>
          <button type="button" class="btn-ic" aria-label="Adjuntar archivo">
            <Icono nombre="adjunto" />
          </button>
          <label for="trab-chat-input" class="sr-only">Escribe un mensaje para Ana Mora</label>
          <input
            id="trab-chat-input"
            class="campo"
            type="text"
            placeholder="Escribe un mensaje a Ana Mora…"
            bind:value={borrador}
          />
          <button type="submit" class="btn btn-pri">
            <Icono nombre="enviar" />
            <span>Enviar</span>
          </button>
        </form>
      </div>

      <div class="col">
        <div class="caja">
          <div class="trab-fila">
            <span class="mono">Hitos del trabajo</span>
            <span class="trab-chip a">1 por aprobar</span>
          </div>
          <div style="margin-top:10px">
            <div class="trab-fila"><span class="sub-tx">Avance general</span><b>{avance}%</b></div>
            <div class="trab-barra" aria-hidden="true"><i style:width={`${avance}%`}></i></div>
          </div>
          <div style="margin-top:10px">
            {#each trabajo.hitos as h (h.id)}
              <div class="trab-hito">
                <i
                  class="trab-pt"
                  class:ok={h.estado === 'aprobado'}
                  class:ac={h.estado === 'en_revision'}
                  aria-hidden="true"
                ></i>
                <div style="flex:1">
                  <div class="trab-fila">
                    <b>{h.numero} · {h.titulo}</b>
                    {#if h.estado === 'en_revision'}
                      <span class="trab-chip a">En revisión</span>
                    {:else if h.estado === 'aprobado'}
                      <span class="trab-chip v">Aprobado</span>
                    {/if}
                  </div>
                  <div class="sub-tx">${h.monto.toLocaleString('en-US')}{h.nota ? ` · ${h.nota}` : ''}</div>
                  {#if h.estado === 'en_revision'}
                    <button
                      type="button"
                      class="btn btn-pri ancho"
                      onclick={() => irVistaTrabajos('aprobar')}
                    >
                      Revisar y aprobar hito
                    </button>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
        </div>

        <div class="caja">
          <span class="mono">Acuerdo y custodia</span>
          <div class="trab-meta">
            <span class="trab-chip v">${trabajo.presupuestoMax.toLocaleString('en-US')} en custodia</span>
            <span class="trab-chip">Confidencialidad firmada</span>
            <span class="trab-chip">{trabajo.requisitosCumplidos} / {trabajo.requisitos} requisitos</span>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .titulo { font-size: 20px; margin-top: 4px; }
  .acciones { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .col { display: flex; flex-direction: column; gap: 12px; }
  .caja {
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .chat-caja { display: flex; flex-direction: column; gap: 12px; }
  .chat-cab { padding-bottom: 10px; border-bottom: 1px solid var(--line); }
  .fde-row { display: flex; gap: 10px; align-items: center; }
  .fde-row h3 { margin: 0; font-size: 14.5px; }
  .sub-tx { color: var(--tx-3); font-size: 12.5px; }
  .chat-log {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: 410px;
    overflow-y: auto;
    padding-right: 4px;
  }
  .dia { text-align: center; }
  .msg {
    max-width: 86%;
    padding: 10px 13px;
    border-radius: 14px;
    font-size: 13.5px;
    line-height: 1.45;
  }
  .msg.in {
    align-self: flex-start;
    background: var(--bloque);
    border: 1px solid var(--line);
    border-bottom-left-radius: 4px;
  }
  .msg.out {
    align-self: flex-end;
    background: var(--destacado);
    color: var(--destacado-tx);
    border-bottom-right-radius: 4px;
  }
  .msg-meta { display: block; margin-top: 5px; font-size: 11px; color: var(--tx-3); }
  .msg.out .msg-meta { color: var(--destacado-2); }
  .msg-sys {
    align-self: center;
    font-size: 12px;
    color: var(--tx-2);
    background: var(--bloque);
    border: 1px solid var(--line);
    border-radius: 99px;
    padding: 4px 12px;
  }
  .adjunto {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 8px;
    padding: 9px 11px;
    border-radius: 11px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
  }
  .chat-form {
    display: flex;
    gap: 8px;
    align-items: center;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .campo {
    flex: 1;
    height: 34px;
    padding: 0 11px;
    border-radius: 10px;
    border: 1px solid var(--line-2);
    background: var(--bloque);
    color: var(--tx);
  }
  .ancho { width: 100%; justify-content: center; margin-top: 8px; }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
