import { manda, type TareaTablero } from '../tablero/tableroModelo';
import { tituloFase } from '../tablero/fasesModelo';
import type { EstadoTarea } from '$lib/modulos/persistente/contrato';

export function contarTareasPendientes(tareas: readonly { estado: string }[]): number {
  return tareas.filter(tarea => tarea.estado === 'necesita' || tarea.estado === 'error').length;
}

const estados = {
  necesita: { orden: 0, texto: 'Te necesita' },
  curso: { orden: 1, texto: 'En curso' },
  pendiente: { orden: 2, texto: 'En pausa' },
  terminado: { orden: 3, texto: 'Terminado' },
  vacio: { orden: 4, texto: 'Sin tareas' },
} as const;

export function estadoProyecto(tareas: readonly { estado: string }[], integrado: boolean) {
  if (contarTareasPendientes(tareas)) return estados.necesita;
  if (tareas.some(t => t.estado === 'trabajando')) return estados.curso;
  if (!tareas.length) return estados.vacio;
  if (tareas.every(t => t.estado === 'hecha')) return integrado ? estados.terminado : { orden: 3, texto: 'Tareas terminadas' };
  return estados.pendiente;
}

export function ordenarProyectos<T>(proyectos: readonly T[], estado: (proyecto: T) => { orden: number }) {
  return proyectos.map(proyecto => ({ proyecto, orden: estado(proyecto).orden }))
    .sort((a, b) => a.orden - b.orden).map(a => a.proyecto);
}

const tonosFase: Record<EstadoTarea, 'verificada' | 'activa' | 'atencion' | 'pendiente'> = {
  verificada: 'verificada', en_curso: 'activa', esperando_aprobacion: 'atencion',
  fallida: 'atencion', fallida_auditoria: 'atencion', auditoria_incompleta: 'atencion',
  bloqueada: 'atencion', parcial: 'atencion', pendiente: 'pendiente', descartada: 'pendiente',
};

export function segmentosProyecto(tareas: readonly {
  id: string; titulo: string; objetivo: { tareas: readonly { id: string; estado: EstadoTarea }[] };
}[]) {
  return tareas.flatMap(t => t.objetivo.tareas.map((fase, i) => ({
    id: JSON.stringify([t.id, fase.id]), tarea: t.id, fase: fase.id, numero: i + 1,
    titulo: t.titulo, estado: fase.estado, tono: tonosFase[fase.estado],
  })));
}

export function fasesDeLaTira(tareas: readonly TareaTablero[]) {
  const ronda = manda(tareas);
  if (!ronda) return [];
  const segmentos = segmentosProyecto([ronda]);
  if (tareas.length === 1) return segmentos;
  return segmentos.map((segmento, i) => ({
    ...segmento, titulo: tituloFase(ronda.objetivo.tareas[i]),
  }));
}
