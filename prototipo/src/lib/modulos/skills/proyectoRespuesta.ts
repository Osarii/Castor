import type { ProyectoDestino } from './instalacionModelo';

export function respuestaDelProyecto<T extends { proyectoId: string }>(
  respuesta: T | null, proyecto: ProyectoDestino | null,
): T | null {
  return respuesta?.proyectoId === proyecto?.id ? respuesta : null;
}
