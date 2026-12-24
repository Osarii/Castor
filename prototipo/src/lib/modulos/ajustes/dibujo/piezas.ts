// Piezas de los dibujos de Ajustes. Todo se mide en píxeles de pantalla: el dibujo crece, la letra no.
import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';

type P = [number, number];
export const puntos = (p: readonly P[]) => p.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');

/** Las tres caras visibles de una columna. `y` es el piso, `d` la profundidad. */
export function prisma(x: number, y: number, ancho: number, alto: number, d: number) {
  const k = d * .56;
  return {
    frente: [[x, y - alto], [x + ancho, y - alto], [x + ancho, y], [x, y]] as P[],
    costado: [[x + ancho, y - alto], [x + ancho + d, y - alto - k], [x + ancho + d, y - k], [x + ancho, y]] as P[],
    tapa: [[x, y - alto], [x + d, y - alto - k], [x + ancho + d, y - alto - k], [x + ancho, y - alto]] as P[],
  };
}

/** Marcas alrededor de la figura, como las de un instrumento. */
export function anillo(cx: number, cy: number, radio: number, cantidad = 72) {
  return Array.from({ length: cantidad }, (_, i) => {
    const a = i / cantidad * Math.PI * 2, largo = i % 6 ? 5 : 11, c = Math.cos(a), s = Math.sin(a);
    return { mayor: i % 6 === 0, d: `M${(cx + c * radio).toFixed(1)} ${(cy + s * radio).toFixed(1)}L${(cx + c * (radio + largo)).toFixed(1)} ${(cy + s * (radio + largo)).toFixed(1)}` };
  });
}

export const seisLados = (tono: TonoLado, cambios: Partial<Record<number, TonoLado>> = {}): TonoLado[] =>
  Array.from({ length: 6 }, (_, i) => cambios[i] ?? tono);

/** Camino con dobleces: puntos en píxeles, listo para el atributo d. */
export const trazoDe = (p: readonly P[]) => p.map(([x, y], i) => `${i ? 'L' : 'M'}${x.toFixed(1)} ${y.toFixed(1)}`).join('');
