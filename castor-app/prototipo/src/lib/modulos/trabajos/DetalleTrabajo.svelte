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
      aviso = `Listo. «${res.titulo}» pasó a tus trabajos en curso.`;
    }
  }
</script>

{#if trabajo}
  <div class="trab-hoja">
    <span class="mono">{trabajo.sector} · encaje {trabajo.encaje}%</span>
    <h2 class="trab-h2">{trabajo.titulo}</h2>
    <p class="trab-guia">{trabajo.resumenCorto}</p>

    <div class="precio-box">
      <span class="mono">Presupuesto en custodia</span>
      <div class="precio">
        ${trabajo.presupuestoMin.toLocaleString('en-US')} – ${trabajo.presupuestoMax.toLocaleString('en-US')}
      </div>
    </div>

    <div class="trab-acciones">
      {#if trabajo.estado === 'en_curso'}
        <button type="button" class="trab-cta" onclick={() => irVistaTrabajos('perfil')}>
          Ver mi perfil FDE
        </button>
      {:else}
        <button type="button" class="trab-cta" disabled={aceptando} onclick={aceptar}>
          {aceptando ? 'Aceptando…' : 'Aceptar'}
        </button>
      {/if}
      <button type="button" class="trab-link" onclick={() => irVistaTrabajos('tablero')}>
        Volver a trabajos
      </button>
    </div>

    {#if aviso}
      <p class="trab-ok" role="status" aria-live="polite">{aviso}</p>
    {/if}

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
  </div>
{/if}

<style>
  .precio-box {
    padding: 14px 16px;
    border-radius: 14px;
    background: var(--bloque-2);
  }
  .precio {
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.03em;
    color: var(--t-punt);
    margin-top: 2px;
    font-variant-numeric: tabular-nums;
  }
  .emp { margin: 4px 0 0; color: var(--tx-2); }
</style>
