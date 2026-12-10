import { untrack } from 'svelte';
import { resumenCorrida, type RespuestaActividadCorrida } from '$lib/servicios/vistaFases';
import { hitoActivo } from './colaHoyModelo';
import { actualizarAgentes } from './hoyModelo';
import { ultimoPasoHoy } from './panoramaHoyModelo';
import { sondear } from '$lib/util/sondeo';
import { porCuadro } from '$lib/ui/movimiento/cuadro';
import type { AgenteTraza } from '$lib/modulos/persistente/trazaAgente';
import type { CorridaViva } from '$lib/modulos/persistente/corridaVivaModelo';

export function observarAgentes(misiones: () => string[]) {
  type Lectura = CorridaViva & { firma?: string; activos: ReadonlyMap<string, AgenteTraza>; hito?: ReturnType<typeof hitoActivo>;
    ultimoPaso?: ReturnType<typeof ultimoPasoHoy>; uso?: RespuestaActividadCorrida['uso_en_curso']; vigente?: boolean };
  let lecturas = new Map<string, Lectura>();
  const pendientes = new Map<string, Promise<RespuestaActividadCorrida>>();
  function consultarMision(id: string) {
    const pendiente = pendientes.get(id);
    if (pendiente) return pendiente;
    const lectura = resumenCorrida(id).finally(() => pendientes.delete(id));
    pendientes.set(id, lectura);
    return lectura;
  }

  let agentes = $state.raw(new Map<string, ReadonlyMap<string, AgenteTraza>>());
  let hitos = $state.raw(new Map<string, ReturnType<typeof hitoActivo>>());
  let corridas = $state.raw(new Map<string, CorridaViva>());
  let ultimos = $state.raw(new Map<string, NonNullable<ReturnType<typeof ultimoPasoHoy>>>());
  let usos = $state.raw(new Map<string, NonNullable<RespuestaActividadCorrida['uso_en_curso']>>());
  let cargando = $state(false);
  let sinActualizar = $state(false);
  $effect(() => {
    const ids = misiones();
    let vigente = true;
    const estado = new Map<string, Lectura>(ids.map(id => [id, lecturas.get(id) ?? { activos: new Map() }]));
    lecturas = estado;
    function publicar() {
      const activos = new Map([...estado].flatMap(([id, lectura]) => lectura.vigente && lectura.activos.size ? [[id, lectura.activos]] : []));
      untrack(() => {
        if (activos.size !== agentes.size || [...activos].some(([id, lectura]) => agentes.get(id) !== lectura)) agentes = activos;
      });
      hitos = new Map([...estado].flatMap(([id, lectura]) => lectura.hito ? [[id, lectura.hito]] : []));
      corridas = new Map([...estado].flatMap(([id, { vigente, paso_vivo, ultimo_evento_ms }]) =>
        vigente ? [[id, { paso_vivo, ultimo_evento_ms }]] : []));
      ultimos = new Map([...estado].flatMap(([id, lectura]) => lectura.vigente && lectura.ultimoPaso ? [[id, lectura.ultimoPaso]] : []));
      usos = new Map([...estado].flatMap(([id, lectura]) => lectura.vigente && lectura.uso ? [[id, lectura.uso]] : []));
    }
    const cuadro = porCuadro(publicar);
    publicar();
    cargando = [...estado.values()].some(lectura => lectura.vigente === undefined);
    sinActualizar = [...estado.values()].some(lectura => lectura.vigente === false);
    async function consultar() {
      let cambio = false, fallo = false;
      await Promise.all(ids.map(async id => {
        const lectura = estado.get(id)!;
        try {
          const respuesta = await consultarMision(id);
          if (!vigente) return;
          const firma = JSON.stringify(respuesta);
          if (lectura.vigente && lectura.firma === firma) return;
          const { paso_vivo, ultimo_evento_ms, pasos, uso_en_curso } = respuesta;
          const activos = actualizarAgentes(paso_vivo === undefined ? new Map() : lectura.activos, pasos, paso_vivo);
          Object.assign(lectura, { firma, activos, vigente: true, paso_vivo, ultimo_evento_ms,
            hito: hitoActivo(pasos), ultimoPaso: ultimoPasoHoy(pasos), uso: uso_en_curso });
          cambio = true;
        } catch {
          if (!vigente) return;
          cambio ||= lectura.vigente === true;
          lectura.vigente = false;
          fallo = true;
        }
      }));
      if (!vigente) return;
      cargando = false;
      if (cambio) {
        if (document.hidden) cuadro.aplicar();
        else cuadro.pedir();
      }
      sinActualizar = fallo;
    }
    const detener = ids.length ? sondear(consultar, 500, true, true) : undefined;
    return () => { vigente = false; cuadro.cancelar(); detener?.(); };
  });
  return { get hitos() { return hitos; }, get porMision() { return agentes; }, get corridas() { return corridas; },
    get ultimos() { return ultimos; }, get usos() { return usos; }, get cargando() { return cargando; }, get sinActualizar() { return sinActualizar; } };
}
