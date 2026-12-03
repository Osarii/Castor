import type { Estado } from './modelo';

type Ease = (t: number) => number;
export type FaseOrbe = 'reposo' | 'bola' | 'orbe' | 'tarjeta';
export const unidad = (v: number) => Math.max(0, Math.min(1, v));

export function cubicBezier(x1: number, y1: number, x2: number, y2: number): Ease {
  const curva = (t: number, a: number, b: number) => 3 * (1 - t) * t * ((1 - t) * a + t * b) + t ** 3;
  return (x) => {
    if (x <= 0 || x >= 1) return unidad(x);
    let lo = 0, hi = 1;
    for (let i = 0; i < 18; i++) {
      const medio = (lo + hi) / 2;
      if (curva(medio, x1, x2) < x) lo = medio;
      else hi = medio;
    }
    return curva((lo + hi) / 2, y1, y2);
  };
}

export const E = {
  out: cubicBezier(.22, 1, .36, 1), io: cubicBezier(.65, 0, .35, 1),
  vortex: cubicBezier(.6, 0, .2, 1), card: cubicBezier(.65, 0, .2, 1),
};

export interface Track {
  ch: string;
  from: number;
  to: number;
  t0: number;
  t1: number;
  ease: Ease;
}

export const T = (ch: string, from: number, to: number, t0: number, t1: number, ease = E.out): Track =>
  ({ ch, from, to, t0, t1, ease });

export function muestra(pistas: readonly Track[], ms: number) {
  const valores: Record<string, number> = {};
  for (const { ch, from, to, t0, t1, ease } of pistas) {
    if (ms < t0) continue;
    const p = t1 <= t0 ? 1 : ease(unidad((ms - t0) / (t1 - t0)));
    valores[ch] = from + (to - from) * p;
  }
  return valores;
}

export function sleep(ms: number, signal: AbortSignal) {
  return new Promise<void>(resolve => {
    if (signal.aborted) { resolve(); return; }
    const id = setTimeout(fin, ms);
    function fin() {
      clearTimeout(id);
      signal.removeEventListener('abort', fin);
      resolve();
    }
    signal.addEventListener('abort', fin, { once: true });
  });
}

export function play(pistas: readonly Track[], signal: AbortSignal, pintar: (valores: Record<string, number>) => void) {
  return new Promise<void>(resolve => {
    if (signal.aborted || !pistas.length) { resolve(); return; }
    const inicio = performance.now(), duracion = Math.max(...pistas.map(p => p.t1));
    let id = 0;
    function fin() {
      cancelAnimationFrame(id);
      signal.removeEventListener('abort', fin);
      resolve();
    }
    function cuadro(ahora: number) {
      const ms = Math.max(0, ahora - inicio);
      pintar(muestra(pistas, ms));
      if (ms >= duracion || signal.aborted) fin();
      else id = requestAnimationFrame(cuadro);
    }
    signal.addEventListener('abort', fin, { once: true });
    cuadro(inicio);
  });
}

export const launch = (ancho: number, bola: number, formulario: number) => [
  T('formulario', formulario, 0, 0, 145), T('ancho', ancho, bola, 45, 340, E.io),
  T('bola', 0, 1, 80, 300),
];
export const ASSEMBLE = [T('bola', 1, 0, 0, 230), T('orbAlpha', 0, 1, 0, 440),
  T('orbK', 0, 1, 0, 520), T('orbSpin', 0, .9, 0, 520), T('rotulo', 0, 1, 140, 400)];
export const RESOLVE = [T('orbSweep', 0, 1, 0, 420, E.io), T('orbSpin', .9, .3, 0, 420)];
export const CONDENSE = [T('orbK', 1, 0, 0, 310, E.vortex), T('orbVortex', 0, 1.6, 0, 310, E.vortex),
  T('orbAlpha', 1, 0, 160, 340), T('rotulo', 1, 0, 0, 180), T('bola', 0, 1, 100, 310)];
export const UNFOLD = (bola: number, ancho: number) => [T('ancho', bola, ancho, 0, 400, E.card),
  T('bola', 1, 0, 75, 310), T('tarjeta', 0, 1, 115, 400)];
export const R_OUT = (formulario: number, bola: number, tarjeta: number) =>
  [T('formulario', formulario, 0, 0, 140), T('bola', bola, 0, 0, 140), T('tarjeta', tarjeta, 0, 0, 140)];
export const R_IN = [T('orbAlpha', 0, 1, 0, 180), T('rotulo', 0, 1, 0, 180)];
export const R_RESOLVE = [T('orbSweep', 0, 1, 0, 0)];
export const R_CONDENSE = [T('orbAlpha', 1, 0, 0, 180), T('rotulo', 1, 0, 0, 180)];
export const R_UNFOLD = [T('tarjeta', 0, 1, 0, 180)];

export function faseOrbe(abierto: boolean, estado: Estado, respuesta: string, lanzada: boolean): FaseOrbe {
  if (!abierto || estado === 'error') return 'reposo';
  if (estado === 'comprobando' || estado === 'pensando' || estado === 'ejecutando') return 'orbe';
  if (respuesta.trim() && (estado === 'listo' || estado === 'esperando')) return 'tarjeta';
  return lanzada ? 'bola' : 'reposo';
}
