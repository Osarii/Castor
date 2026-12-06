import type { Proyecto } from '$lib/tipos';
import { armarTablero, filtrarTablero, type TareaTablero } from './tableroModelo';

export function resumirTablero<P extends Pick<Proyecto, 'id' | 'nombre' | 'estado'>, T extends TareaTablero>(
  proyectos: readonly P[], tareas: readonly T[], cierres: Readonly<Record<string, number>>, hoy: Date,
) {
  const tablero = armarTablero(proyectos, tareas);
  const { resumen } = filtrarTablero(tablero, 'todas', '');
  const activos = new Set(tablero.grupos.filter(g => g.filas.some(f => f.filtros.en_curso || f.filtros.necesitan)).map(g => g.proyecto.id));
  const { terminadas, sinFecha } = cierresDelDia(tareas, cierres, hoy);
  return {
    necesitan: resumen.necesitan,
    enCurso: resumen.en_curso,
    terminadas,
    sinFecha,
    proyectos: proyectos.filter(proyecto => proyecto.estado === 'curso' || activos.has(proyecto.id)),
  };
}

export function cierresDelDia<T extends Pick<TareaTablero, 'id' | 'objetivo'>>(
  tareas: readonly T[], cierres: Readonly<Record<string, number>>, hoy: Date,
) {
  const inicio = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate()).getTime();
  const final = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() + 1).getTime();
  let sinFecha = 0;
  const terminadas = tareas.flatMap(tarea => {
    if (tarea.objetivo.estado !== 'verificado') return [];
    const fecha = cierres[tarea.id];
    if (!Number.isFinite(fecha)) sinFecha++;
    return fecha >= inicio && fecha < final ? [{ tarea, fecha }] : [];
  }).sort((a, b) => b.fecha - a.fecha);
  return { terminadas, sinFecha };
}
