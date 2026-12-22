import {
  cuotasResumenHoy,
  resumenHoyProyectos,
  type ResumenCuotaCuenta,
  type ResumenObjetivoHoy,
} from '$lib/servicios/planVivo';
import { sondear } from '$lib/util/sondeo';
import { memoriaHoy } from './memoriaHoy';

const memoriaObjetivos = memoriaHoy<Map<string, ResumenObjetivoHoy>>();
const memoriaCuotas = memoriaHoy<ResumenCuotaCuenta[]>();

/** Observa en solo lectura el resumen de proyectos (razón concreta + acción) y cuotas desde Rust. */
export function observarResumenHoy(firmaObjetivos: () => string, firmaCuotas: () => string) {
  let porObjetivo = $state.raw(memoriaObjetivos.leer() ?? new Map<string, ResumenObjetivoHoy>());
  let cuotas = $state.raw<ResumenCuotaCuenta[]>(memoriaCuotas.leer() ?? []);
  let cuotasCargadas = $state(false);
  let firmaProyectosAnterior = '';
  let firmaCuotasAnterior = '';

  $effect(() => {
    void firmaObjetivos();
    let vigente = true;
    async function consultar() {
      try {
        const lista = await resumenHoyProyectos();
        if (!vigente) return;
        const firma = JSON.stringify(lista);
        if (firma !== firmaProyectosAnterior) {
          firmaProyectosAnterior = firma;
          porObjetivo = new Map(lista.map(item => [item.objetivo_id, item]));
          memoriaObjetivos.guardar(porObjetivo);
        }
      } catch {
        /* conserva la última lectura estable */
      }
    }
    const detener = sondear(consultar, 4000, true, true);
    return () => {
      vigente = false;
      detener();
    };
  });

  $effect(() => {
    void firmaCuotas();
    let vigente = true;
    async function consultarCuotas() {
      try {
        const lista = await cuotasResumenHoy();
        if (!vigente) return;
        const firma = JSON.stringify(lista);
        if (firma !== firmaCuotasAnterior) {
          firmaCuotasAnterior = firma;
          cuotas = lista;
          memoriaCuotas.guardar(lista);
        }
        cuotasCargadas = true;
      } catch {
        /* si falla, la vista usa el respaldo desde datos.cuentasCuota */
      }
    }
    void consultarCuotas();
    return () => {
      vigente = false;
    };
  });

  return {
    get porObjetivo() { return porObjetivo; },
    get cuotas() { return cuotas; },
    get cuotasCargadas() { return cuotasCargadas; },
  };
}
