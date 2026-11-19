// Estado del módulo Castor Trabajos (solo en memoria / datos de ejemplo).
import { servicios } from '$lib/servicios';
import type { PerfilFde, SectorTrabajo, Trabajo } from '$lib/tipos';

export type VistaTrabajos =
  | 'tablero'
  | 'detalle'
  | 'perfil'
  | 'audio'
  | 'chat'
  | 'aprobar'
  | 'calificar'
  | 'estados';

export const trabajos = $state({
  lista: [] as Trabajo[],
  perfil: null as PerfilFde | null,
  cargado: false,
  sectorActivo: 'Todos' as 'Todos' | SectorTrabajo,
  seleccionadoId: null as string | null,
  vista: 'tablero' as VistaTrabajos,
  error: null as string | null,
});

export async function cargarTrabajos() {
  trabajos.error = null;
  try {
    const [lista, perfil] = await Promise.all([
      servicios.listarTrabajos(),
      servicios.obtenerPerfilFde(),
    ]);
    trabajos.lista = lista;
    trabajos.perfil = perfil;
    if (!trabajos.seleccionadoId && lista.length > 0) {
      trabajos.seleccionadoId = lista[0].id;
    }
    trabajos.cargado = true;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
  }
}

export function filtrarSector(sector: 'Todos' | SectorTrabajo) {
  trabajos.sectorActivo = sector;
}

export function trabajosFiltrados(): Trabajo[] {
  if (trabajos.sectorActivo === 'Todos') return trabajos.lista;
  return trabajos.lista.filter((t) => t.sector === trabajos.sectorActivo);
}

export function trabajoSeleccionado(): Trabajo | null {
  return (
    trabajos.lista.find((t) => t.id === trabajos.seleccionadoId) ??
    trabajos.lista[0] ??
    null
  );
}

export function abrirTrabajo(id: string) {
  trabajos.seleccionadoId = id;
  trabajos.vista = 'detalle';
}

export function irVistaTrabajos(vista: VistaTrabajos) {
  trabajos.vista = vista;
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
    return actualizado;
  } catch (err) {
    trabajos.error = err instanceof Error ? err.message : String(err);
    return null;
  }
}

/** Simula la aprobación local de un hito (sin pago real). */
export function aprobarHitoLocal(trabajoId: string, hitoId: string) {
  const trabajo = trabajos.lista.find((t) => t.id === trabajoId);
  if (!trabajo) return;
  const hito = trabajo.hitos.find((h) => h.id === hitoId);
  if (hito) hito.estado = 'aprobado';
}

/** Agrega un mensaje local al hilo del trabajo (sin chat en vivo). */
export function enviarMensajeLocal(trabajoId: string, texto: string) {
  const limpio = texto.trim();
  if (!limpio) return;
  const trabajo = trabajos.lista.find((t) => t.id === trabajoId);
  if (!trabajo) return;
  trabajo.mensajes.push({
    id: `m-${Date.now()}-${trabajo.mensajes.length}`,
    quien: 'emp',
    autor: 'Tú',
    hora: 'ahora',
    texto: limpio,
  });
}
