<script lang="ts">
  import { plegable } from '$lib/ui/transicion';
  import { getContext, untrack } from 'svelte';
  import { sondear } from '$lib/util/sondeo';
  import '$lib/ui/paginaPanel.css';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import DetalleTecnicoTraza from '$lib/ui/DetalleTecnicoTraza.svelte';
  import EtiquetaAgenteTraza from '$lib/ui/EtiquetaAgenteTraza.svelte';
  import TrazaAgente from '$lib/ui/TrazaAgente.svelte';
  import { formatoDuracion } from '$lib/ui/trazaTiempo';
  import { INTERVALO_ACTIVIDAD_MS, TrazaFase, puedeConsultarActividad } from './trazaFase';
  import { AcumuladorTraza } from './trazaModelo';
  import ArchivosCambiados from '$lib/ui/ArchivosCambiados.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import {
    diffLineas,
    type LineaDiff,
    type PasoLineaActividad,
  } from '$lib/servicios/vistaCambios';
  import { actividadCorrida, convertirPasoActividad } from '$lib/servicios/vistaFases';
  import {
    MAX_FALLOS_SONDEO,
    diffLineasLocal,
    extraerArchivosCambiados,
    obtenerDiffDeRuta,
    registrarFalloSondeo,
  } from './actividadModelo';

  let {
    mision = '',
    activa = true,
    titulo = 'Actividad en vivo',
    criterio = '',
    promptBase = '',
    fase = 'Fase',
    intento,
    alCancelar,
    cancelando = false,
  }: {
    mision?: string;
    activa?: boolean;
    titulo?: string;
    criterio?: string;
    promptBase?: string;
    fase?: string;
    intento?: number;
    alCancelar?: () => void;
    cancelando?: boolean;
  } = $props();

  const limiteArchivos = 60;
  const formatoTokens = new Intl.NumberFormat('es-CR');
  let pasos = $state.raw<PasoLineaActividad[]>([]);
  let archivosLimitados = $state(false);
  let traza = $state.raw<ReturnType<TrazaFase['instantanea']>>();
  let modeloAcciones = $state.raw<AcumuladorTraza>();
  let revisionAcciones = $state(0);
  let faseAbierta = $state(false);
  let accionesAbiertas = $state(false);
  const acciones = $derived(revisionAcciones && faseAbierta && accionesAbiertas ? modeloAcciones?.instantanea() : undefined);
  let sondeoDetenido = $state(false);
  let errorSondeo = $state<string | null>(null);
  let reintento = $state(0);
  let cambiosAbiertos = $state(false);
  let archivoSeleccionado = $state<string | null>(null);
  let lineasDiffPrompt = $state<LineaDiff[]>([]);
  const ventanaVisible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);

  const archivosCambiados = $derived(extraerArchivosCambiados(pasos));
  const lineasDiffArchivo = $derived(obtenerDiffDeRuta(pasos, archivoSeleccionado));

  const tieneComparacionPrompt = $derived.by(() => {
    const a = promptBase.trim();
    const d = criterio.trim();
    return Boolean(d && a && a !== d);
  });

  $effect(() => {
    if (!cambiosAbiertos) return;
    const antes = promptBase.trim();
    const despues = criterio.trim();
    if (!despues || !antes || antes === despues) {
      lineasDiffPrompt = [];
      return;
    }
    let cancelado = false;
    void diffLineas(antes, despues)
      .then((res) => {
        if (!cancelado) lineasDiffPrompt = Array.isArray(res) ? res : diffLineasLocal(antes, despues);
      })
      .catch(() => {
        if (!cancelado) lineasDiffPrompt = diffLineasLocal(antes, despues);
      });
    return () => {
      cancelado = true;
    };
  });

  $effect(() => {
    if (!cambiosAbiertos) return;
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
    pasos = [];
    archivosLimitados = false;
    traza = undefined;
    modeloAcciones = undefined;
    revisionAcciones = 0;
    sondeoDetenido = false;
    errorSondeo = null;
    if (!idMision) return;
    let modelo = new TrazaFase();
    let acumulador = new AcumuladorTraza();
    modeloAcciones = acumulador;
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
          acumulador = new AcumuladorTraza();
          modeloAcciones = acumulador;
          porRuta.clear();
          pasos = [];
          archivosLimitados = false;
        }
        if (cancelado) return;
        fallosConsecutivos = 0;
        errorSondeo = null;
        if (Array.isArray(res?.pasos) && res.pasos.length > 0) {
          modelo.agregar(res.pasos);
          acumulador.agregar(res.pasos);
          revisionAcciones++;
          let cambiaronArchivos = false;
          for (const paso of res.pasos) {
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

  const vacioTexto = $derived.by(() => {
    if (!mision.trim()) {
      return 'La fase está iniciando y todavía no tiene una corrida asignada por el motor.';
    }
    if (sondeoDetenido) {
      return 'Se detuvo la actualización en vivo tras varios fallos seguidos. Usa «Reintentar» para reconectar.';
    }
    return 'Todavía no hay invocaciones registradas para esta fase.';
  });

  const lineasDiffMostrar = $derived(
    lineasDiffArchivo.length > 0 ? lineasDiffArchivo : lineasDiffPrompt,
  );

  const tituloDiff = $derived(
    archivoSeleccionado && lineasDiffArchivo.length > 0
      ? `Cambios en ${archivoSeleccionado}`
      : tieneComparacionPrompt
        ? 'Diferencias de la consigna'
        : 'Diferencias de la fase',
  );

  function reintentarSondeo() {
    sondeoDetenido = false;
    errorSondeo = null;
    reintento += 1;
  }

  function textoTokens(tokens?: number, parcial = false) {
    return tokens == null ? 'Tokens sin registro' : `${formatoTokens.format(tokens)} tokens${parcial ? ' registrados (parcial)' : ''}`;
  }
</script>

<section class="actividad-vivo pagina-panel" aria-label={titulo}>
  <header class="vivo-cab">
    <div class="vivo-estado">
      <span
        class="indicador"
        class:activo={activa && !sondeoDetenido && Boolean(mision.trim())}
        class:detenido={sondeoDetenido}
        aria-hidden="true"
      ></span>
      <strong class="vivo-titulo">{titulo}</strong>
      {#if mision.trim()}
        <span class="vivo-id mono">{mision.slice(0, 12)}</span>
      {/if}
    </div>
    <div class="vivo-estado">
      <span class="vivo-etiqueta mono">
        {#if sondeoDetenido}Sondeo detenido
        {:else if !mision.trim()}Esperando corrida
        {:else if activa}En vivo
        {:else}Finalizada{/if}
      </span>
      {#if activa && mision.trim() && alCancelar}
        <button type="button" class="b peligro" disabled={cancelando} onclick={alCancelar}>Cancelar corrida</button>
      {/if}
    </div>
  </header>

  {#if sondeoDetenido}
    <div class="vivo-alerta" role="alert">
      <Icono nombre="alerta" />
      <div class="vivo-alerta-tx">
        <strong>Se pausó la lectura en vivo tras {MAX_FALLOS_SONDEO} errores seguidos</strong>
        <span>{errorSondeo || 'El motor no respondió al consultar actividad_corrida.'}</span>
      </div>
      <button type="button" class="btn-reintentar" onclick={reintentarSondeo}>
        Reintentar
      </button>
    </div>
  {/if}

  {#if traza && (traza.llamadas.length || traza.agentes.length)}
    <details class="traza-fase" use:plegable bind:open={faseAbierta}>
      <summary>
        <span class="fase-fila">
          <strong>{fase}</strong>
          <span class="tiempo">
            <span class="barra" class:medida={traza.duracion != null} aria-hidden="true"></span>
            <span>{traza.duracion == null ? 'Duración sin registro' : formatoDuracion(traza.duracion)}</span>
          </span>
          <span>{textoTokens(traza.tokens, traza.tokensParciales)}</span>
          {#if intento || traza.agentes.length}
            <span class="agentes">
              {#if intento}<span>Intento {intento}</span>{/if}
              {#each traza.agentes as agente (`${agente.nombre}:${agente.rol ?? ''}`)}
                <EtiquetaAgenteTraza {agente} />
              {/each}
            </span>
          {/if}
        </span>
      </summary>
      {#if faseAbierta}
      <div class="llamadas">
        <h4>Llamadas relevantes</h4>
        <ul role="list">
          {#each traza.llamadas as llamada (llamada.id)}
            <li>
              <strong>
                {llamada.resumen}
                {#if llamada.agente}<EtiquetaAgenteTraza agente={llamada.agente} />{/if}
              </strong>
              <span>{llamada.duracion == null ? 'Duración sin registro' : formatoDuracion(llamada.duracion)}</span>
              <span>{textoTokens(llamada.tokens, llamada.tokensParciales)}</span>
              <span>{llamada.estado}</span>
              {#if llamada.crudo}
                <div class="tecnico-llamada">
                  <DetalleTecnicoTraza crudo={llamada.crudo} />
                </div>
              {/if}
            </li>
          {/each}
        </ul>
        {#if traza.omitidas}<p>Se muestran las últimas {traza.llamadas.length} llamadas. Hay {traza.omitidas} anteriores.</p>{/if}
        <p>La duración usa el tiempo informado o el intervalo observado en el registro. Los tokens de los turnos se incluyen en el total del agente cuando están disponibles.</p>
      </div>
      <details class="acciones-fase" use:plegable bind:open={accionesAbiertas}>
        <summary>Acciones de la corrida</summary>
        {#if acciones}
          <TrazaAgente spans={acciones} corrida={mision} {activa} detenida={sondeoDetenido} {vacioTexto} />
        {/if}
      </details>
      {/if}
    </details>
  {:else}
    <EstadoVacio titulo={vacioTexto} icono="onda" />
  {/if}

  <details class="cambios" use:plegable bind:open={cambiosAbiertos}>
    <summary>Cambios y diferencias de la fase</summary>
    {#if cambiosAbiertos}
      {#if archivosLimitados}<p>Se muestran hasta {limiteArchivos} archivos recientes.</p>{/if}
      <div class="vivo-panel-cambios">
        <ArchivosCambiados
          archivos={archivosCambiados}
          bind:seleccionado={archivoSeleccionado}
          titulo="Archivos cambiados"
        />
        <DiffPrompt
          lineas={lineasDiffMostrar}
          antes={lineasDiffArchivo.length === 0 && tieneComparacionPrompt ? promptBase : undefined}
          despues={lineasDiffArchivo.length === 0 && tieneComparacionPrompt ? criterio : undefined}
          titulo={tituloDiff}
        />
      </div>
    {/if}
  </details>
</section>

<style>
  .actividad-vivo {
    margin-top: 4px;
    display: grid;
    gap: 4px;
  }

  .vivo-cab {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-wrap: wrap;
    padding: 0 2px;
  }

  .vivo-estado {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .indicador {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--txt3);
    flex: none;
  }

  .indicador.activo {
    background: var(--ok);
    box-shadow: 0 0 0 3px var(--okf);
  }

  .indicador.detenido {
    background: var(--atn);
    box-shadow: 0 0 0 3px var(--atnf);
  }

  .vivo-titulo {
    font-size: 0.8125rem;
    font-weight: 600;
    color: var(--txt);
  }

  .vivo-id,
  .vivo-etiqueta {
    font-size: 0.6875rem;
    color: var(--txt3);
  }

  .vivo-alerta {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border-radius: var(--r-sm);
    background: var(--atnf);
    border: 1px solid color-mix(in srgb, var(--atn) 35%, transparent);
    color: var(--txt);
    font-size: 0.78125rem;
  }

  .vivo-alerta-tx {
    display: grid;
    gap: 2px;
    flex: 1;
    min-width: 0;
  }

  .vivo-alerta-tx strong {
    color: var(--atn);
    font-size: 0.78125rem;
  }

  .vivo-alerta-tx span {
    color: var(--txt2);
    font-size: 0.75rem;
    overflow-wrap: anywhere;
  }

  .btn-reintentar {
    min-height: 32px;
    padding: 4px 12px;
    border-radius: 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-size: 0.75rem;
    font-weight: 600;
    flex: none;
  }

  .btn-reintentar:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }

  .traza-fase {
    min-width: 0;
    color: var(--txt);
    border-block: 1px solid var(--linea);
  }

  summary { cursor:pointer; padding:2px 6px; min-height:36px; align-content:center; }
  summary:focus-visible { outline: 2px solid var(--focus-line); outline-offset: -2px; }
  .fase-fila {
    display: inline-grid;
    vertical-align: middle;
    width: calc(100% - 1.5rem);
    grid-template-columns: minmax(4rem, auto) minmax(0, 1fr) auto;
    align-items: center;
    gap: 4px 12px;
  }
  .tiempo { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .barra { flex: 1 1 2rem; height: 8px; border-radius: var(--r-capsula); background: var(--linea2); }
  .barra.medida { background:var(--tinte-vista, var(--txt3)); }
  .agentes { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 12px; }
  .tiempo, .agentes, .llamadas { color: var(--txt2); font-size: var(--f-sec); }
  .llamadas { border-top: 1px solid var(--linea); padding: 10px 12px; }
  .llamadas h4 { margin: 0; }
  .llamadas ul { list-style: none; margin: 0; padding: 0; }
  .llamadas li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px 12px;
    padding: 8px 0;
    border-bottom: 1px solid var(--linea);
    overflow-wrap: anywhere;
  }
  .llamadas li strong { flex: 1 1 12rem; color: var(--txt); }
  .tecnico-llamada { flex: 0 0 100%; min-width: 0; }
  .acciones-fase { border-top: 1px solid var(--linea); }
  .cambios > summary { padding-inline: 2px; }

  .vivo-panel-cambios {
    display: grid;
    grid-template-columns: minmax(220px, 0.9fr) minmax(0, 1.3fr);
    gap: 10px;
    align-items: start;
  }

  @media (any-pointer:coarse) { summary, .btn-reintentar { min-height:44px; } }
  @media (max-width: 720px) {
    .vivo-panel-cambios {
      grid-template-columns: 1fr;
    }
  }
  @container ventana (max-width: 720px) {
    .vivo-panel-cambios {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  @container ventana (max-width: 440px) {
    .fase-fila { grid-template-columns: minmax(0, 1fr); }
  }
</style>
