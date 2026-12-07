<script lang="ts">
  import { getContext, untrack } from 'svelte';
  import { sondear } from '$lib/util/sondeo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import EtiquetaAgenteTraza from '$lib/ui/EtiquetaAgenteTraza.svelte';
  import { pasosRegistrados } from './presentacionFaseModelo';
  import type { EvidenciaFase } from './contrato';
  import { AcumuladorTraza, type SpanTraza } from './trazaModelo';
  import { formatoDuracion } from '$lib/ui/trazaTiempo';
  import { INTERVALO_ACTIVIDAD_MS, TrazaFase, puedeConsultarActividad } from './trazaFase';
  import ArchivosCambiados from '$lib/ui/ArchivosCambiados.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import type { PasoLineaActividad } from '$lib/servicios/vistaCambios';
  import { actividadCorrida, convertirPasoActividad } from '$lib/servicios/vistaFases';
  import {
    MAX_FALLOS_SONDEO,
    extraerArchivosCambiados,
    obtenerDiffDeRuta,
    registrarFalloSondeo,
  } from './actividadModelo';

  let { mision, activa, modo, evidencia }: {
    mision: string;
    activa: boolean;
    modo: 'Actividad' | 'Cambios' | 'Evidencia';
    evidencia?: EvidenciaFase;
  } = $props();

  const limiteArchivos = 60;
  let pasos = $state.raw<PasoLineaActividad[]>([]);
  let archivosLimitados = $state(false);
  let traza = $state.raw<ReturnType<TrazaFase['instantanea']>>();
  let acciones = $state.raw<SpanTraza[]>([]);
  let accionSeleccionada = $state('');
  const accion = $derived(acciones.find(paso => paso.id === accionSeleccionada) ?? acciones[0]);
  let sondeoDetenido = $state(false);
  let errorSondeo = $state('');
  let reintento = $state(0);
  let archivoSeleccionado = $state<string | null>(null);
  const ventanaVisible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);

  const archivosCambiados = $derived(extraerArchivosCambiados(pasos));
  const lineasDiffArchivo = $derived(obtenerDiffDeRuta(pasos, archivoSeleccionado));

  $effect(() => {
    if (modo !== 'Cambios') return;
    if (!archivosCambiados.length) {
      archivoSeleccionado = null;
      return;
    }
    if (!archivoSeleccionado || !archivosCambiados.some((a) => a.ruta === archivoSeleccionado)) {
      archivoSeleccionado = archivosCambiados[0].ruta;
    }
  });

  $effect(() => {
    const idMision = mision.trim();
    const vista = modo;
    pasos = [];
    archivosLimitados = false;
    traza = undefined;
    acciones = [];
    accionSeleccionada = '';
    sondeoDetenido = false;
    errorSondeo = '';
    if (!idMision) return;
    let modelo = new TrazaFase();
    let acumulador = vista === 'Evidencia' ? new AcumuladorTraza() : undefined;
    const porRuta = new Map<string, PasoLineaActividad>();

    let cancelado = false;
    let enVuelo: Promise<void> | undefined;
    let desde = 0;
    let fallosConsecutivos = 0;
    let ultimoReintento = untrack(() => reintento);
    let ultimaConsulta = -Infinity;

    let detenerSondeo = () => {};

    async function consultar() {
      if (cancelado || sondeoDetenido) return;
      if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return;
      const ahora = performance.now();
      if (!puedeConsultarActividad(ahora, ultimaConsulta)) return;
      ultimaConsulta = ahora;
      const final = !activa;
      try {
        let res = await actividadCorrida(idMision, desde);
        if (!cancelado && res.total < desde) {
          res = await actividadCorrida(idMision, 0);
          if (cancelado) return;
          desde = 0;
          modelo = new TrazaFase();
          if (acumulador) acumulador = new AcumuladorTraza();
          acciones = [];
          porRuta.clear();
          pasos = [];
          archivosLimitados = false;
        }
        if (cancelado) return;
        fallosConsecutivos = 0;
        errorSondeo = '';
        if (Array.isArray(res?.pasos) && res.pasos.length > 0) {
          modelo.agregar(res.pasos);
          acumulador?.agregar(res.pasos);
          if (acumulador) acciones = acumulador.instantanea();
          let cambiaronArchivos = false;
          for (const paso of vista === 'Cambios' ? res.pasos : []) {
            const ruta = paso.ruta;
            const esCambio = paso.cuerpo_tipo === 'diff' || paso.tipo === 'archivo' ||
              paso.tipo === 'edicion' || paso.tipo === 'write' || paso.tipo === 'patch';
            if (!ruta || !esCambio) continue;
            porRuta.delete(ruta);
            porRuta.set(ruta, convertirPasoActividad(paso));
            if (porRuta.size > limiteArchivos) {
              // shortcut: conserva los últimos archivos modificados en vivo, ampliar si se pagina el listado.
              const anterior = porRuta.keys().next().value;
              if (anterior !== undefined) porRuta.delete(anterior);
              archivosLimitados = true;
            }
            cambiaronArchivos = true;
          }
          if (cambiaronArchivos) pasos = [...porRuta.values()];
          desde = typeof res.total === 'number' ? res.total : desde + res.pasos.length;
        }
        traza = modelo.instantanea(activa, Date.now());
        if (final && !activa) detenerSondeo();
      } catch (err) {
        if (cancelado) return;
        const estado = registrarFalloSondeo(fallosConsecutivos, MAX_FALLOS_SONDEO);
        fallosConsecutivos = estado.fallosConsecutivos;
        if (estado.detener) {
          sondeoDetenido = true;
          errorSondeo = err instanceof Error ? err.message : String(err);
          detenerSondeo();
        }
      }
    }

    function consultarUnaVez() {
      return enVuelo ??= consultar().finally(() => { enVuelo = undefined; });
    }

    $effect(() => {
      if (ultimoReintento !== reintento) {
        ultimoReintento = reintento;
        fallosConsecutivos = 0;
      }
      void activa;
      if (!ventanaVisible()) return;
      detenerSondeo = untrack(() => sondear(consultarUnaVez, INTERVALO_ACTIVIDAD_MS));
      return detenerSondeo;
    });
    return () => {
      cancelado = true;
      detenerSondeo();
    };
  });

  const pasosVisibles = $derived(traza?.llamadas.length ? traza.llamadas : pasosRegistrados(evidencia));
  const formatoTokens = new Intl.NumberFormat('es-CR');

  function reintentarSondeo() {
    sondeoDetenido = false;
    errorSondeo = '';
    reintento += 1;
  }
</script>

{#if sondeoDetenido}
  <div class="lectura" role="alert">
    <span>Se pausó la actualización después de varios errores.</span>
    <button type="button" class="control-vista" onclick={reintentarSondeo}>Reintentar</button>
    {#if modo === 'Evidencia' && errorSondeo}<pre>{errorSondeo}</pre>{/if}
  </div>
{/if}

{#if modo === 'Actividad'}
  {#if pasosVisibles.length}
    <div class="lectura">
      <strong>Pasos registrados</strong>
      {#if activa && !sondeoDetenido}<span class="pildora-vista vigente">En vivo</span>{/if}
      {#if traza?.tokens != null}<span>{formatoTokens.format(traza.tokens)} tokens{traza.tokensParciales ? ' (registro parcial)' : ''}</span>{/if}
    </div>
    <ol class="pasos" role="list" aria-label="Pasos registrados">
      {#each pasosVisibles as paso (paso.id)}
        <li>
          <span class="marca" class:vigente={paso.estado === 'En curso'} class:fallo={paso.estado === 'Falló'}>
            <Icono nombre={paso.agente?.rol === 'auditor' ? 'escudo'
              : paso.agente?.rol === 'supervisor' ? 'nodo' : 'agente'} tamano={15} />
          </span>
          <div class="paso">
            <strong class="seleccionable">{paso.resumen.startsWith('Delegó una tarea') ? 'Delegó una tarea' : paso.resumen}</strong>
            {#if paso.agente}<EtiquetaAgenteTraza agente={paso.agente} />{/if}
          </div>
          <span class="duracion">{paso.duracion == null ? 'Duración sin registrar' : formatoDuracion(paso.duracion)}</span>
          <span class="pildora-vista" class:vigente={paso.estado === 'En curso'} class:fallo={paso.estado === 'Falló'}>{paso.estado}</span>
        </li>
      {/each}
    </ol>
    {#if traza?.omitidas}<p>Se muestran los últimos {traza.llamadas.length} pasos. Hay {traza.omitidas} anteriores.</p>{/if}
  {:else}
    <EstadoVacio titulo={sondeoDetenido ? 'No se pudo leer la actividad' : !traza ? 'Leyendo actividad…' : 'Todavía no hay pasos registrados'} icono="onda" />
  {/if}
{:else if modo === 'Cambios'}
  {#if archivosCambiados.length}
    {#if archivosLimitados}<p>Se muestran hasta {limiteArchivos} archivos recientes.</p>{/if}
    <div class="archivos">
      <ArchivosCambiados archivos={archivosCambiados} bind:seleccionado={archivoSeleccionado} titulo="Archivos registrados" />
      {#if lineasDiffArchivo.length}
        <DiffPrompt lineas={lineasDiffArchivo} titulo={archivoSeleccionado ?? 'Cambios del archivo'} />
      {:else}<p>Este archivo no tiene un parche registrado.</p>{/if}
    </div>
  {:else if traza}<p>No hay cambios de archivos registrados en la actividad.</p>
  {:else if !sondeoDetenido}<p role="status">Leyendo los cambios registrados en la actividad…</p>{/if}
{:else if !traza && !sondeoDetenido}
  <p role="status">Leyendo el registro de actividad…</p>
{:else}
  {#if accion}
    <label class="lectura">Acción registrada
      <select value={accion.id} onchange={(evento) => accionSeleccionada = evento.currentTarget.value}>
        {#each acciones as paso (paso.id)}<option value={paso.id}>{paso.resumen ?? paso.label}</option>{/each}
      </select>
    </label>
    {#if accion.comando}<pre>{accion.comando}</pre>{/if}
    {#if accion.salida}<pre>{accion.salida}</pre>{/if}
    {#if accion.crudo || accion.detail}<pre>{accion.crudo ?? accion.detail}</pre>{/if}
  {/if}
  {#if traza?.llamadas.some(llamada => llamada.crudo)}
    <h4>Salida de los agentes</h4>
    {#each traza.llamadas as llamada (llamada.id)}
      {#if llamada.crudo}
        <strong>{llamada.resumen}</strong>
        <pre>{llamada.crudo}</pre>
      {/if}
    {/each}
  {/if}
{/if}

<style>
  .lectura { display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; color:var(--txt2); }
  .lectura select { max-width:100%; min-width:0; min-height:var(--h-control); background:var(--campo); color:var(--txt); }
  .lectura strong { margin-inline-end:auto; color:var(--txt); }
  .pasos { list-style:none; padding:0; margin:8px 0 0; }
  .pasos li { position:relative; display:grid; grid-template-columns:auto minmax(0,1fr) auto auto; align-items:center; gap:6px 10px; min-height:42px; padding:6px 0; }
  .pasos li:not(:last-child)::before { content:''; position:absolute; inset:50% auto -50% 13px; border-inline-start:1px solid var(--linea); }
  .marca { position:relative; display:grid; place-items:center; width:27px; height:27px; border:1px solid var(--linea); border-radius:var(--r-control); background:var(--campo); color:var(--txt2); }
  .paso { display:grid; gap:2px; }
  .vigente { color:var(--ok); background:var(--okf); }
  .fallo { color:var(--rojo); background:var(--rojof); }
  .duracion { color:var(--txt2); font-variant-numeric:tabular-nums; }
  .pildora-vista { justify-self:start; white-space:normal; }
  .archivos { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,2fr); gap:10px; }
  pre { overflow:auto; max-height:24rem; white-space:pre-wrap; padding:8px; background:var(--campo); }
  @container ventana (max-width:550px) { .archivos { grid-template-columns:minmax(0,1fr); } }
  @container ventana (max-width:440px) {
    .pasos li { grid-template-columns:auto minmax(0,1fr) auto; }
    .duracion { grid-column:2; grid-row:2; }
  }
</style>
