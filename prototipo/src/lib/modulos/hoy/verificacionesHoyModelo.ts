import type { TareaProyecto } from './hoyModelo';

export function estadosDeFases(tareas: readonly TareaProyecto[]) {
  return new Map(tareas.map(tarea => [tarea.id, new Map(tarea.objetivo.tareas.map(fase => [fase.id, fase.estado]))]));
}

