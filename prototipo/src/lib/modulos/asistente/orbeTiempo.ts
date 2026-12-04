import type { Estado } from './modelo';

export function faseOrbe(abierto: boolean, estado: Estado, respuesta: string, lanzada: boolean) {
  if (!abierto || estado === 'error') return 'reposo';
  if (estado === 'comprobando' || estado === 'pensando' || estado === 'ejecutando') return 'orbe';
  if (respuesta.trim() && (estado === 'listo' || estado === 'esperando')) return 'tarjeta';
  return lanzada ? 'bola' : 'reposo';
}
