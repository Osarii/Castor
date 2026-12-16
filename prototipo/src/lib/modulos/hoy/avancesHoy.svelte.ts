import { avanceFasesEnCurso, type AvanceFaseActiva } from '$lib/servicios/planVivo';
import { sondear } from '$lib/util/sondeo';

export function claveAvanceFase(objetivoId: string, tareaId: string) {
  return `${objetivoId}:${tareaId}`;
}

/** Observa el avance vivo y el resumen «Ahora» de las fases en curso en solo lectura. */
export function observarAvancesHoy(hayActivas: () => boolean) {
  let lista = $state.raw<AvanceFaseActiva[]>([]);
  let porClave = $state.raw(new Map<string, AvanceFaseActiva>());
  let cargando = $state(false);
  let error = $state(false);
  let firmaAnterior = '';

  $effect(() => {
    const activas = hayActivas();
    const enDebug = typeof __QUIMERA_DEBUG__ !== 'undefined' && __QUIMERA_DEBUG__;
    if (!activas && !enDebug) {
      lista = [];
      porClave = new Map();
      cargando = false;
      error = false;
      firmaAnterior = '';
      return;
    }

    let vigente = true;
    let detenerPendiente = false;
    let detener: (() => void) | undefined;
    cargando = true;
    async function consultar() {
      try {
        const datos = await avanceFasesEnCurso();
        if (!vigente) return;
        const firma = JSON.stringify(datos);
        if (firma !== firmaAnterior) {
          firmaAnterior = firma;
          lista = datos;
          porClave = new Map(datos.map(item => [claveAvanceFase(item.objetivo_id, item.tarea_id), item]));
        }
        error = false;
        // En debug sin fases reales activas, solo seguimos sondeando si Rust devolvió una fase demo.
        if (!activas && datos.length === 0) {
          detenerPendiente = true;
          detener?.();
        }
      } catch {
        if (!vigente) return;
        error = true;
        if (!activas) {
          detenerPendiente = true;
          detener?.();
        }
      } finally {
        if (vigente) cargando = false;
      }
    }

    detener = sondear(consultar, 1500, true, true);
    if (detenerPendiente) detener();
    return () => {
      vigente = false;
      detener?.();
    };
  });

  return {
    get lista() { return lista; },
    get porClave() { return porClave; },
    get cargando() { return cargando; },
    get error() { return error; },
  };
}
