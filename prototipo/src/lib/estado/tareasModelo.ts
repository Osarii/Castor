import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { requiereAtencionOperador } from '$lib/servicios/objetivos';

import { faseConAuditoriaIncompleta, tituloAuditoriaIncompleta } from '$lib/modulos/persistente/auditoriaModelo';
import { hayCorridaDetenida } from '$lib/modulos/persistente/corridaDetenida';

export type EstadoTarjeta = 'trabajando' | 'necesita' | 'hecha' | 'error' | 'dormida';
export type PestanaTarea = 'chat' | 'fases' | 'diff' | 'diseno';

export function estadoTarea(objetivo: ObjetivoPersistente): EstadoTarjeta {
  if (hayCorridaDetenida(objetivo)) return 'necesita';
  if (!objetivo.cancelado && faseConAuditoriaIncompleta(objetivo.tareas)) return 'necesita';
  if (!objetivo.cancelado && objetivo.tareas.some(t => t.estado === 'fallida_auditoria') && !objetivo.tareas.some(t => t.estado === 'en_curso')) return 'error';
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

/** Siguiente tarea que necesita al operador, en ciclo: empieza después de la actual y da la vuelta. */
export function siguienteQueNecesita<T extends { id: string; estado: EstadoTarjeta }>(tareas: T[], actualId?: string | null): T | null {
  if (!tareas.some((t) => t.estado === 'necesita')) return null;
  const inicio = tareas.findIndex((t) => t.id === actualId);
  for (let paso = 1; paso <= tareas.length; paso++) {
    const candidata = tareas[(inicio + paso) % tareas.length];
    if (candidata.estado === 'necesita') return candidata;
  }
  return null;
}

export type PasoSiguiente = { titulo: string; texto: string; accion: PestanaTarea | null; etiqueta: string | null };

/** Qué debe hacer el operador ahora, según el estado real de la tarea y la pestaña que mira. Nunca inicia nada por sí solo. */
export function pasoSiguiente(estado: EstadoTarjeta, pestana: PestanaTarea): PasoSiguiente {
  if (estado === 'necesita') {
    return pestana === 'fases'
      ? { titulo: 'Esta tarea te necesita', texto: 'Revisa la fase marcada y decide en esa fase si continúa. Continuar puede iniciar agentes y gastar cuota.', accion: null, etiqueta: null }
      : { titulo: 'Esta tarea te necesita', texto: 'Una fase espera tu decisión. Continuar puede iniciar agentes y gastar cuota; solo ocurre cuando tú lo pulsas.', accion: 'fases', etiqueta: 'Revisar fases' };
  }
  if (estado === 'error') return { titulo: 'La tarea tuvo un problema', texto: 'Mira qué fase falló y cuál fue el motivo antes de reintentar.', accion: pestana === 'fases' ? null : 'fases', etiqueta: pestana === 'fases' ? null : 'Ver qué falló' };
  if (estado === 'trabajando') return { titulo: 'Un agente está trabajando', texto: 'No hace falta que hagas nada. Te avisamos cuando termine o necesite tu decisión.', accion: pestana === 'chat' ? null : 'chat', etiqueta: pestana === 'chat' ? null : 'Ver el avance' };
  if (estado === 'hecha') return { titulo: 'Tarea terminada', texto: 'Revisa los cambios antes de darla por buena.', accion: pestana === 'diff' ? null : 'diff', etiqueta: pestana === 'diff' ? null : 'Revisar cambios' };
  return { titulo: 'Tarea en reposo', texto: 'Está en pausa y no gasta cuota. Abre las fases para iniciarla cuando quieras.', accion: pestana === 'fases' ? null : 'fases', etiqueta: pestana === 'fases' ? null : 'Abrir fases' };
}

/** Frase corta para la fila de la bandeja, sacada solo de las fases reales del objetivo. */
export function resumenTarea(objetivo: ObjetivoPersistente, estado: EstadoTarjeta = estadoTarea(objetivo)): string {
  if (hayCorridaDetenida(objetivo)) return 'Corrida detenida · Reanudar o Cancelar';
  const fases = objetivo.tareas;
  const auditoria = faseConAuditoriaIncompleta(fases);
  if (estado === 'necesita' && auditoria) return tituloAuditoriaIncompleta(auditoria.motivo);
  if (estado === 'error' && fases.some(t => t.estado === 'fallida_auditoria')) return 'Fallida por auditoría';
  const total = fases.length;
  const n = (i: number) => (total > 1 ? `fase ${i + 1} de ${total}` : 'la fase');
  const nombre = (i: number) => (fases[i]?.criterio ? ` · ${fases[i].criterio}` : '');
  if (estado === 'necesita') {
    const i = fases.findIndex((t) => t.estado === 'esperando_aprobacion' || t.estado === 'bloqueada' || (t.estado === 'pendiente' && t.revision_manual && t.intentos === 0));
    return i >= 0 ? `Aprobar ${n(i)}${nombre(i)}` : 'Espera tu decisión';
  }
  if (estado === 'error') {
    const i = fases.findIndex((t) => t.estado === 'fallida' || t.estado === 'bloqueada');
    const motivo = i >= 0 ? fases[i].motivo?.trim() : '';
    if (i >= 0) return `Falló ${n(i)}${motivo ? `: ${motivo}` : ''}`;
    return objetivo.estado === 'cancelado' ? 'Cancelada' : 'Bloqueada';
  }
  if (estado === 'trabajando') {
    const i = fases.findIndex((t) => t.estado === 'en_curso');
    const agente = i >= 0 ? fases[i].agentes?.[0] : '';
    return i >= 0 ? `${agente ? `${agente} trabaja en` : 'En curso:'} ${n(i)}${nombre(i)}` : 'En curso';
  }
  if (estado === 'hecha') return total ? `Verificada · ${total} ${total === 1 ? 'fase' : 'fases'}` : 'Verificada';
  return 'En pausa, no gasta cuota';
}
