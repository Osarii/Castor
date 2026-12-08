import { actividadCorrida } from '$lib/servicios/vistaFases';
import { hitoActivo } from './colaHoyModelo';
import { actualizarAgentes } from './hoyModelo';
import { sondear } from '$lib/util/sondeo';
import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';
import type { CorridaViva } from '$lib/modulos/persistente/corridaVivaModelo';

export function observarAgentes(misiones: () => string[]) {
  type Lectura = CorridaViva & { cursor: number; activos: ReadonlyMap<string, AgenteTraza>; hito?: ReturnType<typeof hitoActivo>; vigente?: boolean };
  let lecturas = new Map<string, Lectura>();
  let agentes = $state.raw(new Map<string, ReadonlyMap<string, AgenteTraza>>());
  let hitos = $state.raw(new Map<string, ReturnType<typeof hitoActivo>>());
  let corridas = $state.raw(new Map<string, CorridaViva>());
  let cargando = $state(false);
  let sinActualizar = $state(false);
  $effect(() => {
    const ids = misiones();
    let vigente = true;
    const estado = new Map<string, Lectura>(ids.map(id => [id, lecturas.get(id) ?? { cursor: 0, activos: new Map() }]));
    lecturas = estado;
    function publicar() {
      agentes = new Map([...estado].flatMap(([id, lectura]) => lectura.vigente ? [[id, lectura.activos]] : []));
      hitos = new Map([...estado].flatMap(([id, lectura]) => lectura.hito ? [[id, lectura.hito]] : []));
      corridas = new Map([...estado].flatMap(([id, { vigente, paso_vivo, ultimo_evento_ms }]) =>
        vigente ? [[id, { paso_vivo, ultimo_evento_ms }]] : []));
    }
    publicar();
    cargando = [...estado.values()].some(lectura => lectura.vigente === undefined);
    sinActualizar = [...estado.values()].some(lectura => lectura.vigente === false);
    async function consultar() {
      let cambio = false, fallo = false;
      await Promise.all(ids.map(async id => {
        const lectura = estado.get(id)!;
        try {
          let respuesta = await actividadCorrida(id, lectura.cursor);
          if (vigente && respuesta.total < lectura.cursor) {
            respuesta = await actividadCorrida(id, 0);
            if (!vigente) return;
            lectura.activos = new Map();
            lectura.hito = undefined;
            cambio = true;
          }
          if (!vigente) return;
          const { paso_vivo, ultimo_evento_ms } = respuesta;
          const activos = actualizarAgentes(lectura.activos, respuesta.pasos, paso_vivo);
          cambio ||= !lectura.vigente || activos !== lectura.activos || respuesta.pasos.length > 0
            || paso_vivo?.inicio_ms !== lectura.paso_vivo?.inicio_ms || paso_vivo?.tipo !== lectura.paso_vivo?.tipo
            || ultimo_evento_ms !== lectura.ultimo_evento_ms;
          if (respuesta.pasos.length) lectura.hito = hitoActivo(respuesta.pasos, lectura.hito);
          Object.assign(lectura, { activos, cursor: respuesta.total, vigente: true, paso_vivo, ultimo_evento_ms });
        } catch {
          if (!vigente) return;
          cambio ||= lectura.vigente === true;
          lectura.vigente = false;
          fallo = true;
        }
      }));
      if (!vigente) return;
      cargando = false;
      if (cambio) publicar();
      sinActualizar = fallo;
    }
    const detener = ids.length ? sondear(consultar, 500, true, true) : undefined;
    return () => { vigente = false; detener?.(); };
  });
  return { get hitos() { return hitos; }, get porMision() { return agentes; }, get corridas() { return corridas; }, get cargando() { return cargando; }, get sinActualizar() { return sinActualizar; } };
}
