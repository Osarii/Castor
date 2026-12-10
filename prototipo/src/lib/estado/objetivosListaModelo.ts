import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { ConversacionProyecto } from './chats.svelte';
import type { ImportacionProyecto } from '$lib/modulos/importacion/importacionModelo';
import { porCuadro } from '$lib/ui/movimiento/cuadro';

export function idsObjetivosVinculados(conversacion?: ConversacionProyecto, importacion?: ImportacionProyecto): string[] {
  return [...new Set([
    importacion?.estado === 'aceptado' ? importacion.id : undefined,
    conversacion?.objetivoActivoId,
    ...(conversacion?.mensajes ?? []).flatMap(mensaje => [mensaje.planObjetivoCreadoId, mensaje.objetivoId]),
  ].filter((id): id is string => !!id))];
}

export function conciliarObjetivos(actuales: ObjetivoPersistente[], nuevos: ObjetivoPersistente[]) {
  return conciliarFilas(actuales, nuevos, (previo, nuevo) => {
    if (previo === nuevo || iguales(previo, nuevo)) return previo;
    return {
      ...nuevo,
      avisos: iguales(previo.avisos, nuevo.avisos) ? previo.avisos : nuevo.avisos,
      politica: iguales(previo.politica, nuevo.politica) ? previo.politica : nuevo.politica,
      tareas: previo.tareas === nuevo.tareas ? previo.tareas : conciliarFilas(previo.tareas, nuevo.tareas),
    };
  });
}

function iguales(a: unknown, b: unknown) {
  return a === b || JSON.stringify(a) === JSON.stringify(b);
}

function conciliarFilas<T extends { id: string }>(actuales: T[], nuevos: T[],
  conciliar: (previo: T, nuevo: T) => T = (previo, nuevo) => iguales(previo, nuevo) ? previo : nuevo) {
  const porId = new Map(actuales.map(fila => [fila.id, fila]));
  const filas = nuevos.map(nueva => {
    const previa = porId.get(nueva.id);
    return previa ? conciliar(previa, nueva) : nueva;
  });
  return filas.length === actuales.length && filas.every((fila, i) => fila === actuales[i]) ? actuales : filas;
}

export function agruparLecturasObjetivos(publicar: (lectura: ObjetivoPersistente[]) => void) {
  let ultima: ObjetivoPersistente[];
  const cuadro = porCuadro(() => publicar(ultima));
  return {
    recibir(lectura: ObjetivoPersistente[], inmediato = false) {
      ultima = lectura;
      if (inmediato) cuadro.aplicar();
      else cuadro.pedir();
    },
    cancelar: cuadro.cancelar,
  };
}
