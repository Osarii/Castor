export function totalEjecuciones(automatizaciones: readonly { historial: readonly unknown[] }[]): number {
  return automatizaciones.reduce((total, automatizacion) => total + automatizacion.historial.length, 0);
}
