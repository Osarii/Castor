import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import type { TareaVisible } from '$lib/estado';
import type { verificacionesDesdeBitacora } from '$lib/shell/actividadModelo';

export function colaDeVerificaciones(tareas: readonly TareaVisible[], cierres: Record<string, Pick<ReturnType<typeof verificacionesDesdeBitacora>, 'fases'>>, hoy: Date) {
  const semana = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - 6);
  const ultimoDia = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() + 1);
  const filas = tareas.flatMap(tarea => tarea.objetivo.tareas.flatMap((fase, indice) => {
    const fecha = cierres[tarea.id]?.fases[fase.id];
    return fase.estado === 'verificada' && Number.isFinite(fecha) && fecha < +ultimoDia ? [{ tarea, fase, indice, fecha }] : [];
  })).sort((a, b) => b.fecha - a.fecha);
  return { recientes: filas.filter(fila => fila.fecha >= +semana), ultima: filas[0] };
}

export function resumenDeHoy(decisiones: number, enCurso: number) {
  return [
    { valor: decisiones, etiqueta: decisiones === 1 ? 'espera tu decisión' : 'esperan tu decisión' },
    { valor: enCurso, etiqueta: 'en marcha' },
  ];
}

export type FilaHoy = { tarea: string; fase?: string; grupo: 'decision' | 'curso' | 'verificada' };

export function claveFilaHoy({ tarea, fase, grupo }: FilaHoy) {
  return JSON.stringify([grupo, tarea, fase]);
}

export function trasladosDeHoy(origenes: readonly FilaHoy[], siguientes: readonly FilaHoy[],
  estados: ReadonlyMap<string, ReadonlyMap<string, string>>) {
  const porClave = new Map(siguientes.map(fila => [claveFilaHoy(fila), fila]));
  const decisiones = new Map(siguientes.filter(fila => fila.grupo === 'decision').map(fila => [fila.tarea, fila]));
  const movidas = new Map<string, FilaHoy>();
  const esperandoFecha: FilaHoy[] = [];
  for (const origen of origenes) {
    if (origen.grupo !== 'curso' || porClave.has(claveFilaHoy(origen))) continue;
    const verificada = origen.fase !== undefined && estados.get(origen.tarea)?.get(origen.fase) === 'verificada';
    const cierre = verificada ? porClave.get(claveFilaHoy({ ...origen, grupo: 'verificada' })) : undefined;
    const destino = verificada ? cierre : decisiones.get(origen.tarea);
    if (destino) movidas.set(claveFilaHoy(destino), origen);
    else if (verificada) esperandoFecha.push(origen);
  }
  return { movidas, esperandoFecha };
}

const hitos: Record<string, string> = {
  comando: 'Ejecutó un comando', edicion: 'Editó un archivo', lectura: 'Leyó un archivo',
  archivo: 'Registró un archivo', texto: 'Envió un mensaje', salida: 'Registró actividad', fin: 'Terminó un paso',
};
export function hitoActivo(pasos: readonly PasoActividadRust[], previo?: { inicio?: number; ultimo?: string; ultimoEn?: number }) {
  const util = [...pasos].reverse().find(paso => paso.fallo || Object.hasOwn(hitos, paso.tipo));
  return { inicio: previo?.inicio ?? pasos.find(paso => paso.ts != null)?.ts ?? undefined,
    ultimoEn: util?.ts ?? previo?.ultimoEn,
    ultimo: util ? (util.fallo ? 'Un paso registró un error' : hitos[util.tipo]) : previo?.ultimo };
}
