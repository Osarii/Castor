import type { EstadoCuentaCodex } from '$lib/servicios/cuentasCodex';

export function etiquetaSesion(cuenta: EstadoCuentaCodex): string {
  if (cuenta.sesion_iniciada) return 'Sesión iniciada';
  if (cuenta.estado_sesion === 'sin_sesion' || (!cuenta.estado_sesion && cuenta.detalle === 'Sin sesión iniciada')) return 'Sin sesión iniciada';
  if (cuenta.estado_sesion === 'no_instalado') return 'No está instalado';
  return 'No se puede comprobar';
}
