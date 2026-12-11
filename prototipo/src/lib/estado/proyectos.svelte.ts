import { authFde } from './authEscritorio.svelte';
// Proyectos del FDE y la propuesta que Quimera prepara a partir de una transcripción.
import { servicios } from '$lib/servicios';
import type { DatosNuevoProyecto, Propuesta, Proyecto } from '$lib/tipos';
import { aplicarEnlaces, cargarEnlacesProyecto, guardarEnlaceProyecto } from '$lib/servicios/enlaceProyecto';
import { cargarDispositivos, dispositivos } from './dispositivos.svelte';
import { chats, guardarContextoLocal, persistirContextos, seleccionarChatProyecto } from './chats.svelte';
import { irProyecto } from './navegacion.svelte';
import { reuniones, cargarReuniones } from './reuniones.svelte';
import { normalizarErrorServidor, type ErrorServidorQuimera } from './servidor';
import type { ProyectoImportado } from '$lib/modulos/importacion/importacionModelo';
import { mapearProyecto } from '$lib/servicios/tauri/mapeo';
import { conPlazo } from '$lib/util/conPlazo';
import { consultarCarpetasProyectos } from '$lib/servicios/carpetasProyectos';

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

function importadosLocales(): Proyecto[] {
  const usuario = authFde.usuario?.id ?? 'local';
  return Object.entries(chats.contextos).flatMap(([id, ctx]) => {
    const datos = ctx.importacion;
    if (datos?.propietarioLocal !== usuario) return [];
    return [mapearProyecto({
      id, nombre: datos.nombre, repo: datos.repo, base_commit: datos.head,
      dispositivo: 'Este equipo', estado_texto: 'Proyecto importado',
      subtitulo: datos.origen.tipo === 'github' ? 'Importado de GitHub' : 'Importado de una carpeta',
    })];
  });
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

    proyectos.lista = aplicarEnlaces([...lista, ...importadosLocales()], enlaces);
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
    proyectos.lista = importadosLocales();
    return false;
  } finally {
    if (carga === cargaProyectos) {
      proyectos.cargado = true;
      proyectos.cargando = false;
    }
  }
}

let creacionProyecto: Promise<unknown> = Promise.resolve();

/** Reutiliza la carpeta registrada o crea el proyecto; serializa intentos en esta ventana. */
export function crearProyectoPropio(datos: DatosNuevoProyecto, abrir = true, importado?: ProyectoImportado, proyectoGuardadoId?: string): Promise<Proyecto> {
  const resultado = creacionProyecto.then(() => crearOReutilizarProyecto(datos, abrir, importado, proyectoGuardadoId));
  creacionProyecto = resultado.catch(() => {});
  return resultado;
}

async function crearOReutilizarProyecto(datos: DatosNuevoProyecto, abrir: boolean, importado?: ProyectoImportado, proyectoGuardadoId?: string): Promise<Proyecto> {
  proyectos.error = null;
  const usuario = authFde.usuario?.id ?? 'local';
  if (datos.repo?.trim()) {
    // Consultar el servidor evita duplicar al recuperar un borrador antes de cargar la pantalla.
    const remotos = await servicios.listarProyectos().catch(error => {
      if (importado && ['sin_token', 'sin_conexion'].includes(normalizarErrorServidor(error).tipo)) return [];
      throw error;
    });
    const candidatos = [...remotos, ...proyectos.lista.filter(p => !remotos.some(r => r.id === p.id))];
    if (proyectoGuardadoId) candidatos.sort((a, b) => Number(b.id === proyectoGuardadoId) - Number(a.id === proyectoGuardadoId));
    const rutas = candidatos.map(p => (p.repo || chats.contextos[p.id]?.repo || '').trim());
    const [destino, ...carpetas] = await consultarCarpetasProyectos([datos.repo.trim(), ...rutas]);
    if (!destino?.canonica) throw new Error('No se pudo comprobar la carpeta del proyecto. Reintenta.');
    const existente = candidatos.find((_, i) => carpetas[i]?.canonica === destino.canonica);
    if (existente) {
      if (!proyectos.lista.some(p => p.id === existente.id)) proyectos.lista = [...proyectos.lista, existente];
      if (abrir) { seleccionarChatProyecto(existente.id); irProyecto(existente.id); }
      return existente;
    }
    datos = { ...datos, repo: destino.canonica };
  }
  let creado: Proyecto;
  try { creado = await servicios.crearProyecto(datos); }
  catch (error) {
    const { tipo } = normalizarErrorServidor(error);
    if (!importado || !['sin_token', 'sin_conexion'].includes(tipo)) throw error;
    if (usuario !== (authFde.usuario?.id ?? 'local')) throw new Error('La sesión cambió durante la importación.');
    const id = `proy-importado-${importado.id}`;
    guardarContextoLocal(id, {
      repo: importado.repo, base_commit: importado.head, archivos_codigo: [], archivos_pruebas: [],
      importacion: { ...importado, estado: 'pendiente', propietarioLocal: usuario },
    });
    const proyecto = importadosLocales().find(p => p.id === id);
    if (!proyecto) throw new Error('No se pudo registrar el proyecto en este equipo.');
    creado = proyecto;
  }
  if (datos.repo || datos.base_commit) {
    guardarContextoLocal(creado.id, {
      repo: datos.repo ?? '',
      base_commit: datos.base_commit ?? '',
      archivos_codigo: [],
      archivos_pruebas: [],
      importacion: importado && (chats.contextos[creado.id]?.importacion ?? { ...importado, estado: 'pendiente' }),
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
  if (chats.contextos[id]?.importacion?.propietarioLocal === (authFde.usuario?.id ?? 'local')) {
    delete chats.contextos[id];
    persistirContextos();
  } else await servicios.eliminarProyecto(id);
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
