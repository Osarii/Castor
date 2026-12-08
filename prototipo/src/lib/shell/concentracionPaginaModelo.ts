import type { SesionRegistrada } from './concentracionModelo';

export function minutosDeConcentracion(historial: readonly SesionRegistrada[]): number {
  return historial.reduce((total, sesion) => total + sesion.minutos, 0);
}
