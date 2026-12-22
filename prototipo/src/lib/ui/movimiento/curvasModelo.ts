import { leerCurva, type CurvaDeFamilia } from './familiasCurvas';
import { resorte } from './movimientoModelo';

export type Curva = (t: number) => number;

/**
 * Con tempo 1, los segundos del catálogo son el tiempo real en pantalla.
 */
export const TEMPO = 1;
export const ms = (segundos: number) => segundos * 1000 * TEMPO;
const DOS_PI = Math.PI * 2;

export const curvas = {
  expoOut: (t: number) => t >= 1 ? 1 : 1 - 2 ** (-10 * t),
  expoInOut: (t: number) => t <= 0 ? 0 : t >= 1 ? 1 : t < .5 ? 2 ** (20 * t - 10) / 2 : (2 - 2 ** (-20 * t + 10)) / 2,
  backOut: (t: number, c = 1.3) => 1 + (c + 1) * (t - 1) ** 3 + c * (t - 1) ** 2,
  elasticOut: (t: number, amplitud = 1, periodo = .4) => {
    if (t <= 0 || t >= 1) return t <= 0 ? 0 : 1;
    const a = Math.max(1, amplitud), s = periodo / DOS_PI * Math.asin(1 / a);
    return a * 2 ** (-10 * t) * Math.sin((t - s) * DOS_PI / periodo) + 1;
  },
} satisfies Record<string, Curva>;

export type CurvaFija =
  | 'expo.out'
  | 'expo.inOut'
  | 'back.out'
  | 'elastic.out'
  | 'resorte'
  | 'resorte.suave'
  | 'resorte.vivo'
  | 'power2.out'
  | 'power3.out'
  | 'power4.out'
  | 'power2.in'
  | 'seleccion';
export type NombreCurva = CurvaFija | CurvaDeFamilia;

export const funciones: Record<CurvaFija, Curva> = {
  // Nombre histórico: hoy es una cuártica (power3.out de GSAP), más pareja que la exponencial.
  'expo.out': (t) => 1 - (1 - t) ** 4,
  'expo.inOut': curvas.expoInOut,
  'back.out': curvas.backOut,
  'elastic.out': (t) => curvas.elasticOut(t, 1, .45),
  resorte: resorte(.9, .32, .42),
  'resorte.suave': resorte(.96, .34, .46),
  'resorte.vivo': resorte(.84, .30, .44),
  seleccion: (t) => 1 - (1 - t) ** 4,
  'power2.in': (t) => t ** 3,
  'power2.out': (t) => 1 - (1 - t) ** 3,
  'power3.out': (t) => 1 - (1 - t) ** 4,
  'power4.out': (t) => 1 - (1 - t) ** 5,
};

const leidas = new Map<string, Curva>();
/** Función de una curva por su nombre. Las curvas fijas de Quimera tienen prioridad sobre las familias. */
export function curvaDe(nombre: NombreCurva): Curva {
  if (Object.hasOwn(funciones, nombre)) return funciones[nombre as CurvaFija];
  let funcion = leidas.get(nombre);
  if (!funcion) {
    funcion = leerCurva(nombre)?.funcion;
    if (!funcion) throw new Error(`Curva desconocida: ${nombre}`);
    leidas.set(nombre, funcion);
  }
  return funcion;
}

/** Convierte una curva JS en `linear(...)` muestreado; se calcula una vez por curva. */
export function linealCss(curva: Curva, puntos = 48) {
  const valores: string[] = [];
  for (let i = 0; i <= puntos; i++) valores.push(String(Math.round(curva(i / puntos) * 10000) / 10000));
  return `linear(${valores.join(',')})`;
}
