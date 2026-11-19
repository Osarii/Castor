// Estado del módulo Castor Trabajos (flujo lineal de 5 pantallas, datos de ejemplo).
import { servicios } from '$lib/servicios';
import type { PerfilFde, SectorTrabajo, Trabajo } from '$lib/tipos';

export type VistaTrabajos = 'grabar' | 'resumen' | 'tablero' | 'detalle' | 'perfil';

export const trabajos = $state({
  lista: [] as Trabajo[],
  perfil: null as PerfilFde | null,
  cargado: false,
  sectorActivo: null as SectorTrabajo | null,
  busqueda: '',
  seleccionadoId: null as string | null,
  vista: 'grabar' as VistaTrabajos,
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

export function alternarSector(sector: SectorTrabajo) {
  trabajos.sectorActivo = trabajos.sectorActivo === sector ? null : sector;
}

export function buscarTrabajos(texto: string) {
  trabajos.busqueda = texto;
}

export function trabajosFiltrados(): Trabajo[] {
  const q = trabajos.busqueda.trim().toLowerCase();
  return trabajos.lista.filter((t) => {
    const okSector = !trabajos.sectorActivo || t.sector === trabajos.sectorActivo;
    const okTexto =
      !q ||
      t.titulo.toLowerCase().includes(q) ||
      t.sector.toLowerCase().includes(q);
    return okSector && okTexto;
  });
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
