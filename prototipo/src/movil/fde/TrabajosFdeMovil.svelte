<script lang="ts">
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { fde, trabajosFiltradosFde, type FiltroEstadoFde } from '../estado/fde.svelte';

  let { onabrir }: { onabrir: (id: string) => void } = $props();
  const filtros: { id: FiltroEstadoFde; etiqueta: string }[] = [
    { id: 'todos', etiqueta: 'Todos' }, { id: 'en_marcha', etiqueta: 'En marcha' },
    { id: 'propuesta', etiqueta: 'Propuesta' }, { id: 'terminado', etiqueta: 'Terminado' },
    { id: 'recibido', etiqueta: 'Recibido' }, { id: 'revision', etiqueta: 'Revisión' },
    { id: 'aceptado', etiqueta: 'Aceptado' }, { id: 'pausado', etiqueta: 'Pausado' },
  ];
  const lista = $derived(trabajosFiltradosFde());
</script>

<div class="trabajos-fde">
  <h1 class="movil-h1">Trabajos</h1>
  <label class="buscar">Buscar
    <input type="search" placeholder="Cliente o título" bind:value={fde.busqueda} />
  </label>
  <div class="filtros" role="group" aria-label="Filtrar trabajos">
    {#each filtros as filtro (filtro.id)}
      <button type="button" class="chip" aria-pressed={fde.filtroEstado === filtro.id} onclick={() => (fde.filtroEstado = filtro.id)}>{filtro.etiqueta}</button>
    {/each}
  </div>
  <div class="grupo">
    {#if fde.cargando}
      <p class="vacio">Cargando trabajos…</p>
    {:else if lista.length === 0}
      <p class="vacio">No hay trabajos que coincidan con la búsqueda.</p>
    {:else}
      {#each lista as trabajo (trabajo.id)}
        <button type="button" class="fila" onclick={() => onabrir(trabajo.id)}>
          <span class="inicial" aria-hidden="true">{(trabajo.empresario_negocio || trabajo.titulo).charAt(0).toUpperCase()}</span>
          <span class="texto"><strong>{tituloCorto(trabajo.titulo) || trabajo.titulo}</strong><small>{etiquetaEmpresario(trabajo.empresario_nombre, trabajo.empresario_negocio)}</small></span>
          <span class="estado">{etiquetaEstadoTrabajo(trabajo.estado)}</span>
        </button>
      {/each}
    {/if}
  </div>
</div>

<style>
  .trabajos-fde { display: grid; gap: 14px; }
  .buscar { display: grid; gap: 7px; color: var(--m-suave); font-size: 0.8125rem; }
  .buscar input { width: 100%; min-height: 46px; border: 1px solid var(--linea2); border-radius: 999px; padding: 0 18px; background: var(--m-caja); color: var(--m-texto); font: inherit; font-size: 0.875rem; }
  .filtros { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 3px; scrollbar-width: none; }
  .chip { flex: none; min-height: 38px; padding: 0 14px; border-radius: 999px; background: var(--m-elevado); color: var(--m-suave); font-size: 0.75rem; }
  .chip[aria-pressed='true'] { background: var(--pri); color: var(--sobre-pri); font-weight: 600; }
  .grupo { background: var(--m-caja); border-radius: 18px; overflow: hidden; }
  .fila { width: 100%; min-height: 66px; padding: 11px 14px; display: flex; align-items: center; gap: 12px; text-align: left; }
  .fila + .fila { border-top: 1px solid var(--m-linea); }
  .inicial { width: 38px; height: 38px; flex: none; border-radius: 11px; display: grid; place-items: center; background: var(--pri); color: var(--sobre-pri); font-weight: 600; }
  .texto { min-width: 0; flex: 1; display: grid; gap: 3px; }
  .texto strong, .texto small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .texto strong { font-size: 0.875rem; font-weight: 600; }
  .texto small, .vacio { color: var(--m-suave); font-size: 0.75rem; }
  .estado { flex: none; max-width: 90px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding: 5px 8px; border-radius: 99px; background: var(--m-elevado); font-size: 0.6875rem; }
  .vacio { margin: 0; padding: 18px 14px; }
</style>
