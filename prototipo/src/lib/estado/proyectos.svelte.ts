import { authFde } from './authEscritorio.svelte';
// Proyectos del FDE y la propuesta que Quimera prepara a partir de una transcripción.
import { servicios } from '$lib/servicios';
import type { DatosNuevoProyecto, Propuesta, Proyecto } from '$lib/tipos';
import { aplicarEnlaces, cargarEnlacesProyecto, guardarEnlaceProyecto } from '$lib/servicios/enlaceProyecto';
import { cargarDispositivos, dispositivos } from './dispositivos.svelte';
import { guardarContextoLocal, seleccionarChatProyecto } from './chats.svelte';
import { irProyecto } from './navegacion.svelte';
import { reuniones, cargarReuniones } from './reuniones.svelte';
import { normalizarErrorServidor, type ErrorServidorQuimera } from './servidor';
import { conPlazo } from '$lib/util/conPlazo';

export const proyectos = $state({
  lista: [] as Proyecto[],
  cargado: false,
  cargando: false,
  error: null as ErrorServidorQuimera | null,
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

let cargaProyectos = 0;
export async function cargarProyectos(): Promise<boolean> {
  const carga = ++cargaProyectos;
  const usuario = authFde.usuario;
  const vigente = () => carga === cargaProyectos && usuario === authFde.usuario;
  proyectos.cargando = true;
  proyectos.error = null;
  let falloPrevio = false;

  try {
    const [resDisp, resProyectos, resProp, resEnlaces] = await Promise.allSettled([
      conPlazo(cargarDispositivos(), 'Sin respuesta al cargar dispositivos. Reintenta.'),
      conPlazo(servicios.listarProyectos(), 'Sin respuesta al cargar proyectos. Reintenta.'),
      conPlazo(servicios.propuestaPendiente().catch(() => null), 'Sin respuesta al cargar propuesta. Reintenta.'),
      conPlazo(cargarEnlacesProyecto(), 'Sin respuesta al cargar enlaces. Reintenta.'),
    ]);
    if (!vigente()) return false;

    if (resProyectos.status === 'rejected') throw resProyectos.reason;
    const lista = resProyectos.value;
    const prop = resProp.status === 'fulfilled'
      ? resProp.value
      : (() => {
          proyectos.error = normalizarErrorServidor(resProp.reason);
          falloPrevio = true;
          return null;
        })();

    if (resDisp.status === 'rejected') {
      proyectos.error = normalizarErrorServidor(resDisp.reason);
      falloPrevio = true;
    } else if (dispositivos.error) {
      proyectos.error = normalizarErrorServidor(dispositivos.error);
      falloPrevio = true;
    }

    const enlaces = resEnlaces.status === 'fulfilled'
      ? resEnlaces.value
      : (() => {
          proyectos.error = normalizarErrorServidor(resEnlaces.reason);
          falloPrevio = true;
          return {} as Record<string, string>;
        })();

    proyectos.lista = aplicarEnlaces(lista, enlaces);
    if (propuesta.fase !== 'creada' && propuesta.fase !== 'creando') {
      propuesta.datos = prop;
    }
    if (!falloPrevio) {
      proyectos.error = null;
    }
    return !falloPrevio;
  } catch (err) {
    if (!vigente()) return false;
    proyectos.error = normalizarErrorServidor(err);
    proyectos.lista = [];
    return false;
  } finally {
    if (carga === cargaProyectos) {
      proyectos.cargado = true;
      proyectos.cargando = false;
    }
  }
}

/**
 * Crea un proyecto propio invocando servicios.crearProyecto.
 * Al completarse, recarga los proyectos y abre el chat y lienzo de ese proyecto.
 */
export async function crearProyectoPropio(datos: DatosNuevoProyecto, abrir = true): Promise<Proyecto> {
  proyectos.error = null;
  const creado = await servicios.crearProyecto(datos);
  if (datos.repo || datos.base_commit) {
    guardarContextoLocal(creado.id, {
      repo: datos.repo ?? '',
      base_commit: datos.base_commit ?? '',
      archivos_codigo: [],
      archivos_pruebas: [],
    });
  }
  await cargarProyectos();
  if (!proyectos.lista.some(p => p.id === creado.id)) proyectos.lista = [...proyectos.lista, creado];
  if (abrir) {
    seleccionarChatProyecto(creado.id);
    irProyecto(creado.id);
  }
  return creado;
}

/**
 * Elimina el proyecto y todas sus tareas. Si una tarea tiene un agente trabajando,
 * se detiene ahí y el proyecto no se borra.
 */
export async function eliminarProyecto(id: string, idsTareas: string[], eliminarTarea: (id: string) => Promise<void>) {
  for (const t of idsTareas) await eliminarTarea(t);
  await servicios.eliminarProyecto(id);
  proyectos.lista = proyectos.lista.filter((p) => p.id !== id);
}

/**
 * Reintenta la carga completa de recursos del servidor Quimera (proyectos, dispositivos y reuniones).
 */
export async function reintentarCargaServidor(): Promise<void> {
  proyectos.error = null;
  reuniones.error = null;
  dispositivos.error = null;
  await Promise.all([cargarProyectos(), cargarReuniones()]);
}

/** Crea el proyecto que Quimera ya preparó: un clic, nada que llenar. */
export async function crearDesdePropuesta() {
  const p = propuesta.datos;
  if (!p || propuesta.fase !== 'lista') return;
  propuesta.fase = 'creando';
  propuesta.error = null;
  propuesta.aviso = null;
  propuesta.pasosHechos = p.datos.map((d) => d.paso);

  try {
    const sesionId = p.proyecto.sesion_id ?? (p.proyecto.id.startsWith('proy-') ? p.proyecto.id.slice(5) : p.proyecto.id);
    await servicios.aceptarSesion(sesionId);
    await cargarProyectos();
    const creado = proyectos.lista.find((pr) => pr.sesion_id === sesionId || pr.id === 'proy-' + sesionId || pr.id === p.proyecto.id);
    if (creado) {
      p.proyecto = creado;
      // Fiber guarda sus corridas con el id de un trabajo: se crea el trabajo propio del proyecto y se enlaza.
      // Es opcional (requiere sesión de FDE); si falla, el proyecto queda creado y se puede enlazar a mano desde su vista.
      try {
        const trabajo = await servicios.crearTrabajo({ cliente: 'Quimera', titulo: p.proyecto.nombre, responsable: 'FDE' });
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
