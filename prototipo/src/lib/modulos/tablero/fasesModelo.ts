import type { EstadoFaseHoy, EstadoProyectoHoy, ObjetivoResumido } from '$lib/servicios/planVivo';
import { etiquetaEstadoTarea, type TareaObjetivo } from '$lib/servicios/objetivos';
import { ladosProyecto, textoTrabajo } from '$lib/modulos/hoy/portadaHoyModelo';
import type { FiltroTablero, TareaTablero, armarTablero } from './tableroModelo';

export type FilaTablero = ReturnType<typeof armarTablero>['grupos'][number]['filas'][number];

export const ladosTarea = (fases: readonly EstadoFaseHoy[]) => ladosProyecto(fases.map(estado => ({ estado })));

/**
 * Estado de una tarea. Manda el resumen del motor; si la lista de fases ya cambió y el resumen todavía no,
 * se usa la lista para que la pantalla no cuente dos cosas distintas.
 */
export function estadoTareaTablero(fila: Pick<FilaTablero, 'tarea' | 'filtros' | 'fases'>, resumen?: Pick<ObjetivoResumido, 'estado'>): EstadoProyectoHoy {
  const { tarea: { objetivo }, fases } = fila;
  if (objetivo.cancelado) return 'cancelado';
  const atencion = fases.includes('atencion'), curso = fases.includes('en_curso');
  if (resumen?.estado === 'atencion' && curso && !atencion) return 'trabajando';
  if (resumen?.estado === 'trabajando' && atencion && !curso) return 'atencion';
  if (resumen && !(resumen.estado === 'en_espera' && fila.filtros.necesitan)) return resumen.estado;
  if (atencion || fila.filtros.necesitan) return 'atencion';
  if (curso) return 'trabajando';
  if (fila.filtros.verificadas) return 'terminado';
  return objetivo.pausado ? 'pausado' : 'en_espera';
}

/** Tras un cambio, el resumen puede tardar un par de segundos: mientras cuente el estado anterior no se usan su aviso ni sus acciones. */
export const resumenAlDia = <R extends Pick<ObjetivoResumido, 'estado'>>(estado: EstadoProyectoHoy, resumen?: R): R | undefined =>
  resumen && resumen.estado !== estado && ['atencion', 'trabajando', 'terminado'].includes(resumen.estado) ? undefined : resumen;

/** Posición de la fase en juego: la que espera, la que corre o la próxima. */
export function faseEnJuego(fases: readonly EstadoFaseHoy[]): number | undefined {
  for (const buscado of ['atencion', 'en_curso', 'pendiente'] as const) {
    const i = fases.indexOf(buscado);
    if (i >= 0) return i;
  }
}

/** Título completo de una fase. El criterio trae el título antes de los dos puntos. */
export function tituloFase(fase: Pick<TareaObjetivo, 'criterio' | 'plan_fase'>): string {
  const criterio = fase.criterio.trim().replace(/\s+/g, ' ');
  return fase.plan_fase?.titulo?.trim() || criterio.split(/:\s/, 1)[0].replace(/:$/, '') || 'Sin criterio definido';
}

/** Etiqueta de una fase; la que se está auditando otra vez no figura como detenida. */
export const etiquetaFase = (estado: TareaObjetivo['estado'], alDia: EstadoFaseHoy) =>
  alDia === 'en_curso' && estado !== 'en_curso' ? 'En revisión' : etiquetaEstadoTarea(estado);

export function lineaTarea(estado: EstadoProyectoHoy, fases: readonly EstadoFaseHoy[], resumen?: Pick<ObjetivoResumido, 'agente' | 'ahora'>): { texto: string; tono?: 'curso' | 'atencion' } {
  if (estado === 'atencion') {
    const i = fases.indexOf('atencion');
    return { texto: i < 0 ? 'Te necesita' : `Te necesita, fase ${i + 1}`, tono: 'atencion' };
  }
  if (estado === 'trabajando') return { texto: textoTrabajo({ agente: resumen?.agente }), tono: 'curso' };
  if (estado === 'pausado') return { texto: 'En pausa' };
  if (estado === 'terminado') return { texto: 'Terminado' };
  if (estado === 'cancelado') return { texto: 'Cancelado' };
  return { texto: fases.length ? resumen?.ahora ?? 'En espera' : 'Sin fases todavía' };
}

const filtros: { id: FiltroTablero; texto: string }[] = [
  { id: 'todas', texto: 'Todas' }, { id: 'necesitan', texto: 'Te necesitan' }, { id: 'en_curso', texto: 'En curso' },
  { id: 'verificadas', texto: 'Verificadas' }, { id: 'fallidas', texto: 'Fallidas' },
];
/** Un filtro sin tareas no lleva a nada; el elegido se queda para poder quitarlo. */
export const filtrosConTareas = (resumen: Readonly<Record<FiltroTablero, number>>, elegido: FiltroTablero) =>
  filtros.filter(f => f.id === 'todas' || f.id === elegido || resumen[f.id] > 0);

/** Los objetivos que el motor resume, sin repetir. */
export const candidatosTablero = (tareas: readonly Pick<TareaTablero, 'id'>[]) =>
  [...new Set(tareas.map(t => t.id))].map(objetivo => ({ objetivo, antiguo: false }));
