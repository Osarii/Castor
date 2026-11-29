import type { EstadoTarjeta } from '$lib/estado/tareasModelo';

export type FiltroArbol = 'todas' | 'trabajando' | 'necesita';

export function gruposArbol<P extends { id: string; nombre: string }, T extends { proyecto: { id: string }; titulo: string; estado: EstadoTarjeta }>(proyectos: P[], tareas: T[], filtro: FiltroArbol) {
  const porProyecto = new Map<string, T[]>();
  for (const tarea of tareas) {
    const grupo = porProyecto.get(tarea.proyecto.id);
    if (grupo) grupo.push(tarea); else porProyecto.set(tarea.proyecto.id, [tarea]);
  }
  return proyectos.flatMap(proyecto => {
    const todas = porProyecto.get(proyecto.id) ?? [];
    const visibles = todas.filter(t => filtro === 'todas' || t.estado === filtro);
    if (!visibles.length && filtro !== 'todas') return [];
    return [{ proyecto, tareas: visibles, total: todas.length, trabajando: todas.filter(t => t.estado === 'trabajando').length, necesitan: todas.filter(t => t.estado === 'necesita').length }];
  });
}
