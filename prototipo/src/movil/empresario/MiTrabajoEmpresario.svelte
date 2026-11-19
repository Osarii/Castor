<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { EstadoTrabajoDb } from '../datos/tipos';
  import {
    aceptarPropuestaEmpresario,
    empresario,
    resolverAvisoEmpresario,
    seleccionarTrabajoEmpresario,
    trabajoActivoEmpresario,
  } from '../estado/empresario.svelte';

  let { oncontar }: { oncontar: () => void } = $props();

  const ETAPAS: readonly { id: EstadoTrabajoDb; etiqueta: string }[] = [
    { id: 'recibido', etiqueta: 'Recibido' },
    { id: 'revision', etiqueta: 'En revisión' },
    { id: 'propuesta', etiqueta: 'Propuesta' },
    { id: 'aceptado', etiqueta: 'Aceptado' },
    { id: 'en_marcha', etiqueta: 'En marcha' },
    { id: 'pausado', etiqueta: 'Pausado' },
  ];

  const activo = $derived(trabajoActivoEmpresario());
  const indiceActual = $derived(
    activo ? Math.max(0, ETAPAS.findIndex((e) => e.id === activo.estado)) : 0
  );
  const pendientes = $derived(empresario.avisos.filter((a) => !a.resuelto));

  function horaCorta(iso: string): string {
    try {
      return new Date(iso).toLocaleDateString('es', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
    } catch {
      return '';
    }
  }
</script>

<div class="mi-trabajo">
  {#if empresario.trabajos.length === 0}
    <section class="movil-card vacio">
      <span class="mono">Mi trabajo</span>
      <h1 class="movil-h1">Aún no tienes trabajos</h1>
      <p class="movil-sub">
        Cuéntanos qué necesitas resolver en tu negocio y aquí podrás seguir cada paso.
      </p>
      <button type="button" class="movil-cta" style="margin-top:14px" onclick={oncontar}>
        <Icono nombre="mic" />Contar mi problema
      </button>
    </section>
  {:else if activo}
    {#if empresario.trabajos.length > 1}
      <div class="selector" role="tablist" aria-label="Tus trabajos">
        {#each empresario.trabajos as t (t.id)}
          <button
            type="button"
            role="tab"
            aria-selected={t.id === activo.id}
            class="sel-btn"
            onclick={() => void seleccionarTrabajoEmpresario(t.id)}
          >
            {t.titulo}
          </button>
        {/each}
      </div>
    {/if}

    <section class="movil-card">
      <span class="mono">Avance actual</span>
      <h1 class="movil-h1">{activo.titulo}</h1>
      <p class="resumen-box">{activo.resumen}</p>

      <ol class="linea-etapas" aria-label="Avance de tu trabajo">
        {#each ETAPAS as et, i (et.id)}
          <li
            class="etapa-item"
            class:hecha={i < indiceActual || activo.estado === 'terminado'}
            class:actual={i === indiceActual && activo.estado !== 'terminado'}
            aria-current={i === indiceActual ? 'step' : undefined}
          >
            <span class="bolita" aria-hidden="true">
              {i < indiceActual || activo.estado === 'terminado' ? '✓' : i + 1}
            </span>
            <span>{et.etiqueta}</span>
          </li>
        {/each}
      </ol>

      {#if activo.estado === 'propuesta'}
        <button
          type="button"
          class="movil-cta"
          onclick={() => void aceptarPropuestaEmpresario(activo.id)}
        >
          <Icono nombre="hecho" />Aceptar propuesta
        </button>
      {/if}

      {#if empresario.confirmacionPropuesta}
        <div class="confirmacion" role="status" aria-live="polite">
          <Icono nombre="hecho" />
          <p>{empresario.confirmacionPropuesta}</p>
        </div>
      {/if}

      {#if empresario.eventos.length > 0}
        <div class="eventos-sec">
          <span class="mono">Línea de tiempo</span>
          <ol class="lista-ev">
            {#each empresario.eventos as ev (ev.id)}
              <li>
                <div class="ev-top">
                  <strong>{ev.tipo}</strong>
                  <span class="mono">{horaCorta(ev.creado)}</span>
                </div>
                <p>{ev.texto}</p>
              </li>
            {/each}
          </ol>
        </div>
      {/if}
    </section>
  {/if}

  <section class="movil-card" aria-label="Avisos y decisiones">
    <div class="av-cab">
      <div>
        <span class="mono">Tus decisiones</span>
        <h2>Avisos del proyecto</h2>
      </div>
      <span class="badge-av mono">{pendientes.length} pendientes</span>
    </div>

    {#if pendientes.length === 0}
      <p class="todo-ok">Todo al día. No tienes avisos pendientes.</p>
    {:else}
      <div class="lista-av">
        {#each pendientes as av (av.id)}
          <article class="card-av">
            <div class="card-top">
              <strong>{av.titulo}</strong>
              <span class="mono">{horaCorta(av.creado)}</span>
            </div>
            {#if av.detalle}<p>{av.detalle}</p>{/if}
            <button
              type="button"
              class="movil-cta btn-sm"
              onclick={() => void resolverAvisoEmpresario(av.id)}
            >
              Marcar como resuelto
            </button>
          </article>
        {/each}
      </div>
    {/if}
  </section>
</div>

<style>
  .mi-trabajo { display: grid; gap: 12px; }
  .vacio { display: grid; gap: 6px; }
  .selector { display: flex; gap: 6px; overflow-x: auto; padding-bottom: 2px; }
  .sel-btn {
    min-height: 44px;
    padding: 0 12px;
    border-radius: 12px;
    background: var(--bloque);
    border: 1px solid var(--line);
    color: var(--tx-2);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  .sel-btn[aria-selected='true'] {
    background: rgba(124, 179, 66, 0.18);
    color: var(--verde);
    border-color: var(--lima);
  }
  .resumen-box {
    margin: 8px 0 12px;
    padding: 12px;
    border-radius: 13px;
    background: var(--bloque-2);
    font-size: 13.5px;
    line-height: 1.45;
    color: var(--tx-2);
  }
  .linea-etapas { list-style: none; padding: 0; margin: 0 0 14px; display: grid; gap: 8px; }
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
  .etapa-item.actual { background: rgba(124, 179, 66, 0.18); color: var(--verde); font-weight: 700; }
  :global([data-theme='dark']) .etapa-item.actual { color: var(--ac); }
  .bolita {
    width: 24px; height: 24px; border-radius: 50%;
    background: var(--bloque); border: 1px solid var(--line-2);
    display: grid; place-items: center; font-size: 12px; font-weight: 700; flex: none;
  }
  .etapa-item.hecha .bolita { background: var(--lima); color: var(--ac-on); border-color: transparent; }
  .etapa-item.actual .bolita { border: 2px solid var(--lima); }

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

  .eventos-sec { margin-top: 16px; display: grid; gap: 8px; }
  .lista-ev { list-style: none; padding: 0; margin: 0; display: grid; gap: 8px; }
  .lista-ev li {
    padding: 10px 12px;
    border-radius: 12px;
    background: var(--bloque-2);
    border: 1px solid var(--line);
    display: grid;
    gap: 4px;
  }
  .ev-top { display: flex; justify-content: space-between; gap: 8px; font-size: 12.5px; }
  .lista-ev p { margin: 0; font-size: 13.5px; color: var(--tx-2); }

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
  .card-av p { margin: 0; font-size: 13.5px; color: var(--tx-2); }
  .btn-sm { min-height: 44px; font-size: 13.5px; }
</style>
