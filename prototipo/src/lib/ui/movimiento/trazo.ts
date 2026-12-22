import { demoras, fotogramas, grupo, type Movimiento, type Opciones } from './motor';

type Trazo = SVGGeometryElement;

/** Prepara un trazo para que 0 sea vacío y 1 sea completo, sin medir su longitud. */
export function prepararTrazo(trazo: Trazo) {
  trazo.setAttribute('pathLength', '1');
  // non-scaling-stroke mide los guiones en pantalla e ignora pathLength.
  trazo.style.vectorEffect = 'none';
  trazo.style.strokeDasharray = '1';
  return (avance: number) => { trazo.style.strokeDashoffset = String(1 - Math.max(0, Math.min(1, avance))); };
}

/** Dibuja uno o varios trazos SVG. */
export function dibujar(objetivo: Trazo | Iterable<Trazo>, opciones: Pick<Opciones, 'dur' | 'curva' | 'retraso' | 'escalonar'> = {}): Movimiento {
  const trazos = Symbol.iterator in objetivo ? [...objetivo] : [objetivo];
  const esperas = demoras(opciones, trazos.length);
  return grupo(trazos.map((trazo, i) => {
    prepararTrazo(trazo)(1);
    // SVG comparte con HTML todo lo que usa el motor: style, animate y el estilo calculado.
    return fotogramas(trazo as unknown as HTMLElement, [{ strokeDashoffset: 1 }, { strokeDashoffset: 0 }],
      opciones.dur ?? 1.2, opciones.curva ?? 'power2.inOut', esperas[i]);
  }));
}
