import type { Automatizacion, Ejecucion } from './modelo';

export const nombresEjecucion: Record<Ejecucion['estado'], string> = {
  avisada: 'Aviso registrado', pendiente: 'Pendiente de aprobación',
  enviada: 'Envío iniciado', aceptada: 'Solicitud aceptada por el motor',
  error: 'Requiere revisión', cerrada: 'Solicitud cerrada',
};

export const nombresFrecuencia = { una: 'Una vez', diaria: 'Diaria', semanal: 'Semanal' };

export function resumirAutomatizacion(a: Pick<Automatizacion, 'historial' | 'pausada' | 'proxima'>) {
  const ultima = a.historial.at(0) ?? null;
  const pendiente = a.historial.find(e => e.estado === 'pendiente' || e.estado === 'enviada');
  const estado = pendiente ? nombresEjecucion[pendiente.estado]
    : a.pausada ? 'En pausa' : a.proxima === null ? 'Sin próxima ejecución' : 'Programada';
  return { ultima, estado, proxima: a.pausada ? null : a.proxima };
}
