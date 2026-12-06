export function contarTareasPendientes(tareas: readonly { estado: string }[]): number {
  return tareas.filter(tarea => tarea.estado === 'necesita' || tarea.estado === 'error').length;
}
