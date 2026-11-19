<script lang="ts">
  import { aprobarHitoLocal, irVistaTrabajos, trabajoSeleccionado } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';

  const trabajo = $derived(trabajoSeleccionado());
  const hito = $derived(
    trabajo?.hitos.find((h) => h.estado === 'en_revision') ?? trabajo?.hitos[0] ?? null
  );
  const restante = $derived(
    trabajo && hito
      ? trabajo.hitos.filter((h) => h.id !== hito.id).reduce((acc, x) => acc + x.monto, 0)
      : 0
  );

  let confirmado = $state(false);
  let aviso = $state<{ tipo: 'ok' | 'warn'; texto: string } | null>(null);

  function liberar() {
    if (!trabajo || !hito) return;
    if (!confirmado) {
      aviso = { tipo: 'warn', texto: 'Marca la casilla de confirmación antes de liberar el pago.' };
      return;
    }
    aprobarHitoLocal(trabajo.id, hito.id);
    aviso = {
      tipo: 'ok',
      texto: `Hito ${hito.numero} aprobado en modo ejemplo. Se liberaron $${hito.monto}.00 a Ana Mora.`,
    };
  }
</script>

{#if trabajo && hito}
  <div class="blq">
    <span class="mono">Aprobación de hito · {hito.numero} de {trabajo.hitos.length}</span>
    <div class="trab-pasos" aria-hidden="true"><span class="h"></span><span></span><span></span></div>
    <h2 class="titulo">Aprobar hito y liberar pago</h2>
    <p class="intro-txt">
      Revisa los entregables de Ana Mora antes de liberar el monto retenido en custodia por Castor.
    </p>

    <div class="trab-grid2">
      <div class="col">
        <div class="caja">
          <div class="trab-fila">
            <span class="mono">Hito {hito.numero} · {hito.titulo}</span>
            <span class="trab-chip v">
              {hito.estado === 'aprobado' ? 'Aprobado' : 'Entregado a tiempo'}
            </span>
          </div>
          <h3 class="sub-h3">Entregables incluidos</h3>
          <ul class="lista-check">
            {#each hito.entregables ?? ['Entregable principal revisado conforme al brief.'] as item (item)}
              <li>
                <span class="check-ic" aria-hidden="true"><Icono nombre="check" /></span>
                <span>{item}</span>
              </li>
            {/each}
          </ul>

          {#if hito.archivo}
            <div class="adjunto">
              <div>
                <b>{hito.archivo.nombre}</b>
                <div class="sub-tx">{hito.archivo.detalle}</div>
              </div>
              <button type="button" class="btn-ic" aria-label={`Vista previa de ${hito.archivo.nombre}`}>
                <Icono nombre="ojo" />
              </button>
            </div>
          {/if}
        </div>

        <div class="caja">
          <span class="mono">Confirmación del empresario</span>
          <label class="casilla" for="trab-conf-hito">
            <input id="trab-conf-hito" type="checkbox" bind:checked={confirmado} />
            <span>Confirmo que revisé los entregables del Hito {hito.numero} y autorizo liberar el pago a Ana Mora.</span>
          </label>
          <p class="sub-tx">Al confirmar, el dinero sale de custodia y se habilita el siguiente hito (simulación local).</p>
        </div>
      </div>

      <div class="caja">
        <span class="mono">Resumen del monto</span>
        <div class="trab-punt monto">${hito.monto.toLocaleString('en-US')}.00</div>
        <p class="sub-tx">USD · retenido en custodia Castor</p>

        <div class="filas">
          <div class="fila-m"><span>Hito {hito.numero} · {hito.titulo}</span><span>${hito.monto}.00</span></div>
          <div class="fila-m"><span>Comisión de custodia (piloto)</span><span>$0.00</span></div>
          <div class="fila-m total"><span>Total a liberar a Ana Mora</span><span>${hito.monto}.00</span></div>
          <div class="fila-m"><span class="sub-tx">Restante en custodia</span><span class="sub-tx">${restante.toLocaleString('en-US')}.00</span></div>
        </div>

        <button
          type="button"
          class="btn btn-pri ancho"
          disabled={hito.estado === 'aprobado'}
          onclick={liberar}
        >
          {hito.estado === 'aprobado' ? 'Hito aprobado' : `Aprobar y liberar $${hito.monto}.00`}
        </button>

        <button
          type="button"
          class="btn ancho sec"
          onclick={() => (aviso = { tipo: 'warn', texto: 'Solicitud de ajustes abierta. Detalla los cambios en el chat.' })}
        >
          Solicitar ajustes
        </button>

        {#if aviso}
          <div class="trab-aviso" class:ok={aviso.tipo === 'ok'} class:warn={aviso.tipo === 'warn'} role="status" aria-live="polite">
            {aviso.texto}
          </div>
        {/if}

        {#if hito.estado === 'aprobado'}
          <button type="button" class="btn ancho sec" onclick={() => irVistaTrabajos('calificar')}>
            Ir a calificar el cierre
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .titulo { font-size: 20px; margin: 0 0 6px; }
  .intro-txt { color: var(--tx-2); margin: 0 0 18px; }
  .col { display: flex; flex-direction: column; gap: 12px; }
  .caja {
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .sub-h3 { font-size: 15px; margin: 10px 0 8px; }
  .sub-tx { color: var(--tx-3); font-size: 12.5px; margin: 4px 0 0; }
  .lista-check { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; }
  .lista-check li { display: flex; gap: 8px; align-items: flex-start; font-size: 13.5px; }
  .check-ic {
    width: 19px;
    height: 19px;
    border-radius: 50%;
    background: var(--t-lima-bg);
    color: var(--t-lima-tx);
    display: grid;
    place-items: center;
    flex: none;
  }
  .check-ic :global(.ic) { width: 12px; height: 12px; }
  .adjunto {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin-top: 12px;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--bloque);
    border: 1px solid var(--line);
  }
  .casilla { display: flex; gap: 10px; align-items: flex-start; margin-top: 10px; cursor: pointer; font-size: 13.5px; }
  .casilla input { width: 18px; height: 18px; margin-top: 2px; accent-color: var(--medio); flex: none; }
  .monto { font-size: 38px; margin: 6px 0 2px; }
  .filas { margin-top: 12px; }
  .fila-m {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    padding: 9px 0;
    border-bottom: 1px solid var(--line);
    font-size: 13.5px;
  }
  .fila-m:last-child { border-bottom: 0; }
  .fila-m.total { font-weight: 700; }
  .ancho { width: 100%; justify-content: center; margin-top: 14px; height: 36px; }
  .sec { margin-top: 8px; }
</style>
