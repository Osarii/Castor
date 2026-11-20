import type { Recibo } from './orquestacion';

export type Span = { id: string; etiqueta: string; rol: string; agente: string; inicio: number; fin: number; estado: 'hecho' | 'corriendo' | 'error'; detalle: string };
export type ProgresoTraza = { receipts: Recibo[]; active?: { agent: string; role: string; start_ms: number } | null; elapsed_ms?: number };

export function formatMs(ms: number): string {
  return ms < 1000 ? `${Math.round(ms)}ms` : `${Number((ms / 1000).toFixed(ms < 10000 ? 2 : 1))}s`;
}

export function crearTraza(progreso: ProgresoTraza): { spans: Span[]; duracion: number } {
  const spans: Span[] = progreso.receipts.flatMap((r, i) =>
    Number.isFinite(r.start_ms) && Number.isFinite(r.end_ms) && r.end_ms! >= r.start_ms!
      ? [{ id: `r${i}`, etiqueta: r.agent, rol: r.role, agente: r.agent, inicio: r.start_ms!, fin: r.end_ms!, estado: r.exit_code !== 0 ? 'error' as const : 'hecho' as const, detalle: r.termination || r.executable }]
      : []);
  if (progreso.active && Number.isFinite(progreso.active.start_ms) && Number.isFinite(progreso.elapsed_ms)) {
    const a = progreso.active;
    spans.push({ id: 'activo', etiqueta: a.agent, rol: a.role, agente: a.agent, inicio: a.start_ms, fin: Math.max(a.start_ms, progreso.elapsed_ms!), estado: 'corriendo', detalle: 'En curso' });
  }
  spans.sort((a, b) => a.inicio - b.inicio || a.id.localeCompare(b.id));
  return { spans, duracion: Math.max(0, ...spans.map((s) => s.fin), progreso.elapsed_ms ?? 0) };
}

export function marcasTiempo(duracion: number): number[] {
  if (duracion <= 0) return [0];
  const pasos = [50, 100, 250, 500, 1000, 2000, 2500, 5000, 10000, 30000, 60000];
  const paso = pasos.find((p) => Math.ceil(duracion / p) <= 7) ?? Math.ceil(duracion / 420000) * 60000;
  return Array.from({ length: Math.floor(duracion / paso) + 1 }, (_, i) => i * paso);
}
