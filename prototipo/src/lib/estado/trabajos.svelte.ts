import { authFde, esConsultor, AVISO_CONSULTOR } from '$lib/estado/authEscritorio.svelte';
// Estado del módulo Quimera Trabajos (control remoto del FDE, cliente delgado).
import { servicios } from '$lib/servicios';
import type { NuevoTrabajoEntrada, PerfilFde, SectorTrabajo, Trabajo } from '$lib/tipos';
import { validarNuevoTitulo } from '$lib/util/tituloSolicitud';
import { repositorioSupabase } from '$lib/servicios/supabaseRepositorio';
import type { LanzamientoDb, OrigenLanzamientoDb } from '../../movil/datos/tipos';

export type VistaTrabajos =
  | 'inicio'
  | 'tablero'
  | 'detalle'
  | 'dispositivos'
  | 'avisos'
  | 'vincular'
  | 'privacidad'
  | 'perfil';

export type ModoAgrupacion = 'estado' | 'sector' | 'ninguno';
export type FiltroEstadoTrabajo = 'todos' | 'esperando' | 'en_curso' | 'pausado' | 'abierto' | 'cerrado';

export const trabajos = $state({
  lista: [] as Trabajo[],
  perfil: null as PerfilFde | null,
  cargado: false,
  sectorActivo: null as SectorTrabajo | null,
  filtroEstado: 'todos' as FiltroEstadoTrabajo,
  agruparPor: 'estado' as ModoAgrupacion,
  busqueda: '',
  seleccionadoId: null as string | null,
  ultimoTrabajoId: null as string | null,
  ultimoLanzamiento: null as LanzamientoDb | null,
  lanzando: false,
  vista: 'inicio' as VistaTrabajos,
  hojaNuevoAbierta: false,
  datosBorrados: false,
  error: null as string | null,
});

export async function cargarTrabajos() {
  const usuario = authFde.usuario;
  trabajos.error = null;
  try {
    const [lista, perfil] = await Promise.all([
      servicios.listarTrabajos(),
      servicios.obtenerPerfilFde(),
    ]);
    if (usuario !== authFde.usuario) return;
    trabajos.lista = lista;
    trabajos.perfil = perfil;
    if (!trabajos.seleccionadoId && lista.length > 0) {
      trabajos.seleccionadoId = lista[0].id;
    }
    if (!trabajos.ultimoTrabajoId && lista.length > 0) {
      trabajos.ultimoTrabajoId = lista[0].id;
    }
    trabajos.cargado = true;
  } catch (err) {
    if (usuario !== authFde.usuario) return;
    trabajos.error = err instanceof Error ? err.message : String(err);
  }
}

export function alternarSector(sector: SectorTrabajo) {
  trabajos.sectorActivo = trabajos.sectorActivo === sector ? null : sector;
}

export function cambiarFiltroEstado(estado: FiltroEstadoTrabajo) {
  trabajos.filtroEstado = estado;
}

export function cambiarAgrupacion(modo: ModoAgrupacion) {
  trabajos.agruparPor = modo;
}

export function buscarTrabajos(texto: string) {
  trabajos.busqueda = texto;
}

export function trabajosFiltrados(): Trabajo[] {
  const q = trabajos.busqueda.trim().toLowerCase();
  return trabajos.lista.filter((t) => {
    const okSector = !trabajos.sectorActivo || t.sector === trabajos.sectorActivo;
    const okEstado =
      trabajos.filtroEstado === 'todos'
        ? true
        : trabajos.filtroEstado === 'esperando'
          ? Boolean(t.esperandoFde || t.estado === 'pausado')
          : t.estado === trabajos.filtroEstado;
    const okTexto =
      !q ||
      t.titulo.toLowerCase().includes(q) ||
      t.sector.toLowerCase().includes(q) ||
      t.empresario.nombre.toLowerCase().includes(q);
    return okSector && okEstado && okTexto;
  });
}

export function trabajoSeleccionado(): Trabajo | null {
  return (
    trabajos.lista.find((t) => t.id === trabajos.seleccionadoId) ??
    trabajos.lista[0] ??
    null
  );
}

export function trabajoReciente(): Trabajo | null {
  return (
    trabajos.lista.find((t) => t.id === trabajos.ultimoTrabajoId) ??
    trabajoSeleccionado()
  );
}

export function resumenTrabajos() {
  let activos = 0;
  let esperando = 0;
  let terminados = 0;
  for (const t of trabajos.lista) {
    if (t.estado === 'cerrado') terminados++;
    else activos++;
    if (t.esperandoFde || t.estado === 'pausado') esperando++;
  }
  return { activos, esperando, terminados };
}

export function abrirTrabajo(id: string) {
  trabajos.seleccionadoId = id;
  trabajos.ultimoTrabajoId = id;
  trabajos.ultimoLanzamiento = null;
  trabajos.vista = 'detalle';
  cargarUltimoLanzamientoActual(id);
}

export function irVistaTrabajos(vista: VistaTrabajos) {
  trabajos.vista = vista;
}

export function alternarFijado(id: string) {
  const item = trabajos.lista.find((t) => t.id === id);
  if (item) item.fijado = !item.fijado;
}

export function abrirHojaNuevo() {
  trabajos.vista = 'tablero';
  trabajos.hojaNuevoAbierta = true;
}

export function cerrarHojaNuevo() {
  trabajos.hojaNuevoAbierta = false;
}

/** Acepta un trabajo y lo cambia a «en curso» en el estado local. */
export async function aceptarTrabajoActual(id: string) {
  trabajos.error = null;
  try {
    const actualizado = await servicios.aceptarTrabajo(id);
    const idx = trabajos.lista.findIndex((t) => t.id === id);
    if (idx !== -1) {
      trabajos.lista[idx] = actualizado;
    }
    trabajos.seleccionadoId = id;
    trabajos.ultimoTrabajoId = id;
    return actualizado;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function renombrarTrabajoActual(
  id: string,
  titulo: string
): Promise<{ ok: true; trabajo: Trabajo } | { ok: false; error: string }> {
  const validacion = validarNuevoTitulo(titulo);
  if (!validacion.ok) {
    return { ok: false, error: validacion.error };
  }
  if (!servicios.renombrarTrabajo) {
    return { ok: false, error: 'No se puede renombrar el trabajo en este entorno.' };
  }
  trabajos.error = null;
  try {
    const actualizado = await servicios.renombrarTrabajo(id, validacion.titulo);
    const idx = trabajos.lista.findIndex((t) => t.id === id);
    if (idx !== -1) {
      const previo = trabajos.lista[idx];
      trabajos.lista[idx] = {
        ...previo,
        ...actualizado,
        empresario: {
          ...previo.empresario,
          ...actualizado.empresario,
          trabajos: previo.empresario.trabajos,
        },
        mensajes: previo.mensajes,
      };
      return { ok: true, trabajo: trabajos.lista[idx] };
    }
    return { ok: true, trabajo: actualizado };
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    trabajos.error = msg;
    return { ok: false, error: msg };
  }
}

export async function crearNuevoTrabajo(entrada: NuevoTrabajoEntrada) {
  trabajos.error = null;
  try {
    const nuevo = await servicios.crearTrabajo(entrada);
    trabajos.lista = [nuevo, ...trabajos.lista];
    trabajos.seleccionadoId = nuevo.id;
    trabajos.ultimoTrabajoId = nuevo.id;
    trabajos.hojaNuevoAbierta = false;
    trabajos.vista = 'detalle';
    return nuevo;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export async function enviarInstruccion(id: string, texto: string, origen: 'texto' | 'voz' = 'texto') {
  trabajos.error = null;
  try {
    const msg = await servicios.enviarInstruccionTrabajo(id, texto, origen);
    const item = trabajos.lista.find((t) => t.id === id);
    if (item) {
      item.mensajes = [...item.mensajes, msg];
      item.ultimoEvento = `Instrucción guardada · ${msg.hora ?? 'ahora'}`;
    }
    return msg;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

export function limpiarDatosLocalesTrabajos() {
  trabajos.busqueda = '';
  trabajos.sectorActivo = null;
  trabajos.filtroEstado = 'todos';
  trabajos.datosBorrados = true;
}

let seqLanzamiento = 0;

export async function crearLanzamientoActual(
  trabajoId: string,
  fdeId: string,
  objetivo: string,
  origen: OrigenLanzamientoDb
): Promise<LanzamientoDb | null> {
  trabajos.error = null;
  if (!esConsultor()) { trabajos.error = AVISO_CONSULTOR; return null; }
  trabajos.lanzando = true;
  try {
    const nuevo = await repositorioSupabase.crearLanzamiento(trabajoId, fdeId, objetivo, origen);
    if (trabajos.seleccionadoId === trabajoId) {
      seqLanzamiento++;
      trabajos.ultimoLanzamiento = nuevo;
    }
    return nuevo;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
    return null;
  } finally {
    trabajos.lanzando = false;
  }
}

export async function cargarUltimoLanzamientoActual(trabajoId: string): Promise<LanzamientoDb | null> {
  if (!esConsultor()) return null;
  const seq = ++seqLanzamiento;
  try {
    const usuario = authFde.usuario;
    const ult = await repositorioSupabase.obtenerUltimoLanzamiento(trabajoId);
    if (seq !== seqLanzamiento || usuario !== authFde.usuario || trabajos.seleccionadoId !== trabajoId) return null;
    trabajos.ultimoLanzamiento = ult;
    return ult;
  } catch {
    return null;
  }
}
