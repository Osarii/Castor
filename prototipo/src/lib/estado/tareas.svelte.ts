import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
import { enTauri } from '$lib/util/tauri';
import { chats } from './chats.svelte';
import { proyectos } from './proyectos.svelte';
import { estadoTarea, firmaTarea, ordenarSalto, type PestanaTarea } from './tareasModelo';
import { agruparLecturasObjetivos, conciliarObjetivos, idsObjetivosVinculados, objetivosPorCarpeta } from './objetivosListaModelo';
import { estresPintadoActivo } from '$lib/modulos/persistente/estresPintadoModelo';
import type { LecturaFaseTablero } from '$lib/servicios/planVivo';

const CLAVE = 'castor:tareas-ui:v1';
type Preferencias = { vistas: Record<string, string>; fijadas: string[]; pestanas: Record<string, PestanaTarea>; abiertas: string[] };
function leer(): Preferencias {
  try {
    const datos = JSON.parse(localStorage.getItem(CLAVE) ?? '{}') as Partial<Preferencias>;
    return { vistas: datos.vistas ?? {}, fijadas: datos.fijadas ?? [], pestanas: datos.pestanas ?? {}, abiertas: datos.abiertas ?? [] };
  }
  catch { return { vistas: {}, fijadas: [], pestanas: {}, abiertas: [] }; }
}
const inicial = typeof localStorage === 'undefined' ? { vistas: {}, fijadas: [], pestanas: {}, abiertas: [] } : leer();
export const tareasUI = $state({
  objetivos: [] as ObjetivoPersistente[], cargado: false, cargando: false, error: '' as string,
  vistas: inicial.vistas, fijadas: inicial.fijadas, pestanas: inicial.pestanas,
  abiertas: inicial.abiertas,
  creando: null as { proyectoId: string; titulo: string } | null,
  buscarAbierto: false,
  origenPaleta: null as { x: number; y: number } | null,
});

export function abrirPaletaDesde(evento: MouseEvent) {
  const rect = (evento.currentTarget as HTMLElement).getBoundingClientRect();
  tareasUI.origenPaleta = evento.detail ? { x: rect.left, y: rect.bottom } : null;
  tareasUI.buscarAbierto = true;
}

function guardar() {
  try { localStorage.setItem(CLAVE, JSON.stringify({ vistas: tareasUI.vistas, fijadas: tareasUI.fijadas, pestanas: tareasUI.pestanas, abiertas: tareasUI.abiertas })); }
  catch { /* La navegación sigue disponible sin almacenamiento local. */ }
}

const MARCA_DERIVADO_TEST = Symbol('derivado-test');
const globalActual = globalThis as Record<string, unknown>;
/** En desarrollo Svelte hace que leer `globalThis.$state` lance `rune_outside_svelte`: aquí solo detecta el entorno de pruebas. */
function hayRunasDePrueba(): boolean {
  try { return typeof globalActual['$state'] === 'function' && typeof globalActual['$derived'] === 'undefined'; }
  catch { return false; }
}
if (hayRunasDePrueba()) {
  globalActual['$derived'] = Object.assign((v: unknown) => v, {
    by: <T>(fn: () => T) => ({ [MARCA_DERIVADO_TEST]: fn }) as unknown as T,
  });
}

type ProyectoLista = (typeof proyectos.lista)[number];
export type TareaVisible = {
  id: string;
  proyecto: ProyectoLista;
  objetivo: ObjetivoPersistente;
  titulo: string;
  estado: ReturnType<typeof estadoTarea>;
  agente: string;
  firma: string;
  fijada: boolean;
};

function enlacesPorCarpeta() {
  const conocidos = new Set(Object.values(chats.porProyecto).flatMap(chat => idsObjetivosVinculados(chat)));
  // Un plan importado sin aceptar tampoco se enlaza por su carpeta.
  for (const { importacion } of Object.values(chats.contextos)) if (importacion) conocidos.add(importacion.id);
  return objetivosPorCarpeta(proyectos.lista, tareasUI.objetivos, conocidos);
}

export function idsObjetivosProyecto(proyectoId: string, porCarpeta = enlacesPorCarpeta()): string[] {
  return [...idsObjetivosVinculados(chats.porProyecto[proyectoId], chats.contextos[proyectoId]?.importacion),
    ...porCarpeta.get(proyectoId) ?? []];
}

function calcularTareasVisibles(): TareaVisible[] {
  const objetivosPorId = new Map(tareasUI.objetivos.map((o) => [o.id, o]));
  const fijadas = new Set(tareasUI.fijadas);
  const porCarpeta = enlacesPorCarpeta();
  const resultado: TareaVisible[] = [];
  for (const proyecto of proyectos.lista) {
    const conversacion = chats.porProyecto[proyecto.id];
    const ids = idsObjetivosProyecto(proyecto.id, porCarpeta);
    const ultimoMensajePorId = new Map<string, string>();
    for (const m of conversacion?.mensajes ?? []) {
      if (m.planObjetivoCreadoId) {
        ultimoMensajePorId.set(m.planObjetivoCreadoId, m.id);
      }
      if (m.objetivoId) {
        ultimoMensajePorId.set(m.objetivoId, m.id);
      }
    }
    for (const id of ids) {
      const objetivo = objetivosPorId.get(id);
      if (!objetivo) continue;
      const ultimoMensaje = ultimoMensajePorId.get(id) ?? '';
      resultado.push({
        id,
        proyecto,
        objetivo,
        titulo: objetivo.titulo,
        estado: estadoTarea(objetivo),
        agente: [...new Set(objetivo.tareas.flatMap((t) => t.agentes))].join(', '),
        firma: `${firmaTarea(objetivo)}:${ultimoMensaje}`,
        fijada: fijadas.has(id),
      });
    }
  }
  return ordenarSalto(resultado);
}

const tareasVisiblesDerivadas = $derived.by(calcularTareasVisibles);

export function tareasVisibles(): TareaVisible[] {
  const actual = tareasVisiblesDerivadas as unknown;
  if (actual && typeof actual === 'object' && MARCA_DERIVADO_TEST in actual) {
    return (actual as { [MARCA_DERIVADO_TEST]: typeof calcularTareasVisibles })[MARCA_DERIVADO_TEST]();
  }
  return tareasVisiblesDerivadas;
}

let cargaEnCurso: Promise<void> | null = null;
let versionSondeo: string | null = null;
const tablerosAbiertos = new Map<symbol, string>();
const tableroUI = $state({ lecturas: [] as LecturaFaseTablero[] });
let firmaTablero = '';

export function leerDatosTablero() { return tableroUI.lecturas; }

export function observarTablero(proyectoId: string) {
  const observador = Symbol();
  tablerosAbiertos.set(observador, proyectoId);
  void cargarTareas(true, true);
  return () => {
    tablerosAbiertos.delete(observador);
    if (!tablerosAbiertos.size) {
      tableroUI.lecturas = [];
      firmaTablero = '';
    }
  };
}

const lecturas = agruparLecturasObjetivos(nuevos => {
  tareasUI.objetivos = conciliarObjetivos(tareasUI.objetivos, nuevos);
  tareasUI.cargado = true;
  tareasUI.error = '';
});

export function recibirObjetivos(nuevos: ObjetivoPersistente[], inmediato = false) {
  lecturas.recibir(nuevos, inmediato || typeof document === 'undefined' || document.hidden);
}

export function sondearTareas(): Promise<void> {
  return cargarTareas(false, true);
}

export function cargarTareas(actualizarTrasCurso = false, sondeo = false): Promise<void> {
  if (!enTauri() || estresPintadoActivo()) return Promise.resolve();
  if (cargaEnCurso) return actualizarTrasCurso ? cargaEnCurso.then(() => cargarTareas(false, sondeo)) : cargaEnCurso;
  if (!sondeo || !tareasUI.cargado) tareasUI.cargando = true;
  cargaEnCurso = (async () => {
    try {
      if (!sondeo) versionSondeo = null;
      const idsTablero = sondeo && tablerosAbiertos.size
        ? [...new Set([...tablerosAbiertos.values()].flatMap(id => idsObjetivosProyecto(id)))]
        : undefined;
      const lectura = sondeo ? await servicioObjetivos.listarSiCambio(versionSondeo, idsTablero) : null;
      const nuevos = lectura ? lectura.objetivos : await servicioObjetivos.listar();
      if (nuevos) recibirObjetivos(nuevos, !sondeo || !tareasUI.cargado);
      else tareasUI.error = '';
      if (lectura) versionSondeo = lectura.version;
      if (lectura?.tablero && tablerosAbiertos.size) {
        const firma = JSON.stringify(lectura.tablero);
        if (firma !== firmaTablero) {
          tableroUI.lecturas = lectura.tablero;
          firmaTablero = firma;
        }
      }
    }
    catch (e) {
      lecturas.cancelar();
      if (sondeo) versionSondeo = null;
      tareasUI.error = e instanceof Error ? e.message : String(e);
    }
    finally { tareasUI.cargando = false; cargaEnCurso = null; }
  })();
  return cargaEnCurso;
}

/** Elimina la tarea de Quimera y la quita de pestañas y fijadas. */
export async function eliminarTarea(id: string) {
  await servicioObjetivos.eliminar(id);
  lecturas.cancelar();
  versionSondeo = null;
  tareasUI.objetivos = tareasUI.objetivos.filter((o) => o.id !== id);
  tareasUI.fijadas = tareasUI.fijadas.filter((x) => x !== id);
  tareasUI.abiertas = tareasUI.abiertas.filter((x) => x !== id);
  guardar();
}

export function marcarVista(id: string) {
  const tarea = tareasVisibles().find((t) => t.id === id);
  if (tarea && tareasUI.vistas[id] !== tarea.firma) { tareasUI.vistas[id] = tarea.firma; guardar(); }
}
export function fijarTarea(id: string) {
  tareasUI.fijadas = tareasUI.fijadas.includes(id) ? tareasUI.fijadas.filter((x) => x !== id) : [...tareasUI.fijadas, id];
  guardar();
}
export function recordarPestana(id: string, pestana: PestanaTarea) { tareasUI.pestanas[id] = pestana; guardar(); }

export function abrirPestanaTarea(id: string) { if (!tareasUI.abiertas.includes(id)) tareasUI.abiertas = [...tareasUI.abiertas, id]; guardar(); }
export function cerrarPestanaTarea(id: string): string | null {
  const i = tareasUI.abiertas.indexOf(id);
  tareasUI.abiertas = tareasUI.abiertas.filter((x) => x !== id);
  guardar();
  return tareasUI.abiertas[Math.min(i, tareasUI.abiertas.length - 1)] ?? null;
}
