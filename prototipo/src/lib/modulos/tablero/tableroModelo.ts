import type { Proyecto } from '$lib/tipos';
import type { EstadoTarea, ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { EstadoFaseHoy, ObjetivoResumido } from '$lib/servicios/planVivo';

type ProyectoTablero = Pick<Proyecto, 'id' | 'nombre'>;
export type TareaTablero = { id: string; titulo: string; proyecto: ProyectoTablero; objetivo: Pick<ObjetivoPersistente, 'tareas'> & Partial<Pick<ObjetivoPersistente, 'estado' | 'pausado' | 'cancelado' | 'creado_en'>> };
export type FiltroTablero = 'todas' | 'necesitan' | 'en_curso' | 'verificadas' | 'fallidas';

type Resumidos = ReadonlyMap<string, Pick<ObjetivoResumido, 'fases'>>;

/** El mismo criterio del motor. Una auditoría incompleta que él ya está revisando de nuevo cuenta como en curso. */
export function estadoFase(estado: EstadoTarea, resumido?: EstadoFaseHoy): EstadoFaseHoy {
  if (estado === 'verificada' || estado === 'en_curso' || estado === 'pendiente' || estado === 'descartada') return estado;
  return estado === 'auditoria_incompleta' && resumido === 'en_curso' ? 'en_curso' : 'atencion';
}

function avance(tarea: TareaTablero, resumen?: Pick<ObjetivoResumido, 'fases'>) {
  const fases = tarea.objetivo.tareas;
  const estados = fases.map((f, i) => estadoFase(f.estado, resumen?.fases[i]?.estado));
  let verificadas = 0, fallidas = false;
  let necesitan = tarea.objetivo.estado === 'esperando_operador' || tarea.objetivo.estado === 'bloqueado';
  let en_curso = false;
  for (const [i, fase] of fases.entries()) {
    verificadas += Number(fase.estado === 'verificada');
    necesitan ||= estados[i] === 'atencion' || (fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0);
    en_curso ||= estados[i] === 'en_curso';
    fallidas ||= fase.estado === 'fallida' || fase.estado === 'fallida_auditoria';
  }
  // El objetivo sigue abierto mientras espera una decisión o está en pausa, pero nadie trabaja.
  en_curso ||= tarea.objetivo.estado === 'en_curso' && !tarea.objetivo.pausado && !necesitan;
  return { fases: estados, total: fases.length, verificadas, filtros: { necesitan, en_curso, verificadas: fases.length > 0 && verificadas === fases.length, fallidas } };
}

/** Primero lo que espera una decisión y después lo que trabaja. */
const urgencia = ({ filtros }: { filtros: { necesitan: boolean; en_curso: boolean } }) => filtros.necesitan ? 2 : Number(filtros.en_curso);

export function armarTablero(proyectos: readonly ProyectoTablero[], tareas: readonly TareaTablero[], resumidos?: Resumidos) {
  const porProyecto = new Map<string, TareaTablero[]>();
  const ids = new Set(proyectos.map(p => p.id));
  let cantidad = 0;
  for (const tarea of tareas) {
    if (!ids.has(tarea.proyecto.id)) continue;
    const grupo = porProyecto.get(tarea.proyecto.id) ?? [];
    grupo.push(tarea);
    porProyecto.set(tarea.proyecto.id, grupo);
  }
  const grupos = proyectos.map(proyecto => ({
    proyecto,
    filas: rondas(porProyecto.get(proyecto.id) ?? []).map(tarea => ({
      tarea,
      ...avance(tarea, resumidos?.get(tarea.id)),
      celdas: tarea.objetivo.tareas,
    })).sort((a, b) => prioridad(b) - prioridad(a)),
  }));
  for (const grupo of grupos) {
    for (const fila of grupo.filas) cantidad = Math.max(cantidad, fila.total);
  }
  const columnas = Array.from({ length: cantidad }, (_, i) => i + 1);
  return { columnas, grupos };
}

export function filtrarTablero(tablero: ReturnType<typeof armarTablero>, filtro: FiltroTablero, busqueda: string) {
  const texto = normalizar(busqueda.trim());
  const resumen = { todas: 0, necesitan: 0, en_curso: 0, verificadas: 0, fallidas: 0 };
  const sinTareas = [];
  const grupos = [];
  for (const grupo of tablero.grupos) {
    const coincideProyecto = normalizar(grupo.proyecto.nombre).includes(texto);
    if (!grupo.filas.length && coincideProyecto && filtro === 'todas') sinTareas.push(grupo.proyecto);
    const candidatas = grupo.filas.filter(f => coincideProyecto || normalizar(f.tarea.titulo).includes(texto)
      || normalizar(tituloRonda(f.tarea)).includes(texto));
    if (candidatas.length) {
      resumen.todas++;
      for (const clave of ['necesitan', 'en_curso', 'verificadas', 'fallidas'] as const)
        resumen[clave] += Number(candidatas.some(f => f.filtros[clave]));
    }
    const filas = candidatas.filter(f => filtro === 'todas' || f.filtros[filtro]);
    if (filas.length) grupos.push({
      ...grupo, principal: grupo.filas[0], filas, cantidad: grupo.filas.length,
      verificadas: grupo.filas.reduce((s, f) => s + f.verificadas, 0),
      total: grupo.filas.reduce((s, f) => s + f.total, 0),
    });
  }
  grupos.sort((a, b) => urgencia(b.principal) - urgencia(a.principal));
  return { grupos, sinTareas, resumen };
}

function normalizar(texto: string) {
  return texto.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLocaleLowerCase('es');
}

export function tituloRonda(t: Pick<TareaTablero, 'titulo' | 'proyecto'>) {
  const nombre = t.proyecto.nombre.trim();
  const titulo = t.titulo.trim();
  const prefijo = titulo.slice(0, nombre.length);
  const sufijo = titulo.slice(nombre.length);
  const coincide = prefijo.localeCompare(nombre, 'es', { sensitivity: 'accent' }) === 0;
  const resto = coincide && (!sufijo || /^[,.:–— -]/.test(sufijo))
    ? sufijo.replace(/^[,.:–— -]+/, '') : titulo;
  return resto ? resto.charAt(0).toUpperCase() + resto.slice(1) : 'Primera ronda';
}

export function rondas<T extends TareaTablero>(tareas: readonly T[], abierta?: string | null) {
  const mostrarTodas = tareas.every(t => t.objetivo.cancelado);
  const visibles = tareas.filter(t => mostrarTodas || !t.objetivo.cancelado || t.id === abierta);
  // El orden de llegada es el único dato común si faltan fechas.
  if (visibles.every(t => Number.isFinite(Date.parse(t.objetivo.creado_en ?? '')))) {
    visibles.sort((a, b) => Date.parse(b.objetivo.creado_en!) - Date.parse(a.objetivo.creado_en!));
  }
  return visibles;
}

function prioridad(fila: ReturnType<typeof avance> & { tarea: TareaTablero }) {
  const o = fila.tarea.objetivo;
  if (o.cancelado || o.estado === 'verificado') return 0;
  if (fila.filtros.necesitan) return 4;
  if (o.pausado || o.estado === 'pausado') return 1;
  if (fila.filtros.en_curso) return 3;
  const enEspera = fila.fases.includes('pendiente') || (!fila.total && o.estado === 'en_curso');
  return enEspera ? 2 : 0;
}

export function manda<T extends TareaTablero>(tareas: readonly T[]) {
  return rondas(tareas).map(tarea => ({ tarea, ...avance(tarea) }))
    .sort((a, b) => prioridad(b) - prioridad(a))[0]?.tarea;
}
