import type { TareaVisible } from './tareas.svelte';

export type TareaFases = Pick<TareaVisible, 'id' | 'proyecto' | 'estado' | 'objetivo'>;

/** El contrato no tiene updated_at: usamos las marcas reales del objetivo. */
export function ultimaActividadFases(tarea: TareaFases): number {
  const objetivo = tarea.objetivo;
  return Math.max(0, ...[
    objetivo.creado_en,
    ...objetivo.tareas.map(f => f.integrada_en),
    ...(objetivo.mensajes ?? []).flatMap(m => [m.creado, m.editado, m.entregado_en?.hora]),
  ].map(fecha => Date.parse(fecha ?? '') || 0));
}

export function resolverTareaFases(tareas: readonly TareaFases[], proyecto: string, elegida?: string | null, actividad: ReadonlyMap<string, number> = new Map()) {
  const candidatas = tareas.filter(t => t.proyecto.id === proyecto);
  const recordada = candidatas.find(t => t.id === elegida);
  if (recordada) return recordada.id;
  const prioridad = (t: TareaFases) => t.estado === 'trabajando' || t.objetivo.tareas.some(f => f.estado === 'en_curso') ? 0
    : t.estado === 'necesita' || t.estado === 'error' ? 1 : 2;
  const fecha = (t: TareaFases) => Math.max(ultimaActividadFases(t), actividad.get(t.id) ?? 0);
  return candidatas.sort((a, b) => prioridad(a) - prioridad(b) || fecha(b) - fecha(a) || a.id.localeCompare(b.id))[0]?.id ?? null;
}
