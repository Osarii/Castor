<script lang="ts">
  import {
    abrirHojaNuevo,
    abrirTrabajo,
    alternarFijado,
    alternarSector,
    buscarTrabajos,
    cambiarAgrupacion,
    cambiarFiltroEstado,
    estaEnLinea,
    trabajos,
    trabajosFiltrados,
    type FiltroEstadoTrabajo,
    type ModoAgrupacion,
  } from '$lib/estado';
  import type { SectorTrabajo, Trabajo } from '$lib/tipos';
  import Icono from '$lib/ui/Icono.svelte';
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';

  const SECTORES: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística', 'Servicios'];
  const ESTADOS: readonly { id: FiltroEstadoTrabajo; etiqueta: string }[] = [
    { id: 'todos', etiqueta: 'Todos' },
    { id: 'esperando', etiqueta: 'Esperando' },
    { id: 'pausado', etiqueta: 'Pausados' },
    { id: 'en_curso', etiqueta: 'En curso' },
    { id: 'abierto', etiqueta: 'Abiertos' },
  ];
  const AGRUPACIONES: readonly { id: ModoAgrupacion; etiqueta: string }[] = [
    { id: 'estado', etiqueta: 'Fijados y activos' },
    { id: 'sector', etiqueta: 'Por sector' },
    { id: 'ninguno', etiqueta: 'Sin agrupar' },
  ];

  const lista = $derived(trabajosFiltrados());

  const grupos = $derived.by(() => {
    if (trabajos.agruparPor === 'ninguno') {
      return [{ titulo: 'Todos los trabajos', items: lista }];
    }
    if (trabajos.agruparPor === 'sector') {
      const mapa = new Map<string, Trabajo[]>();
      for (const t of lista) {
        const arr = mapa.get(t.sector) ?? [];
        arr.push(t);
        mapa.set(t.sector, arr);
      }
      return Array.from(mapa.entries()).map(([titulo, items]) => ({ titulo, items }));
    }
    const fijados = lista.filter((t) => t.fijado);
    const activos = lista.filter((t) => !t.fijado);
    const res: { titulo: string; items: Trabajo[] }[] = [];
    if (fijados.length > 0) res.push({ titulo: 'Fijados', items: fijados });
    if (activos.length > 0) res.push({ titulo: 'Activos', items: activos });
    return res;
  });

  function clasePunto(t: Trabajo): string {
    if (t.esperandoFde || t.estado === 'pausado') return 'esperando';
    if (t.estado === 'en_curso') return 'activo';
    return 'abierto';
  }

  function contadorDerecha(t: Trabajo): string {
    const hechos = t.hitos.filter((h) => h.estado === 'aprobado').length;
    return `${hechos}/${t.hitos.length}`;
  }
</script>

<div class="trab-hoja">
  <div class="cab-lista">
    <div>
      <span class="mono">Sincronizado con Supabase</span>
      <h2 class="trab-h2">Trabajos</h2>
    </div>
    <button
      type="button"
      class="btn-nuevo"
      disabled={!estaEnLinea()}
      onclick={abrirHojaNuevo}
    >
      <Icono nombre="mas" />Nuevo
    </button>
  </div>

  <div class="controles">
    <div class="buscar-wrap">
      <Icono nombre="buscar" />
      <label for="trab-buscar" class="sr-only">Buscar trabajo por cliente, tema o sector</label>
      <input
        id="trab-buscar"
        class="buscar"
        type="search"
        placeholder="Buscar por cliente, tema o sector…"
        value={trabajos.busqueda}
        oninput={(e) => buscarTrabajos((e.currentTarget as HTMLInputElement).value)}
      />
    </div>

    <div class="barra-filtros">
      <div class="chips" role="group" aria-label="Filtrar por estado">
        {#each ESTADOS as est (est.id)}
          <button
            type="button"
            class="chip"
            aria-pressed={trabajos.filtroEstado === est.id}
            onclick={() => cambiarFiltroEstado(est.id)}
          >
            {est.etiqueta}
          </button>
        {/each}
      </div>

      <label class="agrupar">
        <Icono nombre="ordenar" />
        <span class="sr-only">Agrupar trabajos</span>
        <select
          value={trabajos.agruparPor}
          onchange={(e) => cambiarAgrupacion((e.currentTarget as HTMLSelectElement).value as ModoAgrupacion)}
        >
          {#each AGRUPACIONES as ag (ag.id)}
            <option value={ag.id}>{ag.etiqueta}</option>
          {/each}
        </select>
      </label>
    </div>

    <div class="chips" role="group" aria-label="Filtrar por sector">
      {#each SECTORES as sector (sector)}
        <button
          type="button"
          class="chip chip-sec"
          aria-pressed={trabajos.sectorActivo === sector}
          onclick={() => alternarSector(sector)}
        >
          {sector}
        </button>
      {/each}
    </div>
  </div>

  {#if !trabajos.cargado}
    <p class="vacio">Cargando trabajos…</p>
  {:else if lista.length === 0}
    <p class="vacio">Aún no hay trabajos.</p>
  {:else}
    <div class="secciones">
      {#each grupos as grupo (grupo.titulo)}
        <section class="seccion" aria-label={grupo.titulo}>
          <div class="sec-cab">
            <span class="mono">{grupo.titulo}</span>
            <span class="mono">{grupo.items.length}</span>
          </div>

          <div class="filas">
            {#each grupo.items as t (t.id)}
              <div class="fila">
                <button type="button" class="fila-btn" onclick={() => abrirTrabajo(t.id)}>
                  <i class="punto-estado {clasePunto(t)}" aria-hidden="true"></i>
                  <span class="fila-txt">
                    <strong>{tituloCorto(t.titulo) || t.titulo}</strong>
                    <span class="fila-sub">
                      {etiquetaEmpresario(t.empresario.nombre, t.empresario.negocio)} · {etiquetaEstadoTrabajo(t.estadoDb ?? t.estado)}
                    </span>
                  </span>
                  <span class="fila-der">
                    <span class="cont mono" title="Hitos completados">{contadorDerecha(t)}</span>
                    <span class="encaje">{t.encaje}%</span>
                  </span>
                </button>
                <button
                  type="button"
                  class="btn-fijar"
                  class:fijado={t.fijado}
                  aria-label={t.fijado ? `Quitar de fijados: ${t.titulo}` : `Fijar arriba: ${t.titulo}`}
                  aria-pressed={Boolean(t.fijado)}
                  onclick={() => alternarFijado(t.id)}
                >
                  <Icono nombre="fijar" />
                </button>
              </div>
            {/each}
          </div>
        </section>
      {/each}
    </div>
  {/if}
</div>

<style>
  .cab-lista {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 10px;
  }
  .btn-nuevo {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 14px;
    border-radius: 12px;
    background: var(--pri);
    color: var(--sobre-pri);
    font-weight: 600;
    font-size: 0.84375rem;
    flex: none;
    box-shadow: 0 4px 16px color-mix(in srgb, var(--pri) 30%, transparent);
  }
  .btn-nuevo:hover { filter: brightness(1.08); }
  .btn-nuevo:disabled { opacity: 0.55; cursor: not-allowed; }

  .controles { display: grid; gap: 10px; margin: 12px 0 16px; }
  .buscar-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }
  .buscar-wrap :global(.ic) {
    position: absolute;
    left: 12px;
    color: var(--txt3);
    pointer-events: none;
  }
  .buscar {
    width: 100%;
    min-height: 44px;
    padding: 0 14px 0 38px;
    border-radius: 12px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
  }
  .buscar::placeholder { color: var(--txt3); }

  .barra-filtros {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .chips { display: flex; gap: 6px; flex-wrap: wrap; }
  .chip {
    min-height: 44px;
    padding: 0 12px;
    border-radius: 99px;
    background: var(--panel);
    color: var(--txt2);
    font-size: 0.8125rem;
    font-weight: 500;
    border: 1px solid var(--linea);
  }
  .chip[aria-pressed='true'] {
    background: var(--sel);
    color: var(--pri-t);
    border-color: var(--pri-t);
    font-weight: 600;
  }
  .agrupar {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 10px;
    border-radius: 11px;
    background: var(--panel);
    border: 1px solid var(--linea);
    color: var(--txt2);
  }
  .agrupar select {
    background: transparent;
    border: 0;
    color: var(--txt);
    font: inherit;
    font-size: 0.8125rem;
    min-height: 40px;
  }

  .secciones { display: grid; gap: 16px; }
  .sec-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    color: var(--txt3);
    margin-bottom: 8px;
    padding: 0 2px;
  }
  .filas { display: grid; gap: 8px; }
  .fila {
    display: flex;
    align-items: stretch;
    border-radius: 15px;
    background: var(--panel);
    border: 1px solid var(--linea);
    overflow: hidden;
    transition: border-color 0.16s, background-color 0.16s;
  }
  .fila:hover { border-color: var(--linea2); }
  .fila-btn {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 12px 10px 12px 14px;
    text-align: left;
    min-height: 62px;
  }
  .fila-txt { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .fila-txt strong {
    font-size: 0.90625rem;
    font-weight: 700;
    line-height: 1.25;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
  .fila-sub {
    font-size: 0.78125rem;
    color: var(--txt3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fila-der {
    display: grid;
    justify-items: end;
    gap: 3px;
    flex: none;
  }
  .cont {
    padding: 2px 7px;
    border-radius: 7px;
    background: var(--panel);
    color: var(--txt2);
    border: 1px solid var(--linea);
  }
  .encaje { font: 600 0.6875rem var(--mono); color: var(--pri-t); }
  .btn-fijar {
    width: 44px;
    min-height: 44px;
    display: grid;
    place-items: center;
    color: var(--txt3);
    border-left: 1px solid var(--linea);
    flex: none;
  }
  .btn-fijar:hover { background: var(--hover); color: var(--txt); }
  .btn-fijar.fijado { color: var(--pri-t); background: var(--sel); }
  .vacio { color: var(--txt2); margin: 12px 0 0; text-align: center; }
</style>
