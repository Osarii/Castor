import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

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

export type NombreCurva = 'expo.out' | 'expo.inOut' | 'back.out' | 'elastic.out' | 'resorte' | 'power2.out' | 'power3.out' | 'power2.in' | 'seleccion';
export const funciones: Record<NombreCurva, Curva> = {
  // Nombre histórico: hoy es una cuártica (power3.out de GSAP), más pareja que la exponencial.
  'expo.out': (t) => 1 - (1 - t) ** 4,
  'expo.inOut': curvas.expoInOut,
  'back.out': curvas.backOut,
  'elastic.out': (t) => curvas.elasticOut(t, 1, .45),
  resorte: resorte(.9, .32, .42),
  seleccion: (t) => 1 - (1 - t) ** 4,
  'power2.in': (t) => t ** 3,
  'power2.out': (t) => 1 - (1 - t) ** 3,
  'power3.out': (t) => 1 - (1 - t) ** 4,
};
// Aproximaciones para motores sin linear(); conservan el carácter de cada curva.
const respaldo: Record<NombreCurva, string> = {
  'expo.out': 'cubic-bezier(.25,1,.5,1)', 'expo.inOut': 'cubic-bezier(.87,0,.13,1)',
  'back.out': 'cubic-bezier(.34,1.45,.64,1)', 'elastic.out': 'cubic-bezier(.34,1.56,.64,1)', resorte: 'cubic-bezier(.22,.75,.32,1)',
  seleccion: 'cubic-bezier(.22,1,.36,1)',
  'power2.out': 'cubic-bezier(.215,.61,.355,1)', 'power3.out': 'cubic-bezier(.25,1,.5,1)', 'power2.in': 'cubic-bezier(.5,0,.75,0)',
};

/** Convierte una curva JS en `linear(...)` muestreado; se calcula una vez por curva. */
export function linealCss(curva: Curva, puntos = 48) {
  const valores: string[] = [];
  for (let i = 0; i <= puntos; i++) valores.push(String(Math.round(curva(i / puntos) * 10000) / 10000));
  return `linear(${valores.join(',')})`;
}

const cache = new Map<NombreCurva, string>();
let conLineal: boolean | undefined;
export function curvaCss(nombre: NombreCurva) {
  if (nombre === 'expo.out' || nombre === 'seleccion') return respaldo[nombre];
  conLineal ??= typeof CSS !== 'undefined' && !!CSS.supports?.('animation-timing-function', 'linear(0, 1)');
  if (!conLineal) return respaldo[nombre];
  let css = cache.get(nombre);
  if (!css) cache.set(nombre, css = linealCss(funciones[nombre], nombre.startsWith('elastic') || nombre === 'resorte' ? 64 : 40));
  return css;
}

export function armazonQuieto(nodo?: Element) {
  return nodo?.ownerDocument?.documentElement?.hasAttribute('data-vista-previa-interactiva') ?? false;
}

export function puedeAnimar(nodo?: Element, soloFundido = false) {
  return typeof nodo?.animate === 'function' && !armazonQuieto(nodo) && (soloFundido || !movimientoReducido());
}
