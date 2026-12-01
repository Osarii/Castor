<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { getContext, untrack } from 'svelte';
  import { sondear } from '$lib/util/sondeo';
  import Icono from '$lib/ui/Icono.svelte';
  import LineaActividad from '$lib/ui/LineaActividad.svelte';
  import ArchivosCambiados from '$lib/ui/ArchivosCambiados.svelte';
  import DiffPrompt from '$lib/ui/DiffPrompt.svelte';
  import {
    diffLineas,
    resumenActividad,
    type GrupoActividad,
    type LineaDiff,
    type PasoActividadResumen,
    type PasoLineaActividad,
  } from '$lib/servicios/vistaCambios';
  import { actividadCorrida, convertirPasoActividad } from '$lib/servicios/vistaFases';
  import {
    MAX_FALLOS_SONDEO,
    diffLineasLocal,
    extraerArchivosCambiados,
    fusionarPasosActividad,
    obtenerDiffDeRuta,
    registrarFalloSondeo,
    resumenActividadLocal,
  } from './actividadModelo';

  let {
    mision = '',
    activa = true,
    titulo = 'Actividad en vivo',
    criterio = '',
    promptBase = '',
  }: {
    mision?: string;
    activa?: boolean;
    titulo?: string;
    criterio?: string;
    promptBase?: string;
  } = $props();

  let pasos = $state<PasoLineaActividad[]>([]);
  let resumen = $state('Actividad en curso');
  let sondeoDetenido = $state(false);
  let errorSondeo = $state<string | null>(null);
  let reintento = $state(0);
  let archivoSeleccionado = $state<string | null>(null);
  let lineasDiffPrompt = $state<LineaDiff[]>([]);
  const ventanaVisible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);

  const archivosCambiados = $derived(extraerArchivosCambiados(pasos));
  const lineasDiffArchivo = $derived(obtenerDiffDeRuta(pasos, archivoSeleccionado));

  const tieneComparacionPrompt = $derived.by(() => {
    const a = promptBase.trim();
    const d = criterio.trim();
    return Boolean(d && a && a !== d);
  });

  $effect(() => {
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
    void reintento;
    pasos = [];
    resumen = 'Actividad en curso';
    sondeoDetenido = false;
    errorSondeo = null;
    if (!idMision || !activa) return;

    let cancelado = false;
    let consultando = false;
    let desde = 0;
    let fallosConsecutivos = 0;

    let detenerSondeo = () => {};

    async function consultar() {
      if (cancelado || consultando || sondeoDetenido) return;
      if (typeof document !== 'undefined' && document.visibilityState === 'hidden') return;
      consultando = true;
      try {
        const res = await actividadCorrida(idMision, desde);
        if (cancelado) return;
        fallosConsecutivos = 0;
        errorSondeo = null;
        if (Array.isArray(res?.pasos) && res.pasos.length > 0) {
          const convertidos = res.pasos.map(convertirPasoActividad);
          const actualizados = fusionarPasosActividad(pasos, convertidos);
          pasos = actualizados;
          desde = typeof res.total === 'number' ? res.total : actualizados.length;

          const paraResumen: PasoActividadResumen[] = actualizados.map((p) => ({
            tipo: p.tipo,
            ruta: p.ruta ?? null,
            fallo: Boolean(p.fallo),
          }));
          try {
            const texto = await resumenActividad(paraResumen);
            if (!cancelado) {
              resumen = texto && texto !== 'sin actividad' ? texto : resumenActividadLocal(actualizados);
            }
          } catch {
            if (!cancelado) {
              resumen = resumenActividadLocal(actualizados);
            }
          }
        }
      } catch (err) {
        if (cancelado) return;
        const estado = registrarFalloSondeo(fallosConsecutivos, MAX_FALLOS_SONDEO);
        fallosConsecutivos = estado.fallosConsecutivos;
        if (estado.detener) {
          sondeoDetenido = true;
          errorSondeo = err instanceof Error ? err.message : String(err);
          detenerSondeo();
        }
      } finally {
        consultando = false;
      }
    }

    $effect(() => {
      if (!ventanaVisible()) return;
      detenerSondeo = untrack(() => sondear(consultar, 2000));
      return detenerSondeo;
    });
    return () => {
      cancelado = true;
      detenerSondeo();
    };
  });

  const grupos = $derived<GrupoActividad[]>(
    pasos.length === 0
      ? []
      : [
          {
            id: `vivo-${mision}`,
            etiqueta: activa && !sondeoDetenido ? 'En vivo' : 'Registro',
            resumen,
            pasos,
            abiertoInicial: true,
          },
        ],
  );

  const vacioTexto = $derived.by(() => {
    if (!mision.trim()) {
      return 'La fase está iniciando y todavía no tiene una corrida asignada por el motor.';
    }
    if (sondeoDetenido) {
      return 'Se detuvo la actualización en vivo tras varios fallos seguidos. Usa «Reintentar» para reconectar.';
    }
    return 'Sin actividad registrada todavía. En cuanto el agente emita su primera línea o acción aparecerá aquí.';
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
    reintento += 1;
  }
</script>

<section class="actividad-vivo" aria-label={titulo}>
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
    <span class="vivo-etiqueta mono">
      {#if sondeoDetenido}
        Sondeo detenido
      {:else if !mision.trim()}
        Esperando corrida
      {:else if activa}
        Escuchando cada 2 s
      {:else}
        Finalizada
      {/if}
    </span>
  </header>

  {#if sondeoDetenido}
    <div transition:suave|global class="vivo-alerta" role="alert">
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

  <LineaActividad {grupos} {titulo} {vacioTexto} />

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
</section>

<style>
  .actividad-vivo {
    margin-top: 8px;
    display: grid;
    gap: 10px;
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

  .vivo-panel-cambios {
    display: grid;
    grid-template-columns: minmax(220px, 0.9fr) minmax(0, 1.3fr);
    gap: 10px;
    align-items: start;
  }

  @media (max-width: 720px) {
    .vivo-panel-cambios {
      grid-template-columns: 1fr;
    }
  }
</style>
