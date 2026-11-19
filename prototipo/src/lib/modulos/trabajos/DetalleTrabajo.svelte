<script lang="ts">
  import { aceptarTrabajoActual, irVistaTrabajos, trabajoSeleccionado } from '$lib/estado';

  const trabajo = $derived(trabajoSeleccionado());
  let aceptando = $state(false);
  let aviso = $state<string | null>(null);

  async function aceptar() {
    if (!trabajo || trabajo.estado === 'en_curso' || aceptando) return;
    aceptando = true;
    aviso = null;
    const res = await aceptarTrabajoActual(trabajo.id);
    aceptando = false;
    if (res) {
      aviso = 'Trabajo aceptado. Ahora está en curso y disponible en tu panel de chat e hitos.';
    }
  }
</script>

{#if trabajo}
  <div class="blq">
    <div class="trab-fila" style="margin-bottom:14px">
      <div>
        <span class="mono">{trabajo.sector} · publicado {trabajo.publicado.toLowerCase()}</span>
        <h2 class="titulo">{trabajo.titulo}</h2>
      </div>
      {#if trabajo.estado === 'en_curso'}
        <span class="trab-chip v">En curso</span>
      {:else}
        <span class="trab-chip">Abierto</span>
      {/if}
    </div>

    <div class="trab-grid2">
      <div class="col">
        <div class="caja">
          <span class="mono">Resumen confirmado por el empresario</span>
          <p class="resumen">{trabajo.resumenCompleto}</p>
        </div>

        <div class="caja">
          <span class="mono">Antes de aceptar, ten en cuenta</span>
          <div class="trab-meta">
            {#each trabajo.contradicciones as c (c)}
              <span class="trab-chip a">{c}</span>
            {/each}
            {#each trabajo.fueraDeAlcance as f (f)}
              <span class="trab-chip">{f}</span>
            {/each}
          </div>
        </div>

        <div class="caja">
          <span class="mono">Hitos y pago</span>
          {#each trabajo.hitos as h (h.id)}
            <div class="trab-hito">
              <i
                class="trab-pt"
                class:ok={h.estado === 'aprobado'}
                class:ac={h.estado === 'en_revision'}
                aria-hidden="true"
              ></i>
              <div>
                <b>{h.numero} · {h.titulo}</b>
                <div class="hito-sub">
                  ${h.monto.toLocaleString('en-US')}{h.nota ? ` · ${h.nota}` : ''}
                </div>
              </div>
            </div>
          {/each}
        </div>
      </div>

      <div class="col">
        <div class="caja">
          <span class="mono">Presupuesto</span>
          <div class="trab-punt presupuesto">
            ${trabajo.presupuestoMin.toLocaleString('en-US')} – ${trabajo.presupuestoMax.toLocaleString('en-US')}
          </div>
          <p class="hito-sub">Pago retenido por Castor hasta aprobar cada hito.</p>

          {#if trabajo.estado === 'en_curso'}
            <button
              type="button"
              class="btn btn-pri ancho"
              onclick={() => irVistaTrabajos('chat')}
            >
              Abrir chat e hitos
            </button>
          {:else}
            <button
              type="button"
              class="btn btn-pri ancho"
              disabled={aceptando}
              onclick={aceptar}
            >
              {aceptando ? 'Aceptando…' : 'Aceptar este trabajo'}
            </button>
          {/if}

          <button
            type="button"
            class="btn ancho sec"
            onclick={() => irVistaTrabajos('chat')}
          >
            Hacer una pregunta
          </button>

          {#if aviso}
            <div class="trab-aviso ok" role="status" aria-live="polite">{aviso}</div>
          {/if}
        </div>

        <div class="caja">
          <span class="mono">Empresario</span>
          <h3 class="emp-nombre">{trabajo.empresario.nombre}</h3>
          <p class="estrellas" aria-label="{trabajo.empresario.calificacion} de 5 estrellas, {trabajo.empresario.trabajos} trabajos">
            <span aria-hidden="true">★★★★☆</span>
            <span class="hito-sub">{trabajo.empresario.calificacion} · {trabajo.empresario.trabajos} trabajos</span>
          </p>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .titulo { font-size: 20px; margin-top: 4px; }
  .col { display: flex; flex-direction: column; gap: 12px; }
  .caja {
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .resumen { margin: 8px 0 0; color: var(--tx-2); line-height: 1.5; }
  .hito-sub { color: var(--tx-3); font-size: 12.5px; margin-top: 2px; }
  .presupuesto { font-size: 32px; margin: 6px 0 4px; }
  .ancho { width: 100%; justify-content: center; margin-top: 12px; height: 36px; }
  .sec { margin-top: 8px; }
  .emp-nombre { font-size: 15.5px; margin: 6px 0 4px; }
  .estrellas { margin: 0; color: var(--t-ambar-tx); display: flex; align-items: center; gap: 8px; }
</style>
