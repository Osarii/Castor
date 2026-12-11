<script lang="ts">
  import DetalleTecnico from './DetalleTecnico.svelte';
  import LineaTiempoTraza from './LineaTiempoTraza.svelte';
  import RegistroActividadVista from './RegistroActividad.svelte';
  import { RegistroActividad } from './actividadVisibleModelo';
  import { incluirPasoVivo, type ResultadoTraza } from './trazaLineaTiempoModelo';

  import { getContext, untrack } from 'svelte';
  import { sondear } from '$lib/util/sondeo';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import type { EvidenciaFase } from './contrato';
  import { AcumuladorTraza, type SpanTraza } from './trazaModelo';
  import { INTERVALO_ACTIVIDAD_MS, TrazaFase, puedeConsultarActividad } from './trazaFase';
  import ArchivosCambiados from '$lib/ui/ArchivosCambiados.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import type { PasoLineaActividad } from '$lib/servicios/vistaCambios';
  import { actividadCorrida, convertirPasoActividad, type PasoVivoCorrida } from '$lib/servicios/vistaFases';
  import {
    MAX_FALLOS_SONDEO,
    extraerArchivosCambiados,
    obtenerDiffDeRuta,
    registrarFalloSondeo,
  } from './actividadModelo';

  let { mision, activa, modo, evidencia, resultado, motivo, ocultarResumen = false }: {
    mision: string;
    activa: boolean;
    modo: 'Actividad' | 'Cambios' | 'Evidencia';
    evidencia?: EvidenciaFase;
    resultado?: ResultadoTraza;
    motivo?: string | null;
    ocultarResumen?: boolean;
  } = $props();

  const limiteArchivos = 60;
  let registro = $state.raw(new RegistroActividad());
  let revisionRegistro = $state(0);
  let finArchivos = $state<number>();
  let todosLosArchivos = $state.raw<PasoLineaActividad[]>([]);
  const paginaArchivos = $derived(todosLosArchivos.slice(Math.max(0, (finArchivos ?? todosLosArchivos.length) - limiteArchivos), finArchivos));
  const pasos = $derived(paginaArchivos);
  let archivosLimitados = $state(false);
  let traza = $state.raw<ReturnType<TrazaFase['instantanea']>>();
  let acciones = $state.raw<SpanTraza[]>([]);
  let pasoVivo = $state.raw<PasoVivoCorrida | null>(null);
  let origen = $state<number>();
  let origenReloj = $state<number>();
  const spans = $derived(incluirPasoVivo(acciones, activa ? pasoVivo : null, origen));
  const resultadoRegistrado = $derived(resultado ?? (evidencia?.status === 'VERIFIED' ? 'Terminada'
    : evidencia?.status === 'FAILED' || evidencia?.status === 'BLOCKED' ? 'Con error' : undefined));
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
    registro = new RegistroActividad();
    revisionRegistro = 0;
    todosLosArchivos = [];
    finArchivos = undefined;
    archivosLimitados = false;
    traza = undefined;
    acciones = [];
    pasoVivo = null;
    origen = undefined;
    origenReloj = undefined;
    sondeoDetenido = false;
    errorSondeo = '';
    if (!idMision) return;
    let modelo = new TrazaFase();
    let acumulador = vista === 'Cambios' ? undefined : new AcumuladorTraza(vista === 'Evidencia');
    let referenciaLocal: number | undefined;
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
      const consultaMs = performance.now();
      if (!puedeConsultarActividad(consultaMs, ultimaConsulta)) return;
      ultimaConsulta = consultaMs;
      const final = !activa;
      try {
        let res = await actividadCorrida(idMision, desde);
        if (!cancelado && res.total < desde) {
          res = await actividadCorrida(idMision, 0);
          if (cancelado) return;
          desde = 0;
          modelo = new TrazaFase();
          if (acumulador) acumulador = new AcumuladorTraza(vista === 'Evidencia');
          acciones = [];
          porRuta.clear();
          registro = new RegistroActividad();
          revisionRegistro = 0;
          todosLosArchivos = [];
          finArchivos = undefined;
          archivosLimitados = false;
        }
        if (cancelado) return;
        fallosConsecutivos = 0;
        errorSondeo = '';
        if (Array.isArray(res?.pasos) && res.pasos.length > 0) {
          registro.agregar(res.pasos);
          revisionRegistro += res.pasos.length;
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
            archivosLimitados = porRuta.size > limiteArchivos;
            cambiaronArchivos = true;
          }
          if (cambiaronArchivos) todosLosArchivos = [...porRuta.values()];
          desde = typeof res.total === 'number' ? res.total : desde + res.pasos.length;
        }
        const reloj = Date.now();
        traza = modelo.instantanea(activa, reloj);
        if (vista === 'Actividad') {
          const vivo = res.paso_vivo ?? null;
          if (pasoVivo?.inicio_ms !== vivo?.inicio_ms || pasoVivo?.tipo !== vivo?.tipo ||
            pasoVivo?.agente !== vivo?.agente || pasoVivo?.rol !== vivo?.rol) pasoVivo = vivo;
          referenciaLocal ??= reloj;
          origen = acumulador?.origenMs;
          origenReloj = origen ?? vivo?.inicio_ms ?? res.ultimo_evento_ms ?? referenciaLocal;
        }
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
    {#if modo === 'Evidencia' && errorSondeo}<DetalleTecnico texto={errorSondeo} etiqueta="Ver error de actualización" />{/if}
  </div>
{/if}

{#if modo === 'Actividad' && spans.length}
  <LineaTiempoTraza {spans} {activa} {origenReloj}
    resultado={resultadoRegistrado} {motivo} {ocultarResumen} visible={ventanaVisible}
    tokens={traza?.tokens} tokensParciales={traza?.tokensParciales ?? false} />

{:else if modo === 'Actividad'}
  <EstadoVacio titulo={sondeoDetenido ? 'No se pudo leer la actividad' : !traza ? 'Leyendo actividad…' : 'Todavía no hay etapas registradas'} icono="onda" />
{:else if modo === 'Cambios'}
  {#if archivosCambiados.length}
    {#if archivosLimitados}
      <div class="lectura">
        <span>Se muestran hasta {limiteArchivos} archivos por página.</span>
        <button class="control-vista" disabled={(finArchivos ?? todosLosArchivos.length) <= limiteArchivos}
          onclick={() => finArchivos = (finArchivos ?? todosLosArchivos.length) - limiteArchivos}>Ver anteriores</button>
        <button class="control-vista" disabled={finArchivos === undefined}
          onclick={() => finArchivos = (finArchivos ?? 0) + limiteArchivos >= todosLosArchivos.length ? undefined : (finArchivos ?? 0) + limiteArchivos}>Ver siguientes</button>
      </div>
    {/if}
    <div class="archivos">
      <ArchivosCambiados archivos={archivosCambiados} bind:seleccionado={archivoSeleccionado} titulo="Archivos registrados" />
      {#if lineasDiffArchivo.length}
        <DiffPrompt lineas={lineasDiffArchivo} titulo={archivoSeleccionado ?? 'Cambios del archivo'} />
      {:else}<p>Este archivo no tiene un parche registrado.</p>{/if}
    </div>
  {:else if traza}<p>No hay cambios de archivos registrados en la actividad.</p>
  {:else if !sondeoDetenido}<p role="status">Leyendo los cambios registrados en la actividad…</p>{/if}
{/if}

{#if revisionRegistro && modo !== 'Cambios'}
  <RegistroActividadVista modelo={registro} revision={revisionRegistro} />
{:else if modo === 'Evidencia' && !sondeoDetenido}
  <p role="status">Todavía no hay resultados para resumir.</p>
{/if}

<style>
  .lectura { display:flex; flex-wrap:wrap; align-items:center; gap:6px 10px; color:var(--txt2); }
  .archivos { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,2fr); gap:10px; }
  @container ventana (max-width:550px) { .archivos { grid-template-columns:minmax(0,1fr); } }
</style>
