import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
import { chats } from './chats.svelte';
import { proyectos } from './proyectos.svelte';
import { estadoTarea, firmaTarea, ordenarSalto, type PestanaTarea } from './tareasModelo';

const CLAVE = 'castor:tareas-ui:v1';
type Preferencias = { vistas: Record<string, string>; fijadas: string[]; pestanas: Record<string, PestanaTarea> };
function leer(): Preferencias {
  try {
    const datos = JSON.parse(localStorage.getItem(CLAVE) ?? '{}') as Partial<Preferencias>;
    return { vistas: datos.vistas ?? {}, fijadas: datos.fijadas ?? [], pestanas: datos.pestanas ?? {} };
  }
  catch { return { vistas: {}, fijadas: [], pestanas: {} }; }
}
const inicial = typeof localStorage === 'undefined' ? { vistas: {}, fijadas: [], pestanas: {} } : leer();
export const tareasUI = $state({
  objetivos: [] as ObjetivoPersistente[], cargando: false, error: '' as string,
  vistas: inicial.vistas, fijadas: inicial.fijadas, pestanas: inicial.pestanas,
  creando: null as { proyectoId: string; titulo: string } | null,
  buscarAbierto: false,
});

function guardar() {
  try { localStorage.setItem(CLAVE, JSON.stringify({ vistas: tareasUI.vistas, fijadas: tareasUI.fijadas, pestanas: tareasUI.pestanas })); }
  catch { /* La navegación sigue disponible sin almacenamiento local. */ }
}

export function idsObjetivosProyecto(proyectoId: string): string[] {
  const conversacion = chats.porProyecto[proyectoId];
  if (!conversacion) return [];
  return [...new Set([conversacion.objetivoActivoId, ...conversacion.mensajes.flatMap((m) => [m.planObjetivoCreadoId, m.objetivoId])].filter((id): id is string => !!id))];
}

export function tareasVisibles() {
  const vinculadas = proyectos.lista.flatMap((p) => idsObjetivosProyecto(p.id).map((id) => ({ proyecto: p, id })));
  return ordenarSalto(vinculadas.flatMap(({ proyecto, id }) => {
    const objetivo = tareasUI.objetivos.find((o) => o.id === id);
    const ultimoMensaje = chats.porProyecto[proyecto.id]?.mensajes.filter((m) => m.objetivoId === id || m.planObjetivoCreadoId === id).at(-1)?.id ?? '';
    return objetivo ? [{ id, proyecto, objetivo, titulo: objetivo.titulo, estado: estadoTarea(objetivo), agente: [...new Set(objetivo.tareas.flatMap((t) => t.agentes))].join(', '), firma: `${firmaTarea(objetivo)}:${ultimoMensaje}`, fijada: tareasUI.fijadas.includes(id) }] : [];
  }));
}

export async function cargarTareas() {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) return;
  tareasUI.cargando = true;
  try { tareasUI.objetivos = await servicioObjetivos.listar(); tareasUI.error = ''; }
  catch (e) { tareasUI.error = e instanceof Error ? e.message : String(e); }
  finally { tareasUI.cargando = false; }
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
