<script lang="ts">
  import {
    alternarFijado, alternarSector, buscarTrabajos, cambiarAgrupacion, cambiarFiltroEstado, trabajos,
    trabajosFiltrados, type FiltroEstadoTrabajo, type ModoAgrupacion,
  } from '$lib/estado';
  import type { SectorTrabajo } from '$lib/tipos';
  import { plegable } from '$lib/ui/transicion';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { estiloHaz } from '$lib/ui/hazBordeModelo';
  import Icono from '$lib/ui/Icono.svelte';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { agruparTrabajos, estadoVisualTrabajo } from './trabajosVistaModelo';

  let { alElegir, seleccionadoId, cargando }: { alElegir: (id: string, e: MouseEvent) => void; seleccionadoId?: string; cargando: boolean } = $props();
  const sectores: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística', 'Servicios'];
  const estados: readonly { id: FiltroEstadoTrabajo; etiqueta: string }[] = [
    { id: 'todos', etiqueta: 'Todos' }, { id: 'esperando', etiqueta: 'Esperando' }, { id: 'pausado', etiqueta: 'Pausados' },
    { id: 'en_curso', etiqueta: 'En curso' }, { id: 'abierto', etiqueta: 'Abiertos' }, { id: 'cerrado', etiqueta: 'Cerrados' },
  ];
  const agrupaciones: readonly { id: ModoAgrupacion; etiqueta: string }[] = [
    { id: 'estado', etiqueta: 'Fijados primero' }, { id: 'sector', etiqueta: 'Por sector' }, { id: 'ninguno', etiqueta: 'Sin agrupar' },
  ];
  const lista = $derived(trabajosFiltrados());
  const grupos = $derived(agruparTrabajos(lista, trabajos.agruparPor));
</script>

<aside class="lateral-escritorio" aria-label="Lista de trabajos" aria-busy={cargando} use:navegarFilas>
  <div class="controles">
    <input type="search" data-buscar-trabajo aria-label="Buscar trabajos" placeholder="Buscar trabajos" value={trabajos.busqueda}
      oninput={e => buscarTrabajos(e.currentTarget.value)} />
    <details use:plegable>
      <summary class="control-vista">Filtros</summary>
      <div class="filtros">
        <label>Estado <select class="control-vista" value={trabajos.filtroEstado} onchange={e => cambiarFiltroEstado(e.currentTarget.value as FiltroEstadoTrabajo)}>
          {#each estados as estado (estado.id)}<option value={estado.id}>{estado.etiqueta}</option>{/each}
        </select></label>
        <label>Sector <select class="control-vista" value={trabajos.sectorActivo ?? ''} onchange={e => {
          const sector = (e.currentTarget.value || trabajos.sectorActivo) as SectorTrabajo | null;
          if (sector) alternarSector(sector);
        }}>
          <option value="">Todos</option>
          {#each sectores as sector (sector)}<option value={sector}>{sector}</option>{/each}
        </select></label>
        <label>Agrupar <select class="control-vista" value={trabajos.agruparPor} onchange={e => cambiarAgrupacion(e.currentTarget.value as ModoAgrupacion)}>
          {#each agrupaciones as grupo (grupo.id)}<option value={grupo.id}>{grupo.etiqueta}</option>{/each}
        </select></label>
      </div>
    </details>
  </div>
  {#if cargando && !trabajos.cargado}<CargaEscritorio mensaje="Cargando trabajos…" />{/if}
  {#each grupos as grupo (grupo.titulo)}
    {#if grupo.items.length}
      <section aria-label={grupo.titulo}>
        <h3 class="titulo-lista-escritorio">{grupo.titulo} · {grupo.items.length}</h3>
        {#each grupo.items as trabajo (trabajo.id)}
          {@const estado = estiloHaz(estadoVisualTrabajo(trabajo))}
          <div class="fila" style:--estado={estado?.color ?? 'var(--linea2)'}>
            <button class="fila-escritorio" data-fila data-trabajo-fila={trabajo.id}
              aria-current={seleccionadoId === trabajo.id ? 'true' : undefined} onclick={e => alElegir(trabajo.id, e)}>
              <i class="indicador" aria-hidden="true"></i>
              <span class="fila-principal"><strong title={trabajo.titulo}>{trabajo.titulo}</strong>
                <small>{etiquetaEstadoTrabajo(trabajo.estadoDb ?? trabajo.estado)}{estadoVisualTrabajo(trabajo) === 'error' ? ' · Reparaciones agotadas' : ''}</small></span>
              <code title={trabajo.id}>{trabajo.id.slice(0, 8)}</code>
            </button>
            <button class="control-vista icono-vista" aria-pressed={Boolean(trabajo.fijado)}
              aria-label={trabajo.fijado ? `Quitar de fijados: ${trabajo.titulo}` : `Fijar: ${trabajo.titulo}`}
              title={trabajo.fijado ? 'Quitar de fijados' : 'Fijar trabajo'} onclick={() => alternarFijado(trabajo.id)}><Icono nombre="fijar" /></button>
          </div>
        {/each}
      </section>
    {/if}
  {/each}
  {#if trabajos.cargado && trabajos.lista.length && !lista.length}
    <EstadoVacio icono="buscar" titulo="No hay coincidencias">
      <button class="control-vista" onclick={() => {
        buscarTrabajos(''); cambiarFiltroEstado('todos');
        if (trabajos.sectorActivo) alternarSector(trabajos.sectorActivo);
      }}>Limpiar filtros</button>
    </EstadoVacio>
  {/if}
</aside>

<style>
  .controles { display:grid; gap:4px; padding:0 5px 8px; }
  input { width:100%; min-width:0; min-height:32px; padding:4px 8px; border:1px solid var(--linea); border-radius:var(--r-control); color:var(--txt); background:var(--campo); }
  .filtros { display:grid; gap:4px; }
  .filtros label { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:5px; color:var(--txt2); font-size:var(--f-sec); }
  .fila { display:flex; align-items:center; gap:3px; margin:4px 0; padding:3px; border:1px solid var(--linea); border-radius:9px; background:var(--panel); }
  .indicador { width:7px; height:7px; flex:none; border-radius:50%; background:var(--estado); }
  .fila .fila-escritorio { flex:1; min-width:0; padding-block:3px; }
  .fila-principal { display:grid; }
  .fila-principal strong { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  section + section { margin-top:8px; }
</style>
