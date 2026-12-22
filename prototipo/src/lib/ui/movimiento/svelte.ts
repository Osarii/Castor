import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import type { TransitionConfig } from 'svelte/transition';
import { curvaCss, curvaDe, ms } from './curvas';
import { anunciarTransformacion, crearAnimacion, desde, desdeRelativo, duracion, duraciones, fotograma, lectura, type Movimiento, type Opciones, type Vars } from './motor';
import { diferencia, type Rect } from './flip';
import { fundidoReducido } from './movimientoModelo';

export type Efecto = Opciones & {
  vars: Vars; durSalida?: number; ancla?: () => Rect | undefined; esquina?: 'izquierda' | 'derecha'; habilitado?: () => boolean;
  pivote?: () => { x: number; y: number } | undefined;
  durReducida?: number;
};
export const caja: Efecto = { vars: { escala: .955, y: 20, opacidad: 0 }, dur: duraciones.panel, curva: 'power4.out' };
export const velo: Efecto = { vars: { opacidad: 0 }, dur: duraciones.panel, curva: 'power3.out' };
export const menu: Efecto = { vars: { escala: .96, y: 6, opacidad: 0 }, dur: .22, curva: 'power4.out', esquina: 'izquierda' };
export const borde: Efecto = { vars: { y: -24, opacidad: 0 }, dur: duraciones.panel, curva: 'power4.out' };
export const apertura: Efecto = { vars: { y: -6, opacidad: 0 }, dur: duraciones.control, curva: 'power4.out' };
export const aviso: Efecto = { vars: { y: -10, escala: .95, opacidad: 0 }, dur: duraciones.control, curva: 'power4.out', esquina: 'derecha' };

export function duracionSalida(efecto: Efecto) {
  return efecto.durSalida === undefined ? duracion(efecto, 'salida') : Math.min(duraciones.salida, Math.max(0, efecto.durSalida));
}

const transicionesObservadas = new WeakSet<HTMLElement>();

function anunciarTransicion(el: HTMLElement) {
  if (transicionesObservadas.has(el) || typeof el.getAnimations !== 'function') return;
  transicionesObservadas.add(el);
  const observar = () => queueMicrotask(() => {
    // Svelte crea la animación WAAPI después de despachar el evento de inicio.
    const animacion = el.getAnimations().at(-1);
    const efecto = animacion?.effect as KeyframeEffect | null | undefined;
    if (!animacion || !efecto?.getKeyframes?.().some(cuadro => 'transform' in cuadro)) return;
    const liberar = anunciarTransformacion(el);
    void animacion.finished.then(liberar, liberar);
  });
  el.addEventListener('introstart', observar);
  el.addEventListener('outrostart', observar);
}

function transicion(el: HTMLElement, efecto: Efecto, salida: boolean, natural = lectura(el), rect?: Rect): TransitionConfig {
  const segundos = salida ? duracionSalida(efecto) : duracion(efecto);
  if (!segundos || efecto.habilitado?.() === false) return { duration: 0 };
  if (movimientoReducido()) return {
    duration: ms(efecto.durReducida ?? fundidoReducido),
    css: t => `opacity:${t * (natural.opacity ?? 1)};`,
  };
  const origen = (getComputedStyle(el).transformOrigin || '0 0').split(' ').map(parseFloat);
  const ancla = efecto.ancla?.();
  const reposo = rect?.width && rect.height ? rect : undefined;
  const delta = ancla && diferencia(ancla, reposo ?? el.getBoundingClientRect());
  const vars = delta ? {
    ...efecto.vars, ...delta,
    x: delta.x + origen[0] * (delta.escalaX - 1),
    y: delta.y + origen[1] * (delta.escalaY - 1),
    escala: undefined,
  } : { ...efecto.vars };
  if (!delta && (efecto.esquina || efecto.pivote) && vars.escala !== undefined) {
    const punto = efecto.pivote?.();
    const caja = reposo ?? el.getBoundingClientRect();
    const x = punto ? punto.x - caja.left : efecto.esquina === 'derecha' ? el.offsetWidth : 0;
    const y = punto ? punto.y - caja.top : 0;
    vars.x = (vars.x ?? 0) + (x - origen[0]) * (1 - vars.escala);
    vars.y = (vars.y ?? 0) + (y - origen[1]) * (1 - vars.escala);
  }
  const tieneTransform = fotograma(vars).transform !== undefined;
  if (tieneTransform) anunciarTransicion(el);
  const curva = salida ? curvaDe('power2.in') : curvaDe(efecto.curva ?? 'power4.out');
  return {
    duration: ms(segundos),
    delay: salida ? 0 : ms(efecto.retraso ?? 0),
    easing: curva,
    css(t, u) {
      const actual: Vars = {};
      for (const clave of Object.keys(vars) as (keyof Vars)[]) {
        const inicial = vars[clave];
        if (inicial === undefined) continue;
        if (clave === 'perspectiva') { actual.perspectiva = inicial; continue; }
        const final = clave === 'opacidad' ? natural.opacity ?? 1 : clave.startsWith('escala') ? 1 : 0;
        actual[clave] = t * final + u * inicial;
      }
      const cuadro = fotograma(actual, natural.transform);
      return (tieneTransform ? `transform:${cuadro.transform};` : '') +
        (cuadro.opacity !== undefined ? `opacity:${cuadro.opacity};` : '');
    },
  };
}

export function entrada(el: HTMLElement, efecto: Efecto = caja) { return transicion(el, efecto, false); }
export function salida(el: HTMLElement, efecto: Efecto = caja) { return transicion(el, efecto, true); }
export function alternarMovimiento(el: HTMLElement, efecto: Efecto = caja) {
  const natural = lectura(el);
  const rect = (efecto.ancla || efecto.pivote) ? el.getBoundingClientRect() : undefined;
  return ({ direction }: { direction?: 'in' | 'out' } = {}) => transicion(el, efecto, direction === 'out', natural, rect);
}

export function veloNativo(el: HTMLDialogElement) {
  let animacion: Animation | undefined;
  function animar(entrada: boolean) {
    const visible = animacion?.playState === 'running' ? Number(getComputedStyle(el, '::backdrop').opacity) : undefined;
    animacion?.cancel();
    if (typeof el.animate !== 'function') return;
    try {
      const cuadros = [fotograma({ opacidad: visible ?? (entrada ? 0 : 1) }), fotograma({ opacidad: entrada ? 1 : 0 })];
      animacion = crearAnimacion(el, cuadros, {
        pseudoElement: '::backdrop', duration: ms(movimientoReducido() ? fundidoReducido : entrada ? duraciones.panel : duracionSalida(caja)),
        easing: curvaCss(entrada ? 'power3.out' : 'power2.in'), fill: entrada ? 'none' : 'forwards',
      });
      // shortcut: si el WebView ignora pseudoElement, conserva el velo estático.
      if (!(animacion.effect as KeyframeEffect | null)?.pseudoElement) animacion.cancel();
    } catch { /* El velo sigue visible si el WebView no admite animar pseudoelementos. */ }
  }
  const abrir = () => animar(true), cerrar = () => animar(false);
  el.addEventListener('introstart', abrir);
  el.addEventListener('outrostart', cerrar);
  return { destroy() {
    animacion?.cancel();
    el.removeEventListener('introstart', abrir);
    el.removeEventListener('outrostart', cerrar);
  } };
}

export function aparecer(el: HTMLElement, efecto: Efecto = caja) {
  const movimiento = desdeRelativo(el, efecto.vars, efecto);
  return { destroy: movimiento.matar };
}

export function cambio(el: HTMLElement, { valor }: { valor: unknown }) {
  let movimiento: Movimiento | undefined;
  return {
    update(siguiente: { valor: unknown }) {
      if (siguiente.valor === valor) return;
      valor = siguiente.valor;
      movimiento = desde(el, { escala: 1.16 }, { dur: duraciones.pulso });
    },
    destroy() { movimiento?.matar(); },
  };
}
