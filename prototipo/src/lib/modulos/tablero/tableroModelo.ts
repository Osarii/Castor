import type { Proyecto } from '$lib/tipos';
import type { ObjetivoPersistente, TareaObjetivo } from '$lib/servicios/objetivos';

type ProyectoTablero = Pick<Proyecto, 'id' | 'nombre'>;
export type TareaTablero = { id: string; titulo: string; proyecto: ProyectoTablero; objetivo: Pick<ObjetivoPersistente, 'tareas'> };

export function armarTablero(proyectos: readonly ProyectoTablero[], tareas: readonly TareaTablero[]) {
  const porProyecto = new Map<string, TareaTablero[]>();
  const ids = new Set(proyectos.map(p => p.id));
  let cantidad = 0;
  for (const tarea of tareas) {
    if (!ids.has(tarea.proyecto.id)) continue;
    const grupo = porProyecto.get(tarea.proyecto.id) ?? [];
    grupo.push(tarea);
    porProyecto.set(tarea.proyecto.id, grupo);
    cantidad = Math.max(cantidad, tarea.objetivo.tareas.length);
  }
  const columnas = Array.from({ length: cantidad }, (_, i) => i + 1);
  const grupos = proyectos.map(proyecto => ({
    proyecto,
    filas: (porProyecto.get(proyecto.id) ?? []).map(tarea => ({
      tarea,
      celdas: columnas.map((_, i): TareaObjetivo | null => tarea.objetivo.tareas[i] ?? null),
    })),
  }));
  return { columnas, grupos };
}
