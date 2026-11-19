<script lang="ts">
  import { irVistaTrabajos } from '$lib/estado';

  const barras = Array.from({ length: 56 }, (_, i) =>
    Math.round(8 + Math.abs(Math.sin(i * 0.45) * Math.cos(i * 0.13)) * 42)
  );
  let grabando = $state(true);
</script>

<div class="blq">
  <span class="mono">Nuevo trabajo · paso 1 de 3</span>
  <div class="trab-pasos" aria-hidden="true"><span class="h"></span><span></span><span></span></div>
  <h2 class="titulo">Cuéntanos qué te está costando trabajo</h2>
  <p class="intro-txt">
    Habla como si se lo contaras a un colega. Castor lo convierte en un resumen y tú lo confirmas antes de publicar.
  </p>

  <div class="trab-grid2">
    <div class="caja">
      <div class="trab-fila">
        <h3>Tu audio</h3>
        <span class="trab-chip" class:v={grabando}>{grabando ? 'Grabando · 01:42' : 'En pausa · 01:42'}</span>
      </div>
      <div class="onda" aria-hidden="true">
        {#each barras as altura, idx (idx)}
          <i style:height={`${altura}px`}></i>
        {/each}
      </div>
      <div class="trab-fila">
        <button type="button" class="btn btn-pri" onclick={() => (grabando = !grabando)}>
          {grabando ? 'Detener' : 'Reanudar'}
        </button>
        <button type="button" class="btn" onclick={() => irVistaTrabajos('estados')}>
          Subir un archivo
        </button>
      </div>
      <p class="trab-nota">
        Tu audio completo no se comparte. Los consultores solo ven el resumen que tú apruebes.
      </p>
    </div>

    <div class="caja">
      <span class="mono">Lo que Castor entendió</span>
      <h3 class="sub-h3">Ferretería · inventario y ventas</h3>
      <p class="desc">
        Al cobrar una venta, la cantidad debe descontarse del inventario sin anotarla después.
      </p>
      <div class="trab-meta">
        <span class="trab-chip v">51 requisitos</span>
        <span class="trab-chip a">2 por aclarar</span>
      </div>
      <p class="duda">¿Cuál es el plazo de crédito de cada cuenta?</p>
      <button type="button" class="btn btn-pri ancho" onclick={() => irVistaTrabajos('detalle')}>
        Revisar y publicar
      </button>
    </div>
  </div>
</div>

<style>
  .titulo { font-size: 20px; margin: 0 0 6px; }
  .intro-txt { color: var(--tx-2); margin: 0 0 18px; }
  .caja {
    background: var(--bloque-2);
    border-radius: var(--r-md);
    padding: 16px;
    border: 1px solid var(--line);
  }
  .caja h3 { margin: 0; font-size: 15.5px; }
  .sub-h3 { margin: 8px 0 6px !important; }
  .desc { color: var(--tx-2); font-size: 13.5px; margin: 0; }
  .duda { margin: 12px 0 0; font-size: 13px; color: var(--t-ambar-tx); }
  .ancho { width: 100%; justify-content: center; margin-top: 14px; height: 36px; }
  .onda {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 54px;
    margin: 16px 0;
    overflow: hidden;
  }
  .onda i {
    flex: 1 1 0;
    min-width: 1px;
    max-width: 4px;
    border-radius: 3px;
    background: var(--lima);
    display: block;
  }
</style>
