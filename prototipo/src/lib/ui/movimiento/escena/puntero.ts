import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { anunciarTransformacion } from '../motor';
import { seguidor } from './muelle';

const conRaton = (e: PointerEvent) => e.pointerType === 'mouse' && !movimientoReducido();

/** Sigue al puntero dentro del elemento. La caja se mide una vez, al entrar. */
function dentro(el: HTMLElement, mover: (x: number, y: number, caja: DOMRect) => void, salir: () => void) {
  let caja: DOMRect | undefined, liberar: (() => void) | undefined;
  const entrar = (e: PointerEvent) => {
    if (!conRaton(e)) return;
    caja = el.getBoundingClientRect();
    liberar ??= anunciarTransformacion(el);
  };
  const seguir = (e: PointerEvent) => {
    if (caja) mover((e.clientX - caja.left) / caja.width - .5, (e.clientY - caja.top) / caja.height - .5, caja);
  };
  const dejar = () => { if (!caja) return; caja = undefined; salir(); };
  el.addEventListener('pointerenter', entrar);
  el.addEventListener('pointermove', seguir);
  el.addEventListener('pointerleave', dejar);
  return () => {
    liberar?.();
    el.removeEventListener('pointerenter', entrar);
    el.removeEventListener('pointermove', seguir);
    el.removeEventListener('pointerleave', dejar);
  };
}

/** Un botón que se acerca al puntero y vuelve a su sitio. */
export function magnetico(el: HTMLElement, { fuerza = .35, suavizado = .5 }: { fuerza?: number; suavizado?: number } = {}) {
  const s = seguidor([0, 0], (x, y) => {
    el.style.transform = x || y ? `translate3d(${x.toFixed(2)}px, ${y.toFixed(2)}px, 0)` : '';
  }, { respuesta: suavizado });
  const soltar = dentro(el, (x, y, caja) => s.ir(x * caja.width * fuerza, y * caja.height * fuerza), () => s.ir(0, 0));
  return { destroy() { soltar(); s.matar(); el.style.transform = ''; } };
}

/** Una tarjeta que se inclina en 3D hacia el puntero. */
export function inclinar(el: HTMLElement, { grados = 8, suavizado = .5 }: { grados?: number; suavizado?: number } = {}) {
  const s = seguidor([0, 0], (x, y) => {
    el.style.transform = x || y ? `perspective(900px) rotateX(${x.toFixed(3)}deg) rotateY(${y.toFixed(3)}deg)` : '';
  }, { respuesta: suavizado });
  const soltar = dentro(el, (x, y) => s.ir(-y * 2 * grados, x * 2 * grados), () => s.ir(0, 0));
  return { destroy() { soltar(); s.matar(); el.style.transform = ''; } };
}

/**
 * Un adorno que acompaña al puntero y crece sobre los elementos con `data-cursor`.
 * El valor de ese atributo queda en `dataset.cursorActivo` para cambiar su aspecto. El puntero real sigue visible.
 */
export function seguirPuntero(el: HTMLElement, { suavizado = .3, crecer = 3 }: { suavizado?: number; crecer?: number } = {}) {
  el.setAttribute('aria-hidden', 'true');
  el.style.cssText += ';position:fixed;left:0;top:0;pointer-events:none;opacity:0';
  const liberar = anunciarTransformacion(el);
  const s = seguidor([0, 0, 1], (x, y, escala) => {
    el.style.transform = `translate3d(${x.toFixed(2)}px, ${y.toFixed(2)}px, 0) translate(-50%, -50%) scale(${escala.toFixed(3)})`;
  }, { respuesta: suavizado });
  let visible = false;
  const mover = (e: PointerEvent) => {
    if (!conRaton(e)) return;
    const marca = (e.target as Element | null)?.closest?.<HTMLElement>('[data-cursor]');
    el.dataset.cursorActivo = marca?.dataset.cursor ?? '';
    const escala = marca ? crecer : 1;
    if (visible) s.ir(e.clientX, e.clientY, escala);
    else { visible = true; s.fijar(e.clientX, e.clientY, escala); el.style.opacity = '1'; }
  };
  const ocultar = () => { visible = false; el.style.opacity = '0'; };
  window.addEventListener('pointermove', mover, { passive: true });
  document.documentElement.addEventListener('pointerleave', ocultar);
  return { destroy() {
    s.matar(); liberar();
    window.removeEventListener('pointermove', mover);
    document.documentElement.removeEventListener('pointerleave', ocultar);
  } };
}
