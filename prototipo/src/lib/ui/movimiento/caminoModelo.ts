import { curvaDe, type NombreCurva } from './curvasModelo';

export type Punto = readonly [x: number, y: number];

const acotar = (k: number) => Math.min(1, Math.max(0, k));

/** Avance de 0 a 1 entre dos segundos. Sirve para lienzos, donde no hay un elemento que animar. */
export function avanceEntre(ahora: number, desde: number, hasta: number, curva: NombreCurva = 'power3.out') {
  if (ahora <= desde) return 0;
  if (ahora >= hasta) return 1;
  return curvaDe(curva)((ahora - desde) / (hasta - desde));
}

/** Mide una línea de puntos una sola vez para recorrerla por avance, de 0 a 1. */
export function medirCamino(puntos: readonly Punto[]) {
  if (!puntos.length) throw new Error('El camino necesita al menos un punto');
  const marcas = [0];
  for (let i = 1; i < puntos.length; i++) {
    marcas.push(marcas[i - 1] + Math.hypot(puntos[i][0] - puntos[i - 1][0], puntos[i][1] - puntos[i - 1][1]));
  }
  const largo = marcas.at(-1)!;

  function en(avance: number): Punto {
    const metros = acotar(avance) * largo;
    let i = 1;
    while (i < marcas.length - 1 && marcas[i] < metros) i++;
    if (i >= puntos.length) return puntos[0];
    const paso = marcas[i] - marcas[i - 1], k = paso ? (metros - marcas[i - 1]) / paso : 0;
    const [a, b] = [puntos[i - 1], puntos[i]];
    return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k];
  }

  /** Dirección en radianes. `margen` mira un poco antes y después para no girar de golpe en las esquinas. */
  function angulo(avance: number, margen = .02) {
    const a = en(avance - margen), b = en(avance + margen);
    return Math.atan2(b[1] - a[1], b[0] - a[0]);
  }

  /** Los puntos que forman el pedazo entre dos avances, con sus esquinas. */
  function tramo(desde: number, hasta: number): Punto[] {
    const a = acotar(Math.min(desde, hasta)), b = acotar(Math.max(desde, hasta));
    if (a === b) return [];
    return [en(a), ...puntos.filter((_, i) => marcas[i] > a * largo && marcas[i] < b * largo), en(b)];
  }

  return { largo, en, angulo, tramo };
}

export type OpcionesRecorrido = { desde?: number; hasta?: number; curva?: NombreCurva; orientar?: boolean | number; muestras?: number };

/** Poses de un elemento que sigue el camino. La curva ya viene aplicada, así que entre poses el paso es parejo. */
export function posesDeCamino(camino: Pick<ReturnType<typeof medirCamino>, 'en' | 'angulo'>,
  { desde = 0, hasta = 1, curva = 'power2.inOut', orientar = false, muestras = 32 }: OpcionesRecorrido = {}) {
  const total = Math.max(1, Math.round(muestras)), sentido = hasta < desde ? Math.PI : 0;
  let previo: number | undefined;
  return Array.from({ length: total + 1 }, (_, i) => {
    const t = i / total, avance = desde + (hasta - desde) * curvaDe(curva)(t);
    const [x, y] = camino.en(avance);
    if (orientar === false) return { en: t, x, y };
    let giro = camino.angulo(avance) + sentido;
    // Por el lado corto: pasar de 179 a -179 grados no debe dar una vuelta entera.
    if (previo !== undefined) giro += Math.round((previo - giro) / (Math.PI * 2)) * Math.PI * 2;
    previo = giro;
    return { en: t, x, y, rotar: giro * 180 / Math.PI + (orientar === true ? 0 : orientar) };
  });
}
