import type { TareaVisible } from '$lib/estado/tareas.svelte';
import { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
import { leerAgenteTraza, type AgenteTraza } from '$lib/modulos/persistente/trazaAgente';
import { agenteDelPaso } from '$lib/modulos/persistente/corridaVivaModelo';
import type { PasoActividadRust, PasoVivoCorrida } from '$lib/servicios/vistaFases';
import type { FilaConsumo } from '$lib/servicios/consumo';
import { consumoDelDia } from '$lib/modulos/ajustes/consumoVistaModelo';
import type { Proyecto } from '$lib/tipos';

export type TareaProyecto = Pick<TareaVisible, 'id' | 'proyecto' | 'objetivo' | 'estado'>;

export function agruparTareas<T extends TareaProyecto>(tareas: readonly T[]) {
  const grupos = new Map<string, T[]>();
  for (const tarea of tareas) {
    const id = tarea.proyecto.id;
    const grupo = grupos.get(id);
    if (grupo) grupo.push(tarea);
    else grupos.set(id, [tarea]);
  }
  return grupos;
}

export function progresoProyecto(tareas: readonly TareaProyecto[]) {
  const fases = tareas.flatMap(tarea => tarea.objetivo.tareas);
  return { hechas: fases.filter(f => f.estado === 'verificada').length, total: fases.length };
}

export function faseActual(tareas: readonly TareaProyecto[]) {
  const fases = tareas.flatMap(tarea => tarea.objetivo.tareas);
  for (const candidata of [
    (f: typeof fases[number]) => f.estado === 'auditoria_incompleta' || f.estado === 'esperando_aprobacion' || f.estado === 'bloqueada',
    (f: typeof fases[number]) => f.estado === 'en_curso',
    (f: typeof fases[number]) => f.estado === 'pendiente',
  ]) {
    const indice = fases.findIndex(candidata);
    if (indice >= 0) return indice;
  }
  return -1;
}

export function faseParaAprobar(tarea: TareaProyecto) {
  if (tarea.estado !== 'necesita') return;
  const decision = decisionTarea(tarea.objetivo);
  if (decision?.accion === 'aprobar') return tarea.objetivo.tareas[decision.numero - 1];
}

export function actualizarAgentes(activos: ReadonlyMap<string, NonNullable<ReturnType<typeof leerAgenteTraza>>>, pasos: readonly PasoActividadRust[], pasoVivo?: PasoVivoCorrida | null) {
  if (pasoVivo !== undefined) {
    const agente = agenteDelPaso(pasoVivo);
    if (!agente) return activos.size ? new Map<string, AgenteTraza>() : activos;
    const id = `${agente.nombre}:${agente.rol ?? ''}`;
    return activos.size === 1 && activos.has(id) ? activos : new Map([[id, agente]]);
  }
  let siguientes: Map<string, NonNullable<ReturnType<typeof leerAgenteTraza>>> | undefined;
  for (const paso of pasos) {
    const agente = leerAgenteTraza(paso.titulo);
    if (!agente) continue;
    const id = `${agente.nombre}:${agente.rol ?? ''}`;
    const presente = (siguientes ?? activos).has(id);
    if (paso.tipo === 'fin') {
      if (presente) (siguientes ??= new Map(activos)).delete(id);
    } else if (!presente && (paso.tipo === 'salida' || paso.en_curso)) {
      (siguientes ??= new Map(activos)).set(id, agente);
    }
  }
  return siguientes ?? activos;
}

const formatoDia = new Intl.DateTimeFormat('es-CR', { weekday: 'long', day: 'numeric', month: 'long' });
export function fechaHoy(fecha: Date) {
  const texto = formatoDia.format(fecha).toLocaleLowerCase('es-CR');
  return texto[0].toLocaleUpperCase('es-CR') + texto.slice(1);
}

export const CLAVE_PLEGADO_HOY = 'quimera:hoy:plegado';
export const seccionesHoy = [
  { id: 'hoy', titulo: 'Te necesita' },
  { id: 'en-curso', titulo: 'En curso' },
  { id: 'terminadas-hoy', titulo: 'Terminadas hoy' },
] as const;
export type IdSeccionHoy = typeof seccionesHoy[number]['id'];
type PlegadoHoy = Record<IdSeccionHoy, boolean>;

export function leerPlegadoHoy(almacen?: Pick<Storage, 'getItem'>): PlegadoHoy {
  const plegado: PlegadoHoy = { hoy: false, 'en-curso': false, 'terminadas-hoy': true };
  try {
    const datos = JSON.parse(almacen?.getItem(CLAVE_PLEGADO_HOY) ?? '{}');
    for (const { id } of seccionesHoy) if (typeof datos?.[id] === 'boolean') plegado[id] = datos[id];
  } catch { /* Se mantienen las preferencias de la sesión. */ }
  return plegado;
}

export function guardarPlegadoHoy(plegado: PlegadoHoy, almacen?: Pick<Storage, 'setItem'>) {
  try { almacen?.setItem(CLAVE_PLEGADO_HOY, JSON.stringify(plegado)); }
  catch { /* Se mantienen las preferencias de la sesión. */ }
}

export function seccionAbierta(cantidad: number, plegada: boolean) {
  return cantidad > 0 && !plegada;
}

export function tareasEnHoy<T extends TareaProyecto>(tareas: readonly T[], reservadas: Readonly<Record<string, T>> = {}) {
  const necesitan = new Map<string, T>();
  const enCurso: T[] = [];
  for (const tarea of tareas) {
    if (tarea.estado === 'necesita') necesitan.set(tarea.id, tarea);
    else if (tarea.objetivo.estado !== 'verificado' && !reservadas[tarea.id] &&
      (tarea.estado === 'trabajando' || tarea.objetivo.tareas.some(fase => fase.estado === 'en_curso'))) enCurso.push(tarea);
  }
  for (const tarea of Object.values(reservadas)) necesitan.set(tarea.id, tarea);
  return { necesitan: [...necesitan.values()], enCurso };
}

export function resumenEnCalma<P extends Pick<Proyecto, 'id' | 'estadoTexto'>, T extends TareaProyecto>(
  pendientes: number, proyectos: readonly P[], verificadas: readonly T[], fechas: Readonly<Record<string, number>>,
) {
  if (pendientes) return null;
  let ultimoCierre: { tarea: T; fecha: number } | undefined;
  for (const tarea of verificadas) {
    const fecha = fechas[tarea.id];
    if (tarea.objetivo.estado === 'verificado' && Number.isFinite(fecha) && (!ultimoCierre || fecha > ultimoCierre.fecha)) {
      ultimoCierre = { tarea, fecha };
    }
  }
  // El servicio de proyectos ya entrega los proyectos por fecha de creación descendente.
  return { recientes: proyectos.slice(0, 5), ultimoCierre };
}

const diaConsumo = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
export function llamadasRegistradasHoy(filas: FilaConsumo[], fecha: Date) {
  const llamadas = consumoDelDia(filas, diaConsumo.format(fecha)).reduce((total, fila) => total + fila.recibos.length, 0);
  return llamadas || undefined;
}
