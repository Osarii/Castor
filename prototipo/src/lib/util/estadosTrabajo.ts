// Etiquetas honestas y helpers compartidos para trabajos del FDE (escritorio y móvil).
import type { EstadoTrabajo } from '$lib/tipos';
import type { EstadoTrabajoDb } from '../../movil/datos/tipos';

export const ETIQUETAS_ESTADO_DB: Record<EstadoTrabajoDb, string> = {
  recibido: 'Recibido',
  revision: 'En revisión',
  propuesta: 'Propuesta enviada',
  aceptado: 'Aceptado por el empresario',
  en_marcha: 'En marcha',
  pausado: 'Pausado',
  terminado: 'Terminado',
};

const ETIQUETAS_ESTADO_LOCAL: Record<EstadoTrabajo, string> = {
  abierto: 'Recibido',
  en_curso: 'En revisión',
  pausado: 'Pausado',
  cerrado: 'Terminado',
};

export function etiquetaEstadoTrabajo(estado: EstadoTrabajoDb | EstadoTrabajo | string): string {
  if (estado in ETIQUETAS_ESTADO_DB) {
    return ETIQUETAS_ESTADO_DB[estado as EstadoTrabajoDb];
  }
  if (estado in ETIQUETAS_ESTADO_LOCAL) {
    return ETIQUETAS_ESTADO_LOCAL[estado as EstadoTrabajo];
  }
  return estado;
}

export function etiquetaTomadoPorTi(estado: EstadoTrabajoDb | EstadoTrabajo | string): string {
  const etq = etiquetaEstadoTrabajo(estado);
  return `Tomado por ti · ${etq.toLocaleLowerCase('es')}`;
}

export function etiquetaEmpresario(nombre?: string | null, negocio?: string | null): string {
  const n = nombre?.trim() ?? '';
  const neg = negocio?.trim() ?? '';
  if (neg && n) return `${neg} · ${n}`;
  if (n) return n;
  if (neg) return neg;
  return 'Empresario';
}

export function tienePresupuestoReal(trabajo: {
  presupuestoMin?: number;
  presupuestoMax?: number;
}): boolean {
  return (trabajo.presupuestoMin ?? 0) > 0 || (trabajo.presupuestoMax ?? 0) > 0;
}

const ETIQUETAS_LANZAMIENTO: Record<string, string> = {
  pendiente: 'Pendiente',
  tomado: 'Tomado por el puente',
  en_curso: 'En curso',
  verificado: 'Verificado',
  fallido: 'Fallido',
  cancelado: 'Cancelado',
};

export function etiquetaEstadoLanzamiento(estado: string): string {
  return ETIQUETAS_LANZAMIENTO[estado] ?? estado;
}
