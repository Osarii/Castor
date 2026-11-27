import type { Proyecto } from '$lib/tipos';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';

type ProyectoTablero = Pick<Proyecto, 'id' | 'nombre'>;
export type TareaTablero = { id: string; titulo: string; proyecto: ProyectoTablero; objetivo: Pick<ObjetivoPersistente, 'tareas'> & Partial<Pick<ObjetivoPersistente, 'estado'>> };
export type FiltroTablero = 'todas' | 'necesitan' | 'en_curso' | 'verificadas' | 'fallidas';

function avance(tarea: TareaTablero) {
  const fases = tarea.objetivo.tareas;
  let verificadas = 0, fallidas = false;
  let necesitan = tarea.objetivo.estado === 'esperando_operador' || tarea.objetivo.estado === 'bloqueado';
  let en_curso = tarea.objetivo.estado === 'en_curso';
  for (const fase of fases) {
    verificadas += Number(fase.estado === 'verificada');
    necesitan ||= fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada' || fase.estado === 'parcial' || (fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0);
    en_curso ||= fase.estado === 'en_curso';
    fallidas ||= fase.estado === 'fallida';
  }
  return { total: fases.length, verificadas, filtros: { necesitan, en_curso, verificadas: fases.length > 0 && verificadas === fases.length, fallidas } };
}

export function armarTablero(proyectos: readonly ProyectoTablero[], tareas: readonly TareaTablero[]) {
  const porProyecto = new Map<string, TareaTablero[]>();
  const ids = new Set(proyectos.map(p => p.id));
  let cantidad = 0;
  for (const tarea of tareas) {
    if (!ids.has(tarea.proyecto.id)) continue;
    const grupo = porProyecto.get(tarea.proyecto.id) ?? [];
    grupo.push(tarea);
    porProyecto.set(tarea.proyecto.id, grupo);
    cantidad = Math.max(cantidad, tarea.objetivo.tareas.length);
  }
  const columnas = Array.from({ length: cantidad }, (_, i) => i + 1);
  const grupos = proyectos.map(proyecto => ({
    proyecto,
    filas: (porProyecto.get(proyecto.id) ?? []).map(tarea => ({
      tarea,
      ...avance(tarea),
      celdas: tarea.objetivo.tareas,
    })).sort((a, b) => Number(b.filtros.necesitan) - Number(a.filtros.necesitan)),
  }));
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
    const candidatas = grupo.filas.filter(f => coincideProyecto || normalizar(f.tarea.titulo).includes(texto));
    for (const fila of candidatas) {
      resumen.todas++;
      for (const clave of ['necesitan', 'en_curso', 'verificadas', 'fallidas'] as const) resumen[clave] += Number(fila.filtros[clave]);
    }
    const filas = candidatas.filter(f => filtro === 'todas' || f.filtros[filtro]);
    if (filas.length) grupos.push({ ...grupo, filas, cantidad: grupo.filas.length, verificadas: grupo.filas.reduce((s, f) => s + f.verificadas, 0), total: grupo.filas.reduce((s, f) => s + f.total, 0) });
  }
  grupos.sort((a, b) => Number(b.filas[0].filtros.necesitan) - Number(a.filas[0].filtros.necesitan));
  return { grupos, sinTareas, resumen };
}

function normalizar(texto: string) {
  return texto.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLocaleLowerCase('es');
}
