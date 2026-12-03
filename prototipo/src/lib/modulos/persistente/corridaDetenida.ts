import type { ObjetivoPersistente, TareaObjetivo } from '$lib/servicios/objetivos';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';

export function respondioTrasDespertar(pasos: PasoActividadRust[], despertarMs: number): boolean {
  return pasos.some(p => p.tipo === 'salida' && (p.ts ?? 0) >= despertarMs && Boolean(p.cuerpo?.length));
}

export function corridaDetenida(tarea: Pick<TareaObjetivo, 'estado' | 'motivo'>): boolean {
  return ['parcial', 'esperando_aprobacion'].includes(tarea.estado) && tarea.motivo.startsWith('SILENCIO:');
}

export function avisoDetencion(tarea: Pick<TareaObjetivo, 'motivo'>): string {
  const marca = /\[desde_ms=(\d+)\]/.exec(tarea.motivo);
  const fecha = marca ? new Date(Number(marca[1])) : null;
  const hora = fecha && Number.isFinite(fecha.getTime())
    ? fecha.toLocaleTimeString('es-CR', { hour: '2-digit', minute: '2-digit', hour12: false }) : null;
  return `Esta corrida parece detenida${hora ? ` desde las ${hora}` : ''}`;
}

export function hayCorridaDetenida(objetivo: Pick<ObjetivoPersistente, 'tareas' | 'cancelado'>): boolean {
  return !objetivo.cancelado && objetivo.tareas.some(corridaDetenida);
}

export function motivoCorrida(motivo: string): string {
  return motivo.startsWith('SILENCIO:')
    ? motivo.replace(/^SILENCIO:\s*/, '').replace(/\s*\[desde_ms=\d+\]/, '') : motivo;
}
