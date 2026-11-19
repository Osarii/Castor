<script lang="ts">
  import {
    aceptarTrabajoActual,
    dispositivos,
    irVistaTrabajos,
    trabajoSeleccionado,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import CajaInstruccion from './CajaInstruccion.svelte';

  const trabajo = $derived(trabajoSeleccionado());
  let aceptando = $state(false);
  let aviso = $state<string | null>(null);

  async function aceptar() {
    if (!trabajo || trabajo.estado === 'en_curso' || aceptando || !dispositivos.escritorioConectado) return;
    aceptando = true;
    aviso = null;
    const res = await aceptarTrabajoActual(trabajo.id);
    aceptando = false;
    if (res) {
      aviso = `Listo. «${res.titulo}» pasó a tus trabajos en curso en el escritorio.`;
    }
  }

  function etiquetaQuien(quien: 'fde' | 'emp' | 'sistema', autor?: string): string {
    if (autor) return autor;
    if (quien === 'fde') return 'Consultor FDE';
    if (quien === 'emp') return 'Empresario';
    return 'Castor escritorio';
  }
</script>

{#if trabajo}
  <div class="trab-hoja">
    <button type="button" class="volver-btn" onclick={() => irVistaTrabajos('tablero')}>
      <Icono nombre="atras" />Volver a trabajos
    </button>

    <div class="meta-top">
      <span class="mono">{trabajo.empresario.nombre} · {trabajo.sector}</span>
      <span class="badge-est" class:curso={trabajo.estado === 'en_curso'} class:espera={trabajo.esperandoFde || trabajo.estado === 'pausado'}>
        {trabajo.estado === 'pausado' ? 'Pausado' : trabajo.estado === 'en_curso' ? 'En curso' : trabajo.esperandoFde ? 'Esperando tu decisión' : 'Disponible'}
      </span>
    </div>

    <h2 class="trab-h2">{trabajo.titulo}</h2>
    <p class="trab-guia">{trabajo.resumenCorto}</p>

    <div class="resumen-grid">
      <div class="dato">
        <span class="mono">Presupuesto en custodia</span>
        <strong class="precio">
          ${trabajo.presupuestoMin.toLocaleString('en-US')} – ${trabajo.presupuestoMax.toLocaleString('en-US')}
        </strong>
      </div>
      <div class="dato">
        <span class="mono">Reparaciones automáticas</span>
        <strong class:tope={(trabajo.reparacionesUsadas ?? 0) >= 3}>
          {trabajo.reparacionesUsadas ?? 0} de 3 usadas
        </strong>
      </div>
    </div>

    <div class="accion-pri">
      {#if trabajo.estado === 'en_curso'}
        <div class="en-curso-pill">
          <Icono nombre="hecho" />
          <span>Aceptado · corriendo en tu escritorio</span>
        </div>
      {:else}
        <button
          type="button"
          class="trab-cta"
          disabled={aceptando || !dispositivos.escritorioConectado}
          onclick={aceptar}
        >
          {aceptando ? 'Aceptando…' : 'Aceptar'}
        </button>
      {/if}
    </div>

    {#if aviso}
      <p class="trab-ok" role="status" aria-live="polite">{aviso}</p>
    {/if}

    <section class="linea-tiempo" aria-label="Línea de tiempo del trabajo">
      <div class="lt-cab">
        <h3>Línea de tiempo</h3>
        <span class="mono">{trabajo.mensajes.length} {trabajo.mensajes.length === 1 ? 'evento' : 'eventos'}</span>
      </div>

      {#if trabajo.mensajes.length === 0}
        <p class="vacio-lt">Aún no hay movimientos. Escribe o dicta una instrucción abajo para empezar.</p>
      {:else}
        <ol class="tarjetas-lt">
          {#each trabajo.mensajes as m (m.id)}
            <li class="card-lt {m.quien}">
              <div class="card-cab">
                <strong>{etiquetaQuien(m.quien, m.autor)}</strong>
                {#if m.hora}<span class="mono">{m.hora}</span>{/if}
              </div>
              <p>{m.texto}</p>
              {#if m.adjunto}
                <div class="adjunto">
                  <Icono nombre="adjunto" />
                  <span><b>{m.adjunto.nombre}</b> · {m.adjunto.detalle}</span>
                </div>
              {/if}
            </li>
          {/each}
        </ol>
      {/if}
    </section>

    <details class="trab-plegable">
      <summary>Ver detalles (hitos, aclaraciones y empresario)</summary>
      <div class="trab-plegable-cuerpo">
        <p class="mono">Hitos</p>
        <ul class="trab-lista">
          {#each trabajo.hitos as h (h.id)}
            <li>{h.numero} · {h.titulo} (${h.monto.toLocaleString('en-US')})</li>
          {/each}
        </ul>

        <p class="mono" style="margin-top:12px">Por aclarar</p>
        <ul class="trab-lista">
          {#each trabajo.contradicciones as c (c)}
            <li>{c}</li>
          {/each}
        </ul>

        <p class="mono" style="margin-top:12px">Empresario</p>
        <p class="emp">
          {trabajo.empresario.nombre} · {trabajo.empresario.calificacion} ★ ({trabajo.empresario.trabajos} trabajos)
        </p>
      </div>
    </details>

    <CajaInstruccion trabajoId={trabajo.id} />
  </div>
{/if}

<style>
  .volver-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 8px 0 0;
    color: var(--tx-2);
    font-size: 13.5px;
    font-weight: 600;
    margin-bottom: 4px;
  }
  .volver-btn:hover { color: var(--tx); }
  .meta-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .badge-est {
    padding: 4px 10px;
    border-radius: 99px;
    font: 600 11.5px var(--mono);
    background: var(--bloque-2);
    color: var(--tx-2);
  }
  .badge-est.curso { background: var(--t-lima-bg); color: var(--t-lima-tx); }
  .badge-est.espera { background: var(--ambar-bg); color: var(--ambar); }

  .resumen-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    margin-bottom: 14px;
  }
  .dato {
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--bloque-2);
    display: grid;
    gap: 4px;
  }
  .dato strong { font-size: 16px; color: var(--t-punt); font-variant-numeric: tabular-nums; }
  .dato strong.tope { color: var(--ambar); }
  .accion-pri { margin-top: 6px; }
  .en-curso-pill {
    min-height: 44px;
    padding: 10px 14px;
    border-radius: 13px;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font-weight: 600;
    font-size: 13.5px;
  }

  .linea-tiempo { margin-top: 18px; }
  .lt-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
  }
  .lt-cab h3 { margin: 0; font-size: 15px; font-weight: 700; }
  .tarjetas-lt {
    list-style: none;
    padding: 0 0 0 14px;
    margin: 0;
    border-left: 2px solid var(--line-2);
    display: grid;
    gap: 10px;
  }
  .card-lt {
    position: relative;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: grid;
    gap: 5px;
  }
  .card-lt::before {
    content: '';
    position: absolute;
    left: -20px;
    top: 16px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--lima);
    border: 2px solid var(--bloque);
  }
  .card-lt.emp::before { background: var(--azul); }
  .card-lt.sistema { background: var(--t-lima-bg); border-color: transparent; }
  .card-lt.sistema::before { background: var(--verde); }
  .card-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
  }
  .card-lt p { margin: 0; font-size: 13.5px; line-height: 1.45; color: var(--tx); }
  .adjunto {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    padding: 6px 10px;
    border-radius: 9px;
    background: var(--bloque);
    font-size: 12px;
    color: var(--tx-2);
  }
  .vacio-lt { margin: 0; color: var(--tx-2); font-size: 13.5px; }
  .emp { margin: 4px 0 0; color: var(--tx-2); }

  @media (max-width: 440px) {
    .resumen-grid { grid-template-columns: 1fr; }
  }
</style>
