<script lang="ts">
  import { irVistaTrabajos } from '$lib/estado';

  type Criterio = { id: string; titulo: string; detalle: string; valor: number };

  let criterios = $state<Criterio[]>([
    { id: 'calidad', titulo: 'Calidad de la entrega', detalle: 'Solidez del sistema y claridad de la documentación', valor: 5 },
    { id: 'plazos', titulo: 'Cumplimiento de plazos', detalle: 'Fechas acordadas en cada uno de los 3 hitos', valor: 5 },
    { id: 'comunicacion', titulo: 'Comunicación y claridad', detalle: 'Respuestas oportunas y acuerdos sin ambigüedad', valor: 4 },
    { id: 'requisitos', titulo: 'Apego al brief original', detalle: 'Cumplimiento de lo acordado antes de empezar', valor: 5 },
  ]);

  let comentario = $state('');
  let publicada = $state(false);

  const promedio = $derived(
    (criterios.reduce((acc, c) => acc + c.valor, 0) / criterios.length).toFixed(1)
  );

  function fijar(idx: number, n: number) {
    criterios[idx].valor = n;
    publicada = false;
  }

  function tecladoEstrella(idx: number, e: KeyboardEvent) {
    const cur = criterios[idx].valor;
    if (e.key === 'ArrowRight' || e.key === 'ArrowUp') {
      e.preventDefault();
      fijar(idx, Math.min(5, cur + 1));
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
      e.preventDefault();
      fijar(idx, Math.max(1, cur - 1));
    }
  }

  function enviar(e: SubmitEvent) {
    e.preventDefault();
    publicada = true;
  }
</script>

<div class="blq">
  <span class="mono">Cierre del trabajo · 3 de 3 hitos aprobados</span>
  <div class="trab-pasos" aria-hidden="true"><span class="h"></span><span class="h"></span><span class="h"></span></div>
  <h2 class="titulo">Califica tu experiencia con Ana Mora</h2>
  <p class="intro-txt">
    Tu calificación se combina con las métricas de plazo y requisitos para actualizar su puntuación Castor.
  </p>

  <div class="trab-grid2">
    <form class="caja" onsubmit={enviar}>
      <span class="mono">Evaluación por criterio</span>

      {#each criterios as c, idx (c.id)}
        <div class="criterio">
          <div>
            <b id={`crit-${c.id}`}>{c.titulo}</b>
            <div class="sub-tx">{c.detalle}</div>
          </div>
          <div class="estrellas" role="radiogroup" aria-labelledby={`crit-${c.id}`}>
            {#each [1, 2, 3, 4, 5] as n (n)}
              <button
                type="button"
                role="radio"
                class="est-btn"
                class:on={n <= c.valor}
                aria-checked={n === c.valor}
                aria-label={`${n} ${n === 1 ? 'estrella' : 'estrellas'} de 5`}
                tabindex={n === c.valor ? 0 : -1}
                onclick={() => fijar(idx, n)}
                onkeydown={(e) => tecladoEstrella(idx, e)}
              >
                ★
              </button>
            {/each}
          </div>
        </div>
      {/each}

      <div class="campo-g">
        <label for="trab-coment" class="mono">Comentario (opcional)</label>
        <textarea
          id="trab-coment"
          class="area"
          rows="3"
          placeholder="Cuenta cómo fue trabajar con Ana Mora y qué resultado obtuviste…"
          bind:value={comentario}
        ></textarea>
      </div>

      <div class="trab-fila" style="margin-top:14px">
        <button type="submit" class="btn btn-pri">Publicar calificación</button>
        <button type="button" class="btn" onclick={() => irVistaTrabajos('perfil')}>Ver perfil del FDE</button>
      </div>

      {#if publicada}
        <div class="trab-aviso ok" role="status" aria-live="polite">
          Calificación registrada en modo ejemplo ({promedio} / 5).
        </div>
      {/if}
    </form>

    <div class="col">
      <div class="caja">
        <div class="fde-row">
          <div class="trab-avatar sm" aria-hidden="true">AM</div>
          <div>
            <span class="mono">Consultor evaluado</span>
            <h3>Ana Mora</h3>
          </div>
        </div>
        <div style="margin-top:14px">
          <span class="mono">Promedio de tu calificación</span>
          <div class="trab-punt" style="font-size:40px;margin-top:4px">{promedio}</div>
        </div>
      </div>

      <div class="caja">
        <span class="mono">Señales automáticas de Castor</span>
        <div class="senal"><div class="trab-fila"><span>Requisitos cumplidos</span><b>50 / 51 (98%)</b></div><div class="trab-barra" aria-hidden="true"><i style="width:98%"></i></div></div>
        <div class="senal"><div class="trab-fila"><span>Hitos a tiempo</span><b>3 / 3 (100%)</b></div><div class="trab-barra" aria-hidden="true"><i style="width:100%"></i></div></div>
        <div class="senal"><div class="trab-fila"><span>Disputas</span><b>0</b></div><div class="trab-barra" aria-hidden="true"><i style="width:100%"></i></div></div>
        <p class="trab-nota">El monto total liberado fue de $1,400.00 en 3 hitos.</p>
      </div>
    </div>
  </div>
</div>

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
  .criterio {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    padding: 11px 0;
    border-bottom: 1px solid var(--line);
    flex-wrap: wrap;
  }
  .criterio:last-of-type { border-bottom: 0; }
  .sub-tx { color: var(--tx-3); font-size: 12.5px; }
  .estrellas { display: inline-flex; gap: 2px; }
  .est-btn {
    width: 34px;
    height: 34px;
    border-radius: 8px;
    font-size: 20px;
    color: var(--tx-3);
    display: grid;
    place-items: center;
  }
  .est-btn:hover { background: var(--hover); color: var(--t-ambar-tx); }
  .est-btn.on { color: var(--ambar); }
  .campo-g { margin-top: 14px; display: flex; flex-direction: column; gap: 6px; }
  .area {
    width: 100%;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--line-2);
    background: var(--bloque);
    color: var(--tx);
    font: inherit;
    resize: vertical;
  }
  .fde-row { display: flex; gap: 10px; align-items: center; }
  .fde-row h3 { margin: 2px 0 0; font-size: 15px; }
  .senal { margin-top: 12px; }
</style>
