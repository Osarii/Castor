<script lang="ts">
  import { estiloHaz } from '$lib/ui/hazBordeModelo';
  import { estadoVisualTrabajo } from './trabajosVistaModelo';
  import { plegable } from '$lib/ui/transicion';
  import {
    aceptarTrabajoActual,
    actualizarSeguimiento,
    cargarCorridas,
    detenerSeguimiento,
    estaEnLinea,
    fiber,
    iniciarSeguimiento,
    irVistaTrabajos,
    renombrarTrabajoActual,
    trabajos,
    trabajoSeleccionado,
  } from '$lib/estado';
  import Icono from '$lib/ui/Icono.svelte';
  import {
    etiquetaEmpresario,
    etiquetaEstadoLanzamiento,
    etiquetaEstadoTrabajo,
    etiquetaTomadoPorTi,
    tienePresupuestoReal,
  } from '$lib/util/estadosTrabajo';
  import { MAX_TITULO_TRABAJO } from '$lib/util/tituloSolicitud';
  import { tituloCorto } from '$lib/util/tituloCorto';
  import { lanzarTrabajoFiber, seguirLanzamientoFiber } from '$lib/servicios/fiberLanzamiento';
  import { repositorioSupabase } from '$lib/servicios/supabaseRepositorio';
  import type { LanzamientoDb } from '../../../movil/datos/tipos';
  import CajaInstruccion from './CajaInstruccion.svelte';
  import SelectorPlantilla from './SelectorPlantilla.svelte';
  import { datosDeTrabajo, datosParaManifiesto, type DatosPlanos } from '$lib/servicios/plantillas';
  import { onMount } from 'svelte';
  import TrazaAgente from '$lib/modulos/lienzo/TrazaAgente.svelte';
  import { crearTraza } from '$lib/modulos/lienzo/trazaModelo';
  import TrabajoPersistente from '$lib/modulos/persistente/TrabajoPersistente.svelte';
  let { enInspector = false, alVolver }: { enInspector?: boolean; alVolver?: () => void } = $props();

  onMount(() => { iniciarSeguimiento(); void cargarCorridas(); return detenerSeguimiento; });
  const activa = $derived(fiber.activa?.project_id === trabajoSeleccionado()?.id ? fiber.activa : null);
  const guardada = $derived(fiber.corridas.find((c) => c.project_id === trabajoSeleccionado()?.id));
  const origenTraza = $derived(activa?.progreso ?? (!activa && guardada ? { receipts: guardada.receipts } : null));
  const traza = $derived(origenTraza ? crearTraza(origenTraza) : null);
  const corridaTraza = $derived(activa?.run_id ?? guardada?.run_id ?? '');

  const trabajo = $derived(trabajoSeleccionado());
  const enLinea = $derived(estaEnLinea());
  const esFdeAsignado = $derived(
    Boolean(trabajo?.fdeId && trabajos.perfil?.id && trabajo.fdeId === trabajos.perfil.id)
  );
  let aceptando = $state(false);
  let aviso = $state<string | null>(null);
  let editandoTitulo = $state(false);
  let nuevoTitulo = $state('');
  let guardandoTitulo = $state(false);
  let errorTitulo = $state<string | null>(null);
  let ultimoLanzamiento = $state<LanzamientoDb | null>(null);
  let abriendoLanzar = $state(false);
  let objetivoLanzar = $state('');
  let lanzando = $state(false);
  let errorLanzar = $state<string | null>(null);
  let plantillaElegida = $state<string | null>(null);
  let datosExtra = $state<DatosPlanos>({});
  let plantillaLista = $state(true);
  let viendoPersistente = $state(false);

  $effect(() => {
    const id = trabajo?.id;
    if (!id || !repositorioSupabase.configurado) {
      ultimoLanzamiento = null;
      return;
    }
    void repositorioSupabase
      .obtenerUltimoLanzamiento(id)
      .then((res) => {
        if (trabajo?.id === id) {
          ultimoLanzamiento = res;
          if (res?.estado === 'en_curso' && res.run_id) {
            seguirLanzamientoFiber(res, (actualizado) => {
              if (trabajo?.id === id) ultimoLanzamiento = actualizado;
            });
          }
        }
      })
      .catch(() => {
        if (trabajo?.id === id) ultimoLanzamiento = null;
      });
  });

  function abrirLanzar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    objetivoLanzar = (trabajo.resumenCompleto || trabajo.resumenCorto || trabajo.titulo || '').slice(0, 1200);
    errorLanzar = null;
    abriendoLanzar = true;
  }

  async function enviarLanzamiento(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || !trabajos.perfil?.id || lanzando || !enLinea) return;
    if (plantillaElegida && !plantillaLista) {
      errorLanzar = 'Completa los datos del proyecto que pide la plantilla.';
      return;
    }
    const limpio = objetivoLanzar.trim();
    if (limpio.length < 1 || limpio.length > 1200) {
      errorLanzar = 'El objetivo debe tener entre 1 y 1200 caracteres.';
      return;
    }
    lanzando = true;
    errorLanzar = null;
    try {
      const origen = trabajo.empresario.id === trabajo.fdeId ? 'proyecto_propio' : 'trabajo';
      const creado = await lanzarTrabajoFiber(
        trabajo.id,
        trabajos.perfil.id,
        limpio,
        origen,
        (actualizado) => { if (trabajo?.id === actualizado.trabajo_id) ultimoLanzamiento = actualizado; },
        plantillaElegida
          ? { nombre: plantillaElegida, datos: datosParaManifiesto(datosDeTrabajo(trabajo), datosExtra) }
          : undefined
      );
      ultimoLanzamiento = creado;
      actualizarSeguimiento();
      abriendoLanzar = false;
    } catch (err) {
      errorLanzar = err instanceof Error ? err.message : String(err);
    } finally {
      lanzando = false;
    }
  }

  function iniciarRenombrar() {
    if (!trabajo || !esFdeAsignado || !enLinea) return;
    nuevoTitulo = trabajo.titulo;
    errorTitulo = null;
    editandoTitulo = true;
  }

  function cancelarRenombrar() {
    editandoTitulo = false;
    errorTitulo = null;
  }

  async function guardarTitulo(e: SubmitEvent) {
    e.preventDefault();
    if (!trabajo || guardandoTitulo || !enLinea) return;
    guardandoTitulo = true;
    errorTitulo = null;
    const res = await renombrarTrabajoActual(trabajo.id, nuevoTitulo);
    guardandoTitulo = false;
    if (res.ok) {
      editandoTitulo = false;
    } else {
      errorTitulo = res.error;
    }
  }

  async function aceptar() {
    if (!trabajo || trabajo.estado === 'en_curso' || aceptando || !enLinea) return;
    aceptando = true;
    aviso = null;
    const res = await aceptarTrabajoActual(trabajo.id);
    aceptando = false;
    if (res) {
      const titulo = tituloCorto(res.titulo) || res.titulo;
      const estado = etiquetaEstadoTrabajo(res.estadoDb ?? res.estado).toLocaleLowerCase('es');
      aviso = `Listo. «${titulo}» quedó tomado por ti (${estado}).`;
    }
  }

  function etiquetaQuien(quien: 'fde' | 'emp' | 'sistema', autor?: string): string {
    if (autor) return autor;
    if (quien === 'fde') return 'Consultor FDE';
    if (quien === 'emp') return 'Empresario';
    return 'Sistema';
  }
</script>

{#if viendoPersistente}
  <TrabajoPersistente
    trabajoId={trabajo?.id}
    trabajoTitulo={trabajo?.titulo}
    alCerrar={() => (viendoPersistente = false)}
  />
{:else if trabajo}
  <div class="trab-hoja" class:enInspector>
    <button type="button" class="volver-btn" onclick={() => alVolver ? alVolver() : irVistaTrabajos('tablero')}>
      <Icono nombre="atras" />Volver a trabajos
    </button>

    <div class="meta-top">
      <span class="mono">{etiquetaEmpresario(trabajo.empresario.nombre, trabajo.empresario.negocio)}</span>
      <div class="meta-der">
        <button
          type="button"
          class="btn-persistente"
          onclick={() => (viendoPersistente = true)}
        >
          <Icono nombre="escudo" />
          <span>Trabajo persistente</span>
        </button>
        <span class="badge-est" style:--estado={estiloHaz(estadoVisualTrabajo(trabajo))?.color ?? 'var(--txt2)'}>
          {etiquetaEstadoTrabajo(trabajo.estadoDb ?? trabajo.estado)}
        </span>
      </div>
    </div>

    {#if editandoTitulo}
      <form class="renombrar-form" onsubmit={guardarTitulo}>
        <label for="renombrar-input" class="sr-only">Nuevo título del trabajo</label>
        <input
          id="renombrar-input"
          type="text"
          maxlength={MAX_TITULO_TRABAJO}
          bind:value={nuevoTitulo}
          disabled={guardandoTitulo}
        />
        <div class="renombrar-acciones">
          <button type="submit" class="btn-ren-ok" disabled={guardandoTitulo || !enLinea}>
            {guardandoTitulo ? 'Guardando…' : 'Guardar'}
          </button>
          <button type="button" class="btn-ren-cancel" onclick={cancelarRenombrar} disabled={guardandoTitulo}>
            Cancelar
          </button>
        </div>
        {#if errorTitulo}
          <p class="renombrar-err" role="alert">{errorTitulo}</p>
        {/if}
      </form>
    {:else}
      <div class="titulo-row">
        <h2 class="trab-h2">{trabajo.titulo}</h2>
        {#if esFdeAsignado}
          <button
            type="button"
            class="btn-renombrar"
            disabled={!enLinea}
            onclick={iniciarRenombrar}
          >
            Renombrar
          </button>
        {/if}
      </div>
    {/if}
    <p class="trab-guia">{trabajo.resumenCorto}</p>

    <div class="resumen-grid">
      {#if tienePresupuestoReal(trabajo)}
        <div class="dato">
          <span class="mono">Presupuesto estimado</span>
          <strong class="precio">
            ${trabajo.presupuestoMin.toLocaleString('es-CR')} – ${trabajo.presupuestoMax.toLocaleString('es-CR')}
          </strong>
        </div>
      {/if}
      <div class="dato">
        <span class="mono">Reparaciones automáticas</span>
        <strong class:tope={(trabajo.reparacionesUsadas ?? 0) >= 3 || trabajo.estado === 'pausado'}>
          {trabajo.reparacionesUsadas ?? 0} de 3 usadas{#if trabajo.estado === 'pausado' || trabajo.estadoDb === 'pausado'} · Pausado{/if}
        </strong>
      </div>
    </div>

    <div class="accion-pri">
      {#if trabajo.estado === 'en_curso'}
        <div class="en-curso-pill">
          <Icono nombre="hecho" />
          <span>{etiquetaTomadoPorTi(trabajo.estadoDb ?? trabajo.estado)}</span>
        </div>
      {:else}
        <button
          type="button"
          class="trab-cta"
          disabled={aceptando || !enLinea}
          onclick={aceptar}
        >
          {aceptando ? 'Aceptando…' : 'Aceptar'}
        </button>
      {/if}
    </div>

    {#if aviso}
      <p class="trab-ok" role="status" aria-live="polite">{aviso}</p>
    {/if}

    {#if ultimoLanzamiento && ultimoLanzamiento.trabajo_id === trabajo.id}
      <div class="lanz-estado" role="status">
        <span class="mono">Último lanzamiento: {etiquetaEstadoLanzamiento(ultimoLanzamiento.estado)}</span>
        {#if ultimoLanzamiento.error}
          <p class="renombrar-err">{ultimoLanzamiento.error}</p>
        {/if}
      </div>
    {/if}

    {#if traza?.spans.length}
      <TrazaAgente spans={traza.spans} duracion={traza.duracion} enVivo={activa?.status === 'RUNNING'} corridaId={corridaTraza} rotulo="Progreso de Fiber" />
    {:else if !activa && guardada && guardada.receipts.length}
      <p>Sin tiempos registrados en esta corrida</p>
    {/if}

    {#if esFdeAsignado && enLinea}
      <div class="lanz-wrap">
        {#if abriendoLanzar}
          <form class="renombrar-form" onsubmit={enviarLanzamiento}>
            <label for="esc-lanzar-obj" class="mono">Objetivo del lanzamiento (1–1200 caracteres)</label>
            <textarea
              id="esc-lanzar-obj"
              rows="4"
              maxlength={1200}
              bind:value={objetivoLanzar}
              disabled={lanzando}
            ></textarea>
            <SelectorPlantilla {trabajo} bind:elegida={plantillaElegida} bind:extras={datosExtra} bind:listo={plantillaLista} />
            <div class="renombrar-acciones">
              <button type="submit" class="btn-ren-ok" disabled={lanzando || !enLinea || (!!plantillaElegida && !plantillaLista)}>
                {lanzando ? 'Lanzando…' : 'Confirmar lanzamiento'}
              </button>
              <button type="button" class="btn-ren-cancel" onclick={() => (abriendoLanzar = false)} disabled={lanzando}>
                Cancelar
              </button>
            </div>
            {#if errorLanzar}
              <p class="renombrar-err" role="alert">{errorLanzar}</p>
            {/if}
          </form>
        {:else}
          <button type="button" class="trab-cta" onclick={abrirLanzar}>Lanzar</button>
        {/if}
      </div>
    {/if}

    <section class="linea-tiempo" aria-label="Línea de tiempo del trabajo">
      <div class="lt-cab">
        <h3>Línea de tiempo</h3>
        <span class="mono">{trabajo.mensajes.length} {trabajo.mensajes.length === 1 ? 'evento' : 'eventos'}</span>
      </div>

      {#if trabajo.mensajes.length === 0}
        <p class="vacio-lt">Aún no hay movimientos. Escribe o dicta una instrucción abajo para empezar.</p>
      {:else}
        <ol class="tarjetas-lt">
          {#each trabajo.mensajes as m (m.id)}
            <li class="card-lt {m.quien}">
              <div class="card-cab">
                <strong>{etiquetaQuien(m.quien, m.autor)}</strong>
                {#if m.hora}<span class="mono">{m.hora}</span>{/if}
              </div>
              <p>{m.texto}</p>
              {#if m.adjunto}
                <div class="adjunto">
                  <Icono nombre="adjunto" />
                  <span><b>{m.adjunto.nombre}</b> · {m.adjunto.detalle}</span>
                </div>
              {/if}
            </li>
          {/each}
        </ol>
      {/if}
    </section>

    <details use:plegable class="trab-plegable">
      <summary><span class="chevron-trabajo" data-chevron aria-hidden="true"></span>Ver detalles (hitos, aclaraciones y empresario)</summary>
      <div class="trab-plegable-cuerpo">
        <p class="mono">Hitos</p>
        <ul class="trab-lista">
          {#each trabajo.hitos as h (h.id)}
            <li>{h.numero} · {h.titulo} (${h.monto.toLocaleString('es-CR')})</li>
          {/each}
        </ul>

        <p class="mono" style="margin-top:12px">Por aclarar</p>
        <ul class="trab-lista">
          {#each trabajo.contradicciones as c (c)}
            <li>{c}</li>
          {/each}
        </ul>

        <p class="mono" style="margin-top:12px">Empresario</p>
        <p class="emp">
          {etiquetaEmpresario(trabajo.empresario.nombre, trabajo.empresario.negocio)} ·
          {trabajo.empresario.trabajos} {trabajo.empresario.trabajos === 1 ? 'trabajo' : 'trabajos'} ·
          {trabajo.empresario.calificacion > 0 ? `${trabajo.empresario.calificacion} ★` : 'Sin calificaciones todavía'}
        </p>
      </div>
    </details>

    <CajaInstruccion trabajoId={trabajo.id} />
  </div>
{/if}

<style>
  .trab-hoja.enInspector { padding:0; border:0; background:transparent; border-radius:0; }
  .enInspector .trab-h2 { font-size:1.1rem; }
  .enInspector .trab-cta { width:auto; min-height:32px; padding-inline:12px; }
  .volver-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 44px;
    padding: 0 8px 0 0;
    color: var(--txt2);
    font-size: 0.84375rem;
    font-weight: 600;
    margin-bottom: 4px;
  }
  .volver-btn:hover { color: var(--txt); }
  .meta-top {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .meta-der {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .btn-persistente {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border-radius: 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-size: 0.75rem;
    font-weight: 600;
  }
  .btn-persistente:hover {
    background: var(--hover);
    border-color: var(--pri-t);
  }
  .badge-est {
    padding: 4px 10px;
    border-radius: 99px;
    font: 600 0.71875rem var(--mono);
    background: var(--panel);
    color: var(--txt2);
  }
  .badge-est { color:var(--estado); background:color-mix(in srgb, var(--estado) 11%, var(--panel)); }

  .resumen-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 10px;
    margin-bottom: 14px;
  }
  .dato {
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--panel);
    display: grid;
    gap: 4px;
  }
  .dato strong { font-size: 1rem; color: var(--t-punt); font-variant-numeric: tabular-nums; }
  .dato strong.tope { color: var(--atn); }
  .accion-pri { margin-top: 6px; }
  .en-curso-pill {
    min-height: 44px;
    padding: 10px 14px;
    border-radius: 13px;
    background: var(--sel);
    color: var(--pri-t);
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    font-weight: 600;
    font-size: 0.84375rem;
  }

  .linea-tiempo { margin-top: 18px; }
  .lt-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 10px;
  }
  .lt-cab h3 { margin: 0; font-size: 0.9375rem; font-weight: 700; }
  .tarjetas-lt {
    list-style: none;
    padding: 0 0 0 14px;
    margin: 0;
    border-left: 2px solid var(--linea2);
    display: grid;
    gap: 10px;
  }
  .card-lt {
    position: relative;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--linea);
    display: grid;
    gap: 5px;
  }
  .card-lt::before {
    content: '';
    position: absolute;
    left: -20px;
    top: 16px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--pri);
    border: 2px solid var(--panel);
  }
  .card-lt.sistema { background: var(--sel); border-color: transparent; }
  .card-cab {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 0.78125rem;
  }
  .card-lt p { margin: 0; font-size: 0.84375rem; line-height: 1.45; color: var(--txt); }
  .adjunto {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    padding: 6px 10px;
    border-radius: 9px;
    background: var(--panel);
    font-size: 0.75rem;
    color: var(--txt2);
  }
  .vacio-lt { margin: 0; color: var(--txt2); font-size: 0.84375rem; }
  .emp { margin: 4px 0 0; color: var(--txt2); }
  .titulo-row { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; }
  .titulo-row .trab-h2 { flex: 1; min-width: 0; }
  .btn-renombrar {
    flex: none; min-height: 32px; padding: 0 10px; border-radius: 9px;
    background: var(--panel); border: 1px solid var(--linea2);
    color: var(--txt2); font-size: 0.75rem; font-weight: 600;
  }
  .btn-renombrar:hover:not(:disabled) { color: var(--txt); border-color: var(--pri-t); }
  .btn-renombrar:disabled { opacity: 0.5; cursor: not-allowed; }
  .renombrar-form { display: grid; gap: 8px; margin: 6px 0 10px; }
  .renombrar-form input, .renombrar-form textarea {
    width: 100%; min-height: 44px; padding: 10px 12px; border-radius: 11px;
    border: 1px solid var(--linea2); background: var(--panel); color: var(--txt);
    font-size: 0.875rem; font-weight: 500; font-family: inherit;
  }
  .lanz-estado {
    margin-top: 10px; padding: 10px 12px; border-radius: 12px;
    background: var(--panel); border: 1px solid var(--linea); display: grid; gap: 4px;
  }
  .lanz-wrap { margin-top: 10px; }
  .renombrar-acciones { display: flex; gap: 8px; }
  .btn-ren-ok {
    min-height: 38px; padding: 0 14px; border-radius: 10px;
    background: var(--boton-pri); color: var(--sobre-boton-pri); font-weight: 600; font-size: 0.8125rem;
  }
  .btn-ren-ok:disabled { opacity: 0.5; cursor: not-allowed; }
  .btn-ren-cancel {
    min-height: 38px; padding: 0 14px; border-radius: 10px;
    background: var(--panel); color: var(--txt2); font-weight: 600; font-size: 0.8125rem;
  }
  .renombrar-err { margin: 0; color: var(--atn); font-size: 0.78125rem; }

  @media (max-width: 440px) {
    .resumen-grid { grid-template-columns: 1fr; }
  }
</style>
