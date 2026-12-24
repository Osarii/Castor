<script lang="ts">
  import {
    abrirHojaNuevo, abrirTrabajo, alternarFijado, alternarSector, buscarTrabajos, cambiarAgrupacion, cambiarFiltroEstado, cerrarHojaNuevo,
    resumenTrabajos, trabajos, trabajosFiltrados, type FiltroEstadoTrabajo, type ModoAgrupacion,
  } from '$lib/estado';
  import type { SectorTrabajo } from '$lib/tipos';
  import { menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import PantallaAjuste from '$lib/modulos/ajustes/PantallaAjuste.svelte';
  import LineaAjuste from '$lib/modulos/ajustes/LineaAjuste.svelte';
  import Prisma from '$lib/modulos/ajustes/dibujo/Prisma.svelte';
  import HojaNuevoTrabajo from './HojaNuevoTrabajo.svelte';
  import { agruparTrabajos, estadoVisualTrabajo } from './trabajosVistaModelo';

  let { cargando, enLinea, reintentar }: { cargando: boolean; enLinea: boolean; reintentar: () => Promise<void> } = $props();
  const sectores: readonly SectorTrabajo[] = ['Comercio', 'Salud', 'Logística', 'Servicios'];
  const estados: readonly (readonly [FiltroEstadoTrabajo, string])[] = [
    ['todos', 'Todos'], ['esperando', 'Esperando'], ['pausado', 'Pausados'], ['en_curso', 'En curso'], ['abierto', 'Abiertos'], ['cerrado', 'Cerrados'],
  ];
  const agrupaciones: readonly (readonly [ModoAgrupacion, string])[] = [['estado', 'Fijados primero'], ['sector', 'Por sector'], ['ninguno', 'Sin agrupar']];
  const cifras = $derived(resumenTrabajos());
  const lista = $derived(trabajosFiltrados());
  const grupos = $derived(agruparTrabajos(lista, trabajos.agruparPor));
  const filtrado = $derived(trabajos.filtroEstado !== 'todos' || !!trabajos.sectorActivo);
  const titulo = $derived(!trabajos.cargado ? (trabajos.error ? 'No se pudieron leer los trabajos' : 'Leyendo tus trabajos') : !trabajos.lista.length ? 'Todavía no hay trabajos'
    : cifras.esperando ? cifras.esperando === 1 ? 'Un trabajo espera tu decisión' : `${cifras.esperando} trabajos esperan tu decisión`
    : cifras.activos ? cifras.activos === 1 ? 'Un trabajo activo' : `${cifras.activos} trabajos activos` : 'Todo está terminado');

  function limpiar() {
    buscarTrabajos(''); cambiarFiltroEstado('todos');
    if (trabajos.sectorActivo) alternarSector(trabajos.sectorActivo);
  }
</script>

{#snippet dibujo(ancho: number)}
  {@const partes = [['Activos', cifras.activos, 'lista'], ['Esperando', cifras.esperando, 'rojo'], ['Terminados', cifras.terminados, 'pieza']] as const}
  {@const mayor = Math.max(1, cifras.activos, cifras.esperando, cifras.terminados)}
  {@const paso = ancho / 3}
  {@const w = Math.min(150, paso - 50)}
  <div class="cifras">
    <svg width={ancho} height="132" aria-hidden="true">
      {#each partes as [nombre, valor, tono], i (nombre)}<Prisma x={i * paso + 2} y={126} ancho={w} alto={valor ? 24 + 64 * valor / mayor : 10} d={36} {tono} hueca={!valor} />{/each}
    </svg>
    <dl>{#each partes as [nombre, valor] (nombre)}<div><dt>{nombre}</dt><dd class:rojo={nombre === 'Esperando' && valor > 0}>{trabajos.cargado ? valor : 'Sin dato'}</dd></div>{/each}</dl>
  </div>
{/snippet}

<PantallaAjuste {titulo} {dibujo} encabezado="Trabajos" estado={enLinea ? 'En línea' : 'Sin conexión'} mal={!enLinea} alerta={!!trabajos.error} ocupado={cargando}
  detalle={trabajos.error || (enLinea ? trabajos.cargado && !trabajos.lista.length ? 'Creá uno, o vinculá el teléfono para recibir avisos.' : undefined : 'Podés leerlos, pero no hacer cambios.')}>
  {#snippet acciones()}
    <button type="button" class="aj-b grande" disabled={!enLinea} aria-expanded={trabajos.hojaNuevoAbierta} onclick={() => trabajos.hojaNuevoAbierta ? cerrarHojaNuevo() : abrirHojaNuevo()}>{trabajos.hojaNuevoAbierta ? 'Cancelar' : 'Nuevo trabajo'}</button>
    <button type="button" class="aj-b grande suelto" disabled={cargando} onclick={reintentar}>{!enLinea || trabajos.error ? 'Reintentar' : 'Actualizar'}</button>
  {/snippet}
  <HojaNuevoTrabajo />
  {#if trabajos.lista.length}
    <div class="buscar">
      <input class="aj-campo" type="search" data-buscar-trabajo aria-label="Buscar trabajos" placeholder="Buscar trabajos" value={trabajos.busqueda} oninput={e => buscarTrabajos(e.currentTarget.value)} />
      <details class="filtros" use:plegable={{ popover: true, efecto: menu }}>
        <summary class="aj-b">Filtros{filtrado ? ' · activos' : ''}</summary>
        <div class="menu">
          <label>Estado<select class="aj-campo" value={trabajos.filtroEstado} onchange={e => cambiarFiltroEstado(e.currentTarget.value as FiltroEstadoTrabajo)}>
            {#each estados as [id, nombre] (id)}<option value={id}>{nombre}</option>{/each}
          </select></label>
          <label>Sector<select class="aj-campo" value={trabajos.sectorActivo ?? ''} onchange={e => {
            const sector = (e.currentTarget.value || trabajos.sectorActivo) as SectorTrabajo | null;
            if (sector) alternarSector(sector);
          }}><option value="">Todos</option>{#each sectores as s (s)}<option value={s}>{s}</option>{/each}</select></label>
          <label>Agrupar<select class="aj-campo" value={trabajos.agruparPor} onchange={e => cambiarAgrupacion(e.currentTarget.value as ModoAgrupacion)}>
            {#each agrupaciones as [id, nombre] (id)}<option value={id}>{nombre}</option>{/each}
          </select></label>
          <button type="button" class="aj-b suelto" data-cierra-popover disabled={!filtrado && !trabajos.busqueda} onclick={limpiar}>Limpiar filtros</button>
        </div>
      </details>
    </div>
  {/if}
  {#if cargando && !trabajos.cargado}<CargaEscritorio mensaje="Cargando trabajos…" />{/if}
  <div class="lista" aria-label="Lista de trabajos" role="group" use:navegarFilas>
    {#each grupos as grupo (grupo.titulo)}
      {#if grupo.items.length}
        <section aria-label={grupo.titulo}>
          {#if grupos.length > 1}<h2>{grupo.titulo}</h2>{/if}
          {#each grupo.items as t (t.id)}
            {@const estado = estadoVisualTrabajo(t)}
            <div class="fila {estado}">
              <button type="button" class="abrir" data-fila data-trabajo-fila={t.id} onclick={() => abrirTrabajo(t.id)}>
                <i aria-hidden="true"></i><span><strong>{t.titulo}</strong><small>{etiquetaEstadoTrabajo(t.estadoDb ?? t.estado)}{estado === 'error' ? ' · Se agotaron las reparaciones' : ''}</small></span>
                <code title={t.id}>{t.id.slice(0, 8)}</code>
              </button>
              <button type="button" class="fijar" aria-pressed={Boolean(t.fijado)} aria-label={t.fijado ? `Quitar de fijados: ${t.titulo}` : `Fijar: ${t.titulo}`} title={t.fijado ? 'Quitar de fijados' : 'Fijar trabajo'} onclick={() => alternarFijado(t.id)}><Icono nombre="fijar" /></button>
            </div>
          {/each}
        </section>
      {/if}
    {/each}
  </div>
  {#if trabajos.cargado && trabajos.lista.length && !lista.length}
    <LineaAjuste titulo="Nada coincide" detalle="Probá con otra palabra o quitá los filtros.">{#snippet control(id, ayuda)}<button {id} aria-describedby={ayuda} type="button" class="aj-b" onclick={limpiar}>Limpiar filtros</button>{/snippet}</LineaAjuste>
  {/if}
</PantallaAjuste>

<style>
  svg { display:block; overflow:visible; }
  .cifras dl { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); margin:12px 0 0; }
  dt { font-size:15px; color:var(--txt2); } dd { margin:0; font:700 30px/1.1 var(--titulo); color:var(--hoy-titulo); font-variant-numeric:tabular-nums; }
  dd.rojo { color:var(--hoy-rojo-texto); }
  .buscar { display:flex; gap:10px; padding:12px 0; }
  .buscar > input { flex:1; max-width:380px; }
  .filtros { position:relative; }
  summary { height:100%; list-style:none; cursor:default; } summary::-webkit-details-marker { display:none; }
  .menu { position:absolute; z-index:5; top:calc(100% + 6px); right:0; display:grid; gap:10px; width:270px; padding:16px; background:var(--aj-menu); box-shadow:0 14px 34px var(--aj-sombra); }
  .menu label { display:flex; align-items:center; justify-content:space-between; gap:12px; font-size:15px; color:var(--txt2); }
  .menu select { width:160px; }
  h2 { margin:18px 0 4px; font:600 20px/1.2 var(--titulo); color:var(--hoy-titulo); }
  .fila { display:flex; align-items:center; border-top:1px solid var(--aj-raya); }
  .abrir { flex:1; display:flex; align-items:center; gap:16px; min-width:0; height:auto; min-height:62px; padding:9px 6px; border-radius:0; font:400 14px/1.45 var(--sans); text-align:start; color:var(--txt2); }
  .abrir > span { flex:1; min-width:0; }
  .abrir i { flex:none; width:11px; height:11px; border:3px solid var(--aj-camino); transform:rotate(45deg); }
  .curso i { border-color:var(--figura-curso, var(--figura-lista)); } .terminado i { border-color:var(--figura-lista); background:var(--figura-lista); }
  :is(.necesita,.error) i { border-color:var(--figura-atencion); background:var(--figura-atencion); } :is(.necesita,.error) small { color:var(--hoy-rojo-texto); }
  strong { display:block; font-size:16px; font-weight:600; color:var(--txt); overflow-wrap:anywhere; } small { font-size:14px; }
  code { font:13px var(--mono); color:var(--txt2); }
  .abrir:hover { background:color-mix(in srgb,var(--aj-control) 55%,transparent); }
  .fijar { width:40px; height:40px; display:grid; place-items:center; border-radius:0; color:var(--txt2); opacity:.55; }
  .fijar:is(:hover,:focus-visible,[aria-pressed='true']) { opacity:1; color:var(--hoy-titulo); }
  :is(.abrir,.fijar):focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
</style>
