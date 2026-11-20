// Proyectos del FDE y la propuesta que Castor prepara a partir de una transcripción.
import { servicios } from '$lib/servicios';
import type { Propuesta, Proyecto } from '$lib/tipos';
import { aplicarEnlaces, cargarEnlacesProyecto, guardarEnlaceProyecto } from '$lib/servicios/enlaceProyecto';
import { cargarDispositivos } from './dispositivos.svelte';

export const proyectos = $state({
  lista: [] as Proyecto[],
  cargado: false,
});

export const propuesta = $state({
  datos: null as Propuesta | null,
  fase: 'lista' as 'lista' | 'creando' | 'creada',
  pasosHechos: [] as string[],
  error: null as string | null,
  /** El proyecto se creó pero no se pudo enlazar con un trabajo (Fiber no verá sus corridas hasta enlazarlo). */
  aviso: null as string | null,
});

export function buscarProyecto(id: string) {
  return proyectos.lista.find((p) => p.id === id);
}

export function moverProyecto(id: string, x: number, y: number) {
  const p = buscarProyecto(id);
  if (p) { p.x = x; p.y = y; }
}

/** Enlaza un proyecto con un trabajo existente para que su vista muestre las corridas de Fiber de ese trabajo. */
export async function enlazarProyectoConTrabajo(proyectoId: string, trabajoId: string): Promise<string | null> {
  const p = buscarProyecto(proyectoId);
  if (!p) return 'Proyecto no encontrado.';
  try {
    await guardarEnlaceProyecto(p, trabajoId);
    p.trabajo_id = trabajoId;
    return null;
  } catch (err) {
    return err instanceof Error ? err.message : String(err);
  }
}

export async function cargarProyectos() {
  await cargarDispositivos();
  const [lista, prop] = await Promise.all([servicios.listarProyectos(), servicios.propuestaPendiente()]);
  // El enlace con el trabajo de Supabase (corridas de Fiber) es opcional: sin sesión simplemente no hay enlaces.
  const enlaces = await cargarEnlacesProyecto().catch(() => ({}) as Record<string, string>);
  proyectos.lista = aplicarEnlaces(lista, enlaces);
  if (propuesta.fase !== 'creada' && propuesta.fase !== 'creando') {
    propuesta.datos = prop;
  }
  proyectos.cargado = true;
}

const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Crea el proyecto que Castor ya preparó: un clic, nada que llenar. */
export async function crearDesdePropuesta() {
  const p = propuesta.datos;
  if (!p || propuesta.fase !== 'lista') return;
  propuesta.fase = 'creando';
  propuesta.error = null;
  propuesta.aviso = null;
  for (const d of p.datos) {
    await esperar(280);
    propuesta.pasosHechos.push(d.paso);
  }
  await esperar(250);

  try {
    const sesionId = p.proyecto.sesion_id ?? (p.proyecto.id.startsWith('proy-') ? p.proyecto.id.slice(5) : p.proyecto.id);
    await servicios.aceptarSesion(sesionId);
    await cargarProyectos();
    await cargarDispositivos();
    const creado = proyectos.lista.find((pr) => pr.sesion_id === sesionId || pr.id === 'proy-' + sesionId || pr.id === p.proyecto.id);
    if (creado) {
      p.proyecto = creado;
      // Fiber guarda sus corridas con el id de un trabajo: se crea el trabajo propio del proyecto y se enlaza.
      // Es opcional (requiere sesión de FDE); si falla, el proyecto queda creado y se puede enlazar a mano desde su vista.
      try {
        const trabajo = await servicios.crearTrabajo({ cliente: 'Castor', titulo: p.proyecto.nombre, responsable: 'FDE' });
        await guardarEnlaceProyecto(creado, trabajo.id);
        creado.trabajo_id = trabajo.id;
        const enLista = proyectos.lista.find((pr) => pr.id === creado.id);
        if (enLista) enLista.trabajo_id = trabajo.id;
      } catch (err) {
        propuesta.aviso = `No se pudo enlazar con un trabajo (${err instanceof Error ? err.message : String(err)}). Hazlo desde la vista del proyecto.`;
      }
    }
    propuesta.fase = 'creada';
  } catch (err) {
    propuesta.error = err instanceof Error ? err.message : String(err);
    propuesta.fase = 'lista';
  }
}
