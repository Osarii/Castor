import { actividadCorrida } from '$lib/servicios/vistaFases';
import { actualizarAgentes } from './hoyModelo';
import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';

export function observarAgentes(misiones: () => string[]) {
  let agentes = $state.raw(new Map<string, ReadonlyMap<string, AgenteTraza>>());
  let cargando = $state(false);
  let sinActualizar = $state(false);
  $effect(() => {
    const ids = misiones();
    let vigente = true;
    let temporizador: ReturnType<typeof setTimeout>;
    const estado = new Map(ids.map(id => [id, { cursor: 0, activos: new Map<string, AgenteTraza>() }]));
    agentes = new Map();
    sinActualizar = false;
    cargando = ids.length > 0;
    async function consultar() {
      const resultados = await Promise.allSettled(ids.map(async id => {
        const anterior = estado.get(id)!;
        const respuesta = await actividadCorrida(id, anterior.cursor);
        if (!vigente) return;
        anterior.activos = actualizarAgentes(anterior.activos, respuesta.pasos);
        anterior.cursor = respuesta.total;
      }));
      if (!vigente) return;
      cargando = false;
      agentes = new Map([...estado].map(([id, valor]) => [id, valor.activos]));
      sinActualizar = resultados.some(resultado => resultado.status === 'rejected');
      temporizador = setTimeout(consultar, 2000);
    }
    if (ids.length) void consultar();
    return () => { vigente = false; clearTimeout(temporizador); };
  });
  return { get porMision() { return agentes; }, get cargando() { return cargando; }, get sinActualizar() { return sinActualizar; } };
}
