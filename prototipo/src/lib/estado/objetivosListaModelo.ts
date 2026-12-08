import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { ConversacionProyecto } from './chats.svelte';
import type { ImportacionProyecto } from '$lib/modulos/importacion/importacionModelo';

export function idsObjetivosVinculados(conversacion?: ConversacionProyecto, importacion?: ImportacionProyecto): string[] {
  return [...new Set([
    importacion?.estado === 'aceptado' ? importacion.id : undefined,
    conversacion?.objetivoActivoId,
    ...(conversacion?.mensajes ?? []).flatMap(mensaje => [mensaje.planObjetivoCreadoId, mensaje.objetivoId]),
  ].filter((id): id is string => !!id))];
}

export function conciliarObjetivos(actuales: ObjetivoPersistente[], nuevos: ObjetivoPersistente[]) {
  const porId = new Map(actuales.map(objetivo => [objetivo.id, objetivo]));
  const filas = nuevos.map(nuevo => {
    const previo = porId.get(nuevo.id);
    return previo && JSON.stringify(previo) === JSON.stringify(nuevo) ? previo : nuevo;
  });
  return filas.length === actuales.length && filas.every((fila, i) => fila === actuales[i]) ? actuales : filas;
}
