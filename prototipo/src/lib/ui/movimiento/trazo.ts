import { curvaCss, ms, puedeAnimar, type NombreCurva } from './curvas';
import { crearAnimacion, demoras, fotogramas, grupo, type Movimiento, type Opciones } from './motor';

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

/**
 * Un tramo corto recorre el trazo de punta a punta: entra por el inicio y sale por el final, sin saltos.
 * `largo` es la parte del trazo que ocupa y `pausa`, los segundos vacíos entre vueltas.
 * Con `vuelve` avanza hasta esa parte del camino y se devuelve, como algo que no logra pasar.
 * Va sobre una copia del camino. Con movimiento reducido no se ve, y el camino de abajo queda quieto.
 */
export function recorrer(trazo: Trazo, { largo = .15, dur = 1.6, pausa = .6, retraso = 0, repetir = Infinity, curva = 'power2.inOut', vuelve }: {
  largo?: number; dur?: number; pausa?: number; retraso?: number; repetir?: number; curva?: NombreCurva; vuelve?: number;
} = {}): Movimiento {
  const pedazo = Math.max(.01, Math.min(1, largo));
  trazo.setAttribute('pathLength', '1');
  trazo.style.vectorEffect = 'none';
  trazo.style.strokeDasharray = `${pedazo} 3`;
  // En reposo el tramo queda justo antes del inicio, fuera de la vista.
  trazo.style.strokeDashoffset = String(pedazo);
  if (!puedeAnimar(trazo) || !(dur > 0)) return grupo([]);
  const ciclo = dur + Math.max(0, pausa);
  const animacion = crearAnimacion(trazo, vuelve !== undefined ? [
    { strokeDashoffset: pedazo, offset: 0, easing: curvaCss(curva) },
    { strokeDashoffset: pedazo - Math.max(0, Math.min(1, vuelve)), offset: dur / ciclo * .5, easing: curvaCss(curva) },
    { strokeDashoffset: pedazo, offset: dur / ciclo, easing: 'linear' },
    { strokeDashoffset: pedazo, offset: 1 },
  ] : [
    { strokeDashoffset: pedazo, offset: 0, easing: curvaCss(curva) },
    { strokeDashoffset: -1, offset: dur / ciclo, easing: 'linear' },
    ...(pausa > 0 ? [{ strokeDashoffset: -1, offset: 1 }] : []),
  ], { duration: ms(ciclo), delay: ms(retraso), iterations: Math.max(0, repetir) + 1, fill: 'none' });
  const matar = () => animacion.cancel();
  return { terminado: animacion.finished.then(() => {}, () => {}), matar };
}
