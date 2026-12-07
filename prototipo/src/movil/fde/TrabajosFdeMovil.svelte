<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { estaEnLinea } from '$lib/estado/conexion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { etiquetaEmpresario, etiquetaEstadoTrabajo } from '$lib/util/estadosTrabajo';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import type { TrabajoDb } from '../datos/tipos';
  import {
    alternarFijadoFde,
    fde,
    trabajosFiltradosFde,
    type FiltroEstadoFde,
  } from '../estado/fde.svelte';

  let { onabrir }: { onabrir: (id: string) => void } = $props();

  const FILTROS: readonly { id: FiltroEstadoFde; etiqueta: string }[] = [
    { id: 'todos', etiqueta: 'Todos' },
    { id: 'recibido', etiqueta: 'Recibidos' },
    { id: 'propuesta', etiqueta: 'Propuesta' },
    { id: 'aceptado', etiqueta: 'Aceptados' },
    { id: 'en_marcha', etiqueta: 'En marcha' },
    { id: 'pausado', etiqueta: 'Pausados' },
  ];

  const lista = $derived(trabajosFiltradosFde());
  const fijados = $derived(lista.filter((t) => fde.fijados.includes(t.id)));
  const activos = $derived(lista.filter((t) => !fde.fijados.includes(t.id)));

  function clasePunto(t: TrabajoDb): string {
    if (t.estado === 'pausado' || t.estado === 'recibido') return 'esperando';
    if (t.estado === 'aceptado' || t.estado === 'en_marcha') return 'activo';
    return 'abierto';
  }
</script>

<div transition:suave|global={{ soloOpacidad:true }} class="movil-card">
  <div class="cab">
    <div>
      <span class="mono">Sincronizado con Supabase</span>
      <h1 class="movil-h1">Trabajos</h1>
    </div>
    <button
      type="button"
      class="btn-nuevo"
      disabled={!estaEnLinea()}
      onclick={() => (fde.hojaNuevoAbierta = true)}
    >
      <Icono nombre="mas" />Nuevo
    </button>
  </div>

  <div class="buscar-wrap">
    <Icono nombre="buscar" />
    <label for="fde-buscar" class="sr-only">Buscar trabajo</label>
    <input
      id="fde-buscar"
      type="search"
      placeholder="Buscar por nombre o resumen…"
      bind:value={fde.busqueda}
    />
  </div>

  <div class="filtros" role="group" aria-label="Filtrar por estado">
    {#each FILTROS as f (f.id)}
      <button
        type="button"
        class="chip"
        aria-pressed={fde.filtroEstado === f.id}
        onclick={() => (fde.filtroEstado = f.id)}
      >
        {f.etiqueta}
      </button>
    {/each}
  </div>

  {#if fde.cargando}
    <p class="movil-sub">Cargando trabajos…</p>
  {:else if lista.length === 0}
    <div class="vacio">
      <p>Aún no tienes trabajos que coincidan.</p>
      <button
        type="button"
        class="movil-cta"
        disabled={!estaEnLinea()}
        onclick={() => (fde.hojaNuevoAbierta = true)}
      >
        <Icono nombre="mas" />Crear primer trabajo
      </button>
    </div>
  {:else}
    {#if fijados.length > 0}
      <div class="sec-cab"><span class="mono">Fijados</span><span class="mono">{fijados.length}</span></div>
      <div class="filas">
        {#each fijados as t (t.id)}
          <div class="fila">
            <button type="button" class="fila-btn" onclick={() => onabrir(t.id)}>
              <i class="punto {clasePunto(t)}" aria-hidden="true"></i>
              <span class="fila-txt">
                <strong>{tituloCorto(t.titulo) || t.titulo}</strong>
                <span class="fila-sub">{etiquetaEmpresario(t.empresario_nombre, t.empresario_negocio)} · {etiquetaEstadoTrabajo(t.estado)}</span>
              </span>
              <span class="cont mono">{t.reparaciones}/3</span>
            </button>
            <button
              type="button"
              class="btn-pin on"
              aria-label={`Quitar de fijados: ${t.titulo}`}
              onclick={() => alternarFijadoFde(t.id)}
            >
              <Icono nombre="fijar" />
            </button>
          </div>
        {/each}
      </div>
    {/if}

    {#if activos.length > 0}
      <div class="sec-cab"><span class="mono">Activos</span><span class="mono">{activos.length}</span></div>
      <div class="filas">
        {#each activos as t (t.id)}
          <div class="fila">
            <button type="button" class="fila-btn" onclick={() => onabrir(t.id)}>
              <i class="punto {clasePunto(t)}" aria-hidden="true"></i>
              <span class="fila-txt">
                <strong>{tituloCorto(t.titulo) || t.titulo}</strong>
                <span class="fila-sub">{etiquetaEmpresario(t.empresario_nombre, t.empresario_negocio)} · {etiquetaEstadoTrabajo(t.estado)}</span>
              </span>
              <span class="cont mono">{t.reparaciones}/3</span>
            </button>
            <button
              type="button"
              class="btn-pin"
              aria-label={`Fijar arriba: ${t.titulo}`}
              onclick={() => alternarFijadoFde(t.id)}
            >
              <Icono nombre="fijar" />
            </button>
          </div>
        {/each}
      </div>
    {/if}
  {/if}
</div>

<style>
  .cab { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }
  .btn-nuevo {
    min-height: 44px; padding: 0 14px; border-radius: 12px;
    background: var(--pri); color: var(--sobre-pri);
    font-weight: 700; font-size: 0.84375rem; display: inline-flex; align-items: center; gap: 6px; flex: none;
  }
  .btn-nuevo:disabled { opacity: 0.55; cursor: not-allowed; }
  .buscar-wrap { position: relative; display: flex; align-items: center; margin: 12px 0 10px; }
  .buscar-wrap :global(.ic) { position: absolute; left: 12px; color: var(--txt3); pointer-events: none; }
  .buscar-wrap input {
    width: 100%; min-height: 44px; padding: 0 12px 0 38px;
    border-radius: 12px; border: 1px solid var(--linea2); background: var(--panel-2); color: var(--txt);
  }
  .filtros {
    display: flex; gap: 0; flex-wrap: nowrap; overflow-x: auto; margin-bottom: 14px;
    border: 2px solid var(--txt); scrollbar-width: none; overscroll-behavior-x: contain;
  }
  .filtros::-webkit-scrollbar { display: none; }
  .chip {
    flex: 0 0 auto; min-height: 46px; padding: 0 11px; border-radius: 0;
    background: var(--bg); border: 0; color: var(--txt2);
    font-size: 0.6875rem; font-weight: 800; letter-spacing: 0.035em; text-transform: uppercase;
  }
  .chip + .chip { border-left: 1px solid var(--linea); }
  .chip[aria-pressed='true'] { background: var(--sel); color: #080808; box-shadow: inset 0 -5px 0 var(--pri); }

  .sec-cab { display: flex; justify-content: space-between; color: var(--txt3); margin: 12px 2px 6px; }
  .filas { display: grid; gap: 8px; }
  .fila {
    display: flex; border-radius: 0; background: var(--panel-2);
    border: 1px solid var(--linea2); border-left: 5px solid var(--pri); overflow: hidden;
  }
  .fila-btn {
    flex: 1; min-width: 0; min-height: 58px; padding: 10px 10px 10px 12px;
    display: flex; align-items: center; gap: 10px; text-align: left;
  }
  .punto { width: 9px; height: 9px; border-radius: 50%; flex: none; background: var(--pri); }
  .punto.activo { background: var(--pri); }
  .punto.esperando { background: var(--atn); }
  .fila-txt { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .fila-txt strong { font-size: 0.875rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .fila-sub { font-size: 0.75rem; color: var(--txt3); }
  .cont { padding: 2px 7px; border-radius: 0; background: var(--panel); color: var(--txt2); border: 1px solid var(--linea2); }
  .btn-pin { width: 44px; min-height: 44px; display: grid; place-items: center; color: var(--txt3); border-left: 1px solid var(--linea); }
  .btn-pin.on { color: var(--pri-t); background: var(--prif); }
  .vacio { display: grid; gap: 10px; text-align: center; padding: 12px 0; color: var(--txt2); }
  .vacio p { margin: 0; }
  .sr-only { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
