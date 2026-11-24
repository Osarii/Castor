import type { ReporteEscucha } from '$lib/servicios/escucha';

export type FiltrosReportes = { consulta: string; estado: string; tipo: string; prioridad: string };

/** Filtra la bandeja por texto (referencia, título, descripción, pasos, esperado o contacto) y por estado, tipo y prioridad. */
export function filtrarReportes(reportes: ReporteEscucha[], f: FiltrosReportes): ReporteEscucha[] {
  const q = f.consulta.trim().toLowerCase();
  return reportes.filter((r) => {
    if (f.estado !== 'todos' && r.status !== f.estado) return false;
    if (f.tipo !== 'todos' && r.kind !== f.tipo) return false;
    if (f.prioridad !== 'todos' && r.priority !== f.prioridad) return false;
    if (!q) return true;
    return [r.id.slice(0, 8), r.title, r.description, r.steps, r.expected, r.name, r.email].some((t) => t?.toLowerCase().includes(q));
  });
}
