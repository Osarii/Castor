import type { EventoObjetivo, TareaObjetivo } from '$lib/servicios/objetivos';

export type Alcance = 'fase' | 'aprobacion' | 'todo';
type MisionDeFase = Pick<TareaObjetivo, 'mision' | 'historial_misiones'>;
export function misionesDeFases(fases: readonly MisionDeFase[]) {
  return [...new Set(fases.flatMap(fase => [...(fase.historial_misiones ?? []), fase.mision].filter((id): id is string => !!id)))];
}

export function misionesAntesDeAprobar(eventos: readonly EventoObjetivo[]) {
  const aprobacion = [...eventos].reverse().find(evento => evento.tipo === 'aprobar_tarea');
  const documento = aprobacion?.documento;
  if (!documento || typeof documento !== 'object' || !('tareas' in documento) || !Array.isArray(documento.tareas)) return;
  return new Set(misionesDeFases(documento.tareas));
}

export function estadoDelParche(parche: string) {
  if (/^new file mode /m.test(parche)) return 'Nuevo';
  if (/^deleted file mode /m.test(parche)) return 'Borrado';
  return 'Modificado';
}
