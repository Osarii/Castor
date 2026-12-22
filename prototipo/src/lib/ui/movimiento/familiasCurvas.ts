import type { Curva } from './curvasModelo';

type Sentido = 'in' | 'out' | 'inOut';
type Familia = 'power1' | 'power2' | 'power3' | 'power4' | 'sine' | 'circ' | 'expoPura' | 'back' | 'elastic' | 'bounce';

/**
 * Curvas con nombre de GSAP. Los números van entre paréntesis:
 * `back.out(1.7)`, `elastic.out(1, .3)`, `steps(5)`, `bezier(.2, .8, .2, 1)`.
 */
export type CurvaDeFamilia =
  | `${Familia}.${Sentido}`
  | `back.${Sentido}(${number})`
  | `elastic.${Sentido}(${string})`
  | `steps(${number})`
  | `bezier(${string})`
  | 'lineal';

const potencias: Record<string, number> = { power1: 2, power2: 3, power3: 4, power4: 5 };

function rebotar(t: number) {
  const n = 7.5625, d = 2.75;
  if (t < 1 / d) return n * t * t;
  if (t < 2 / d) return n * (t - 1.5 / d) ** 2 + .75;
  if (t < 2.5 / d) return n * (t - 2.25 / d) ** 2 + .9375;
  return n * (t - 2.625 / d) ** 2 + .984375;
}

/** Cada familia se define por su salida; la entrada y el ida y vuelta se derivan. */
function salidaDe(familia: string, numeros: number[]): Curva | undefined {
  if (potencias[familia]) return t => 1 - (1 - t) ** potencias[familia];
  switch (familia) {
    case 'sine': return t => Math.sin(t * Math.PI / 2);
    case 'circ': return t => Math.sqrt(1 - (t - 1) ** 2);
    case 'expoPura': return t => 1 - 2 ** (-10 * t);
    case 'back': {
      const c = numeros[0] ?? 1.7;
      return t => 1 + (c + 1) * (t - 1) ** 3 + c * (t - 1) ** 2;
    }
    case 'elastic': {
      const amplitud = Math.max(1, numeros[0] ?? 1), periodo = numeros[1] || .3;
      const desfase = periodo / (2 * Math.PI) * Math.asin(1 / amplitud);
      return t => amplitud * 2 ** (-10 * t) * Math.sin((t - desfase) * 2 * Math.PI / periodo) + 1;
    }
    case 'bounce': return rebotar;
  }
}

function bezier([x1, y1, x2, y2]: number[]): Curva {
  const eje = (p1: number, p2: number, s: number) => 3 * p1 * s * (1 - s) ** 2 + 3 * p2 * s * s * (1 - s) + s ** 3;
  return t => {
    let bajo = 0, alto = 1;
    for (let i = 0; i < 24; i++) {
      const medio = (bajo + alto) / 2;
      if (eje(x1, x2, medio) < t) bajo = medio; else alto = medio;
    }
    return eje(y1, y2, (bajo + alto) / 2);
  };
}

export type CurvaLeida = { funcion: Curva; css?: string; puntos: number };

/** Lee el nombre de una curva de familia. Devuelve undefined si no la reconoce. */
export function leerCurva(nombre: string): CurvaLeida | undefined {
  const partes = /^([a-zA-Z]+\d?)(?:\.(in|out|inOut))?(?:\(([^)]*)\))?$/.exec(nombre.trim());
  if (!partes) return;
  const [, familia, sentido, argumentos] = partes;
  const numeros = argumentos ? argumentos.split(',').map(Number) : [];
  if (numeros.some(n => !Number.isFinite(n))) return;
  if (familia === 'lineal') return { funcion: t => t, css: 'linear', puntos: 1 };
  if (familia === 'steps') {
    const n = Math.floor(numeros[0]);
    if (!(n >= 1)) return;
    return { funcion: t => Math.floor(t * n + 1e-9) / n, css: `steps(${n}, end)`, puntos: n };
  }
  if (familia === 'bezier') {
    if (numeros.length !== 4 || [numeros[0], numeros[2]].some(x => x < 0 || x > 1)) return;
    return { funcion: acotar(bezier(numeros)), css: `cubic-bezier(${numeros.join(', ')})`, puntos: 48 };
  }
  const salida = sentido && salidaDe(familia, numeros);
  if (!salida) return;
  const entrada: Curva = t => 1 - salida(1 - t);
  const funcion = sentido === 'out' ? salida : sentido === 'in' ? entrada
    : (t: number) => t < .5 ? entrada(2 * t) / 2 : .5 + salida(2 * t - 1) / 2;
  return { funcion: acotar(funcion), puntos: familia === 'elastic' || familia === 'bounce' ? 96 : 48 };
}

/** Los extremos son exactos aunque la fórmula solo se acerque a 0 y a 1. */
function acotar(curva: Curva): Curva {
  return t => t <= 0 ? 0 : t >= 1 ? 1 : curva(t);
}
