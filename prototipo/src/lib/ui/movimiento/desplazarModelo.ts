import { funciones, type NombreCurva } from './curvasModelo';

/** Calcula una posición intermedia acotada con la curva del motor. */
export function pasoDesplazamiento(origen: number, destino: number, fraccion: number, curva: NombreCurva = 'power4.out') {
  const t = Math.max(0, Math.min(1, fraccion));
  if (t <= 0) return origen;
  if (t >= 1) return destino;
  return origen + (destino - origen) * funciones[curva](t);
}

/**
 * Distingue saltos discretos de rueda de ratón frente a gestos continuos de trackpad.
 * El trackpad de macOS entrega deltas pequeños o de inercia nativa; no se intercepta.
 */
export function esRuedaDiscreta(evento: Pick<WheelEvent, 'deltaMode' | 'deltaY' | 'ctrlKey'>) {
  if (evento.ctrlKey) return false;
  if (evento.deltaMode !== 0) return true;
  const abs = Math.abs(evento.deltaY);
  // Un clic de rueda en WebKit/macOS llega como 40 px.
  return abs >= 40 && Number.isInteger(evento.deltaY) && abs % 4 === 0;
}

/** Calcula el destino vertical dentro del contenedor para mantener visible un elemento hijo. */
export function calcularDestinoVisible(
  contenedor: { scrollTop: number; clientHeight: number; scrollHeight: number; top: number },
  elemento: { top: number; height: number },
  bloque: 'start' | 'center' | 'nearest' = 'nearest',
  margen = 12,
) {
  const max = Math.max(0, contenedor.scrollHeight - contenedor.clientHeight);
  const relativoTop = elemento.top - contenedor.top + contenedor.scrollTop;
  const relativoBottom = relativoTop + elemento.height;
  let destino = contenedor.scrollTop;
  if (bloque === 'start') {
    destino = relativoTop - margen;
  } else if (bloque === 'center') {
    destino = relativoTop - (contenedor.clientHeight - elemento.height) / 2;
  } else {
    const visibleTop = contenedor.scrollTop + margen;
    const visibleBottom = contenedor.scrollTop + contenedor.clientHeight - margen;
    if (relativoTop < visibleTop) destino = relativoTop - margen;
    else if (relativoBottom > visibleBottom) destino = relativoBottom - contenedor.clientHeight + margen;
  }
  return Math.max(0, Math.min(max, Math.round(destino)));
}
