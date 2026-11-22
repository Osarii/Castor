import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { requiereAtencionOperador } from '$lib/servicios/objetivos';

export type EstadoTarjeta = 'trabajando' | 'necesita' | 'hecha' | 'error' | 'dormida';
export type PestanaTarea = 'chat' | 'fases' | 'diff' | 'diseno';

export function estadoTarea(objetivo: ObjetivoPersistente): EstadoTarjeta {
  if (requiereAtencionOperador(objetivo)) return 'necesita';
  if (objetivo.estado === 'en_curso') return 'trabajando';
  if (objetivo.estado === 'verificado') return 'hecha';
  if (objetivo.estado === 'bloqueado' || objetivo.estado === 'cancelado' || objetivo.tareas.some((t) => t.estado === 'fallida')) return 'error';
  return 'dormida';
}

const prioridad: Record<EstadoTarjeta, number> = { necesita: 0, hecha: 1, trabajando: 2, error: 3, dormida: 4 };

export function ordenarSalto<T extends { estado: EstadoTarjeta; fijada?: boolean; titulo: string }>(tareas: T[]): T[] {
  return [...tareas].sort((a, b) => prioridad[a.estado] - prioridad[b.estado] || a.titulo.localeCompare(b.titulo, 'es'));
}

export function contarNoLeidas<T extends { id: string; firma: string }>(tareas: T[], vistas: Record<string, string>): number {
  return tareas.filter((t) => vistas[t.id] !== t.firma).length;
}

export function firmaTarea(objetivo: ObjetivoPersistente): string {
  return [objetivo.estado, objetivo.revision_plan, objetivo.avisos.join('|'), ...objetivo.tareas.map((t) => `${t.id}:${t.estado}:${t.intentos}:${t.motivo}`)].join(';');
}
