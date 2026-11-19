<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import {
    aceptarPropuestaEmpresario,
    empresario,
    resolverAvisoEmpresario,
    type EtapaTrabajoEmpresario,
  } from '../estado/empresario.svelte';

  const ETAPAS: readonly { id: EtapaTrabajoEmpresario; etiqueta: string }[] = [
    { id: 'recibido', etiqueta: 'Recibido' },
    { id: 'en_revision', etiqueta: 'En revisión' },
    { id: 'propuesta', etiqueta: 'Propuesta' },
    { id: 'aceptado', etiqueta: 'Aceptado' },
    { id: 'en_marcha', etiqueta: 'En marcha' },
  ];

  const indiceActual = $derived(ETAPAS.findIndex((e) => e.id === empresario.trabajo.etapa));
  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto));
  const resueltos = $derived(empresario.avisos.filter((a) => a.resuelto));
</script>

<div class="mi-trabajo">
  <section class="movil-card">
    <span class="mono">{empresario.trabajo.enviadoHace}</span>
    <h1 class="movil-h1">{empresario.trabajo.titulo}</h1>
    <p class="movil-sub">{empresario.trabajo.consultor}</p>

    <ol class="linea-etapas" aria-label="Avance de tu trabajo">
      {#each ETAPAS as et, i (et.id)}
        <li
          class="etapa-item"
          class:hecha={i < indiceActual}
          class:actual={i === indiceActual}
          aria-current={i === indiceActual ? 'step' : undefined}
        >
          <span class="bolita" aria-hidden="true">{i < indiceActual ? '✓' : i + 1}</span>
          <span>{et.etiqueta}</span>
        </li>
      {/each}
    </ol>

    <p class="resumen-box">{empresario.trabajo.resumen}</p>
    <p class="presu-box">{empresario.trabajo.presupuesto}</p>

    {#if empresario.trabajo.etapa === 'propuesta'}
      <button type="button" class="movil-cta" onclick={aceptarPropuestaEmpresario}>
        <Icono nombre="hecho" />Aceptar propuesta
      </button>
    {/if}

    {#if empresario.trabajo.confirmacion}
      <div class="confirmacion" role="status" aria-live="polite">
        <Icono nombre="hecho" />
        <p>{empresario.trabajo.confirmacion}</p>
      </div>
    {/if}
  </section>

  <section class="movil-card" aria-label="Avisos y decisiones">
    <div class="av-cab">
      <div>
        <span class="mono">Tus decisiones</span>
        <h2>Avisos del proyecto</h2>
      </div>
      <span class="badge-av mono">{pendientes.length} pendientes</span>
    </div>

    {#if pendientes.length === 0}
      <p class="todo-ok">Todo al día. No tienes decisiones pendientes.</p>
    {:else}
      <div class="lista-av">
        {#each pendientes as av (av.id)}
          <article class="card-av">
            <div class="card-top">
              <strong>{av.titulo}</strong>
              <span class="mono">{av.cuando}</span>
            </div>
            <p>{av.detalle}</p>
            <div class="acc-2">
              {#each av.acciones.slice(0, 2) as ac (ac.id)}
                <button
                  type="button"
                  class={ac.primaria ? 'movil-cta btn-sm' : 'movil-sec btn-sm'}
                  onclick={() => resolverAvisoEmpresario(av.id, ac.id)}
                >
                  {ac.etiqueta}
                </button>
              {/each}
            </div>
          </article>
        {/each}
      </div>
    {/if}

    {#if resueltos.length > 0}
      <div class="resueltos">
        <span class="mono">Respondidos</span>
        <ul>
          {#each resueltos as r (r.id)}
            <li>
              <strong>{r.titulo}</strong>
              <small>{r.resolucion}</small>
            </li>
          {/each}
        </ul>
      </div>
    {/if}
  </section>
</div>

<style>
  .mi-trabajo { display: grid; gap: 12px; }
  .linea-etapas {
    list-style: none;
    padding: 0;
    margin: 14px 0;
    display: grid;
    gap: 8px;
  }
  .etapa-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 12px;
    background: var(--bloque-2);
    color: var(--tx-3);
    font-size: 13.5px;
    font-weight: 500;
  }
  .etapa-item.hecha { color: var(--tx); }
  .etapa-item.actual {
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    font-weight: 700;
  }
  :global([data-theme='dark']) .etapa-item.actual { color: var(--ac); }
  .bolita {
    width: 24px; height: 24px; border-radius: 50%;
    background: var(--bloque); border: 1px solid var(--line-2);
    display: grid; place-items: center; font-size: 12px; font-weight: 700; flex: none;
  }
  .etapa-item.hecha .bolita { background: var(--lima); color: var(--ac-on); border-color: transparent; }
  .etapa-item.actual .bolita { border: 2px solid var(--lima); }

  .resumen-box {
    margin: 0 0 8px;
    padding: 12px;
    border-radius: 13px;
    background: var(--bloque-2);
    font-size: 13.5px;
    line-height: 1.45;
    color: var(--tx-2);
  }
  .presu-box { margin: 0 0 12px; font-weight: 700; font-size: 14px; color: var(--ac); }

  .confirmacion {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 14px;
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    display: flex;
    align-items: flex-start;
    gap: 10px;
    font-size: 13.5px;
    font-weight: 600;
  }
  :global([data-theme='dark']) .confirmacion { color: var(--ac); }
  .confirmacion p { margin: 0; }

  .av-cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; margin-bottom: 12px; }
  .av-cab h2 { margin: 2px 0 0; font-size: 17px; }
  .badge-av {
    padding: 4px 10px; border-radius: 99px;
    background: var(--ambar-bg); color: var(--ambar); font-weight: 600;
  }
  .todo-ok { margin: 0; color: var(--tx-2); font-size: 13.5px; }
  .lista-av { display: grid; gap: 10px; }
  .card-av {
    padding: 14px; border-radius: 14px;
    background: var(--bloque-2); border: 1px solid var(--line);
    display: grid; gap: 8px;
  }
  .card-top { display: flex; justify-content: space-between; gap: 8px; align-items: baseline; }
  .card-av p { margin: 0; font-size: 13.5px; color: var(--tx-2); line-height: 1.45; }
  .acc-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .btn-sm { min-height: 44px; font-size: 13px; padding: 0 10px; }

  .resueltos { margin-top: 14px; padding-top: 12px; border-top: 1px solid var(--line); display: grid; gap: 6px; }
  .resueltos ul { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; }
  .resueltos li {
    padding: 10px 12px; border-radius: 11px; background: var(--bloque-2);
    display: grid; gap: 2px; font-size: 13px;
  }
  .resueltos small { color: var(--tx-3); font-size: 12px; }

  @media (max-width: 390px) {
    .acc-2 { grid-template-columns: 1fr; }
  }
</style>
