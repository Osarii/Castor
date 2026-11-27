// Estado real del FDE móvil conectado a Supabase (trabajos, eventos, avisos Realtime y dispositivos).
import { reportarEstadoRealtime } from '$lib/estado/conexion.svelte';
import { validarNuevoTitulo } from '$lib/util/tituloSolicitud';
import { obtenerServicioMovil } from '../datos/servicio';
import { notificarAvisosNuevos } from '../servicios/alertas';
import { cifrasMovil } from './resumen';
import type {
  AvisoDb,
  DispositivoDb,
  EstadoTrabajoDb,
  EventoTrabajoDb,
  LanzamientoDb,
  OrigenLanzamientoDb,
  TrabajoDb,
} from '../datos/tipos';

export type FiltroEstadoFde = 'todos' | EstadoTrabajoDb;

export const fde = $state({
  trabajos: [] as TrabajoDb[],
  seleccionadoId: null as string | null,
  ultimoId: null as string | null,
  eventos: [] as EventoTrabajoDb[],
  cargandoDetalle: false,
  ultimoLanzamiento: null as LanzamientoDb | null,
  lanzando: false,
  fijados: [] as string[],
  busqueda: '',
  filtroEstado: 'todos' as FiltroEstadoFde,
  hojaNuevoAbierta: false,

  avisos: [] as AvisoDb[],
  bannerAviso: null as AvisoDb | null,
  dispositivos: [] as DispositivoDb[],

  cargando: false,
  error: null as string | null,
});

let cancelarRealtime: (() => void) | null = null;
let generacionRealtime = 0;
let generacionDetalle = 0;
let generacionEstado = 0;
let usuarioDatos: string | null = null;

export function trabajoSeleccionadoFde(): TrabajoDb | null {
  return fde.trabajos.find((t) => t.id === fde.seleccionadoId) ?? fde.trabajos[0] ?? null;
}

export function trabajoRecienteFde(): TrabajoDb | null {
  return fde.trabajos.find((t) => t.id === fde.ultimoId) ?? fde.trabajos[0] ?? null;
}

export function trabajosFiltradosFde(): TrabajoDb[] {
  const q = fde.busqueda.trim().toLowerCase();
  return fde.trabajos.filter((t) => {
    const okEstado = fde.filtroEstado === 'todos' || t.estado === fde.filtroEstado;
    const okTexto =
      !q || t.titulo.toLowerCase().includes(q) || t.resumen.toLowerCase().includes(q);
    return okEstado && okTexto;
  });
}

export function resumenCifrasFde() {
  return cifrasMovil(fde.trabajos, fde.avisos);
}

export async function cargarDatosFde(userId: string) {
  if (usuarioDatos && usuarioDatos !== userId) reiniciarEstadoFde();
  usuarioDatos = userId;
  detenerRealtimeFde();
  const generacion = generacionRealtime;
  const srv = obtenerServicioMovil();
  fde.cargando = true;
  fde.error = null;
  try {
    const [trabajos, avisos, dispositivos] = await Promise.all([
      srv.listarTrabajos(),
      srv.listarAvisos(userId),
      srv.listarDispositivos(userId),
    ]);
    if (generacion !== generacionRealtime) return;
    fde.trabajos = trabajos;
    fde.avisos = avisos;
    void notificarAvisosNuevos(userId, avisos);
    fde.dispositivos = dispositivos;
    if (!fde.seleccionadoId && trabajos.length > 0) fde.seleccionadoId = trabajos[0].id;
    if (!fde.ultimoId && trabajos.length > 0) fde.ultimoId = trabajos[0].id;
  } catch (err) {
    if (generacion === generacionRealtime) fde.error = err instanceof Error ? err.message : String(err);
  } finally {
    if (generacion === generacionRealtime) fde.cargando = false;
  }

  if (generacion !== generacionRealtime) return;
  cancelarRealtime = srv.suscribirAvisos(
    userId,
    (nuevo) => {
      if (generacion !== generacionRealtime || nuevo.destinatario_id !== userId) return;
      if (!fde.avisos.some((a) => a.id === nuevo.id)) {
        fde.avisos = [nuevo, ...fde.avisos];
        void notificarAvisosNuevos(userId, [nuevo]);
      }
      fde.bannerAviso = nuevo;
    },
    (conectado) => {
      if (generacion !== generacionRealtime) return;
      reportarEstadoRealtime(conectado);
      if (conectado) {
        void srv.listarAvisos(userId).then((actuales) => {
          if (generacion !== generacionRealtime) return;
          fde.avisos = actuales;
          void notificarAvisosNuevos(userId, actuales);
        }).catch(() => { /* la siguiente reconexión vuelve a consultar */ });
      }
    }
  );
}

export function detenerRealtimeFde() {
  generacionRealtime++;
  if (cancelarRealtime) {
    cancelarRealtime();
    cancelarRealtime = null;
  }
}

export async function abrirTrabajoFde(trabajoId: string) {
  const generacion = ++generacionDetalle;
  fde.seleccionadoId = trabajoId;
  fde.ultimoId = trabajoId;
  fde.error = null;
  fde.cargandoDetalle = true;
  fde.eventos = [];
  fde.ultimoLanzamiento = null;
  const srv = obtenerServicioMovil();
  try {
    const [eventos, ultimoLanzamiento] = await Promise.all([
      srv.listarEventos(trabajoId),
      srv.obtenerUltimoLanzamiento(trabajoId),
    ]);
    if (generacion !== generacionDetalle) return;
    fde.eventos = eventos;
    fde.ultimoLanzamiento = ultimoLanzamiento;
  } catch (err) {
    if (generacion !== generacionDetalle) return;
    fde.error = err instanceof Error ? err.message : String(err);
    fde.eventos = [];
    fde.ultimoLanzamiento = null;
  } finally {
    if (generacion === generacionDetalle) fde.cargandoDetalle = false;
  }
}

export function alternarFijadoFde(trabajoId: string) {
  if (fde.fijados.includes(trabajoId)) {
    fde.fijados = fde.fijados.filter((id) => id !== trabajoId);
  } else {
    fde.fijados = [...fde.fijados, trabajoId];
  }
}

export async function aceptarTrabajoFdeActual(trabajoId: string, fdeId: string): Promise<TrabajoDb | null> {
  fde.error = null;
  try {
    const actualizado = await obtenerServicioMovil().aceptarTrabajoFde(trabajoId, fdeId);
    fde.trabajos = fde.trabajos.map((t) => (t.id === trabajoId ? actualizado : t));
    fde.eventos = await obtenerServicioMovil().listarEventos(trabajoId);
    return actualizado;
  } catch (err) {
    fde.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function renombrarTrabajoFdeActual(
  trabajoId: string,
  titulo: string
): Promise<{ ok: true; trabajo: TrabajoDb } | { ok: false; error: string }> {
  const validacion = validarNuevoTitulo(titulo);
  if (!validacion.ok) {
    return { ok: false, error: validacion.error };
  }
  fde.error = null;
  try {
    const actualizado = await obtenerServicioMovil().renombrarTrabajo(
      trabajoId,
      validacion.titulo
    );
    fde.trabajos = fde.trabajos.map((t) =>
      t.id === trabajoId
        ? {
            ...t,
            ...actualizado,
            empresario_nombre: actualizado.empresario_nombre ?? t.empresario_nombre,
            empresario_negocio: actualizado.empresario_negocio ?? t.empresario_negocio,
          }
        : t
    );
    return { ok: true, trabajo: actualizado };
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    fde.error = msg;
    return { ok: false, error: msg };
  }
}

export async function crearTrabajoDesdeHojaFde(
  userId: string,
  cliente: string,
  titulo?: string
): Promise<TrabajoDb | null> {
  const generacion = generacionEstado;
  if (!cliente.trim()) {
    fde.error = 'Escribe el nombre del cliente.';
    return null;
  }
  fde.error = null;
  let creado: TrabajoDb;
  try {
    creado = await obtenerServicioMovil().crearTrabajoFde(userId, cliente, titulo);
  } catch (err) {
    if (generacion === generacionEstado) fde.error = err instanceof Error ? err.message : String(err);
    return null;
  }
  if (generacion !== generacionEstado) return creado;
  fde.trabajos = [creado, ...fde.trabajos];
  fde.seleccionadoId = creado.id;
  fde.ultimoId = creado.id;
  const detalle = ++generacionDetalle;
  fde.cargandoDetalle = true;
  fde.eventos = [];
  fde.ultimoLanzamiento = null;
  fde.hojaNuevoAbierta = false;
  try {
    const eventos = await obtenerServicioMovil().listarEventos(creado.id);
    if (generacion === generacionEstado && detalle === generacionDetalle) fde.eventos = eventos;
  } catch (err) {
    if (generacion === generacionEstado) {
      if (detalle === generacionDetalle) fde.eventos = [];
      fde.error = `Trabajo creado, pero no se pudieron cargar sus eventos: ${err instanceof Error ? err.message : String(err)}`;
    }
  } finally {
    if (generacion === generacionEstado && detalle === generacionDetalle) fde.cargandoDetalle = false;
  }
  return creado;
}

export async function enviarInstruccionFde(
  trabajoId: string,
  texto: string,
  origen: 'texto' | 'voz' = 'texto'
): Promise<EventoTrabajoDb | null> {
  if (!texto.trim()) return null;
  fde.error = null;
  try {
    const tipo = origen === 'voz' ? 'instruccion_voz' : 'instruccion';
    const ev = await obtenerServicioMovil().crearEvento(trabajoId, tipo, texto);
    fde.eventos = [...fde.eventos, ev];
    return ev;
  } catch (err) {
    fde.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function resolverAvisoFde(avisoId: string): Promise<AvisoDb | null> {
  fde.error = null;
  try {
    const res = await obtenerServicioMovil().resolverAviso(avisoId);
    fde.avisos = fde.avisos.map((a) => (a.id === avisoId ? res : a));
    if (fde.bannerAviso?.id === avisoId) fde.bannerAviso = null;
    return res;
  } catch (err) {
    fde.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export function cerrarBannerFde() {
  fde.bannerAviso = null;
}

export async function desvincularDispositivoFde(id: string): Promise<boolean> {
  fde.error = null;
  try {
    await obtenerServicioMovil().desvincularDispositivo(id);
    fde.dispositivos = fde.dispositivos.filter((d) => d.id !== id);
    return true;
  } catch (err) {
    fde.error = err instanceof Error ? err.message : String(err);
    return false;
  }
}

export async function crearLanzamientoFde(
  trabajoId: string,
  fdeId: string,
  objetivo: string,
  origen: OrigenLanzamientoDb
): Promise<LanzamientoDb | null> {
  fde.error = null;
  fde.lanzando = true;
  try {
    const nuevo = await obtenerServicioMovil().crearLanzamiento(trabajoId, fdeId, objetivo, origen);
    fde.ultimoLanzamiento = nuevo;
    return nuevo;
  } catch (err) {
    fde.error = err instanceof Error ? err.message : String(err);
    return null;
  } finally {
    fde.lanzando = false;
  }
}

export async function cargarUltimoLanzamientoFde(trabajoId: string): Promise<LanzamientoDb | null> {
  try {
    const ult = await obtenerServicioMovil().obtenerUltimoLanzamiento(trabajoId);
    if (fde.seleccionadoId === trabajoId) fde.ultimoLanzamiento = ult;
    return ult;
  } catch {
    return null;
  }
}

export function reiniciarEstadoFde() {
  generacionEstado++;
  usuarioDatos = null;
  generacionDetalle++;
  detenerRealtimeFde();
  fde.trabajos = [];
  fde.seleccionadoId = null;
  fde.ultimoId = null;
  fde.eventos = [];
  fde.cargandoDetalle = false;
  fde.ultimoLanzamiento = null;
  fde.lanzando = false;
  fde.fijados = [];
  fde.busqueda = '';
  fde.filtroEstado = 'todos';
  fde.hojaNuevoAbierta = false;
  fde.avisos = [];
  fde.bannerAviso = null;
  fde.dispositivos = [];
  fde.cargando = false;
  fde.error = null;
}
