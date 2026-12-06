import { actividadCorrida } from '$lib/servicios/vistaFases';
import { actualizarAgentes } from './hoyModelo';
import { sondear } from '$lib/util/sondeo';
import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';

export function observarAgentes(misiones: () => string[]) {
  let agentes = $state.raw(new Map<string, ReadonlyMap<string, AgenteTraza>>());
  let cargando = $state(false);
  let sinActualizar = $state(false);
  $effect(() => {
    const ids = misiones();
    let vigente = true;
    const estado = new Map(ids.map(id => [id, { cursor: 0, activos: new Map<string, AgenteTraza>() as ReadonlyMap<string, AgenteTraza> }]));
    agentes = new Map();
    sinActualizar = false;
    cargando = ids.length > 0;
    async function consultar() {
      let cambio = false;
      const resultados = await Promise.allSettled(ids.map(async id => {
        const anterior = estado.get(id)!;
        const respuesta = await actividadCorrida(id, anterior.cursor);
        if (!vigente) return;
        const siguientes = actualizarAgentes(anterior.activos, respuesta.pasos);
        if (siguientes !== anterior.activos) {
          anterior.activos = siguientes;
          cambio = true;
        }
        anterior.cursor = respuesta.total;
      }));
      if (!vigente) return;
      cargando = false;
      if (cambio) agentes = new Map([...estado].map(([id, valor]) => [id, valor.activos]));
      sinActualizar = resultados.some(resultado => resultado.status === 'rejected');
    }
    const detener = ids.length ? sondear(consultar, 2000) : undefined;
    return () => { vigente = false; detener?.(); };
  });
  return { get porMision() { return agentes; }, get cargando() { return cargando; }, get sinActualizar() { return sinActualizar; } };
}
