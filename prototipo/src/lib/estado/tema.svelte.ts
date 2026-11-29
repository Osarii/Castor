import { flushSync } from 'svelte';
import { movimientoReducido } from './accesibilidad.svelte';

export type Tema = 'light' | 'dark';
const CLAVE = 'castor-tema';

function guardado(): Tema {
  try {
    const t = localStorage.getItem(CLAVE);
    if (t === 'light' || t === 'dark') return t;
  } catch {}
  return 'dark';
}

export const tema = $state({ actual: guardado() });

function aplicar(t: Tema) {
  tema.actual = t;
  document.documentElement.dataset.theme = t;
  document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]').forEach(meta => {
    meta.content = t === 'dark' ? '#121315' : '#f5f5f6';
  });
  flushSync();
  try { localStorage.setItem(CLAVE, t); } catch {}
}

/** Cambia el tema con un revelado circular que nace del botón pulsado. */
export function cambiarTema(origen?: HTMLElement) {
  const sig: Tema = tema.actual === 'dark' ? 'light' : 'dark';
  const raiz = document.documentElement;
  const reduce = movimientoReducido();
  if (reduce || !document.startViewTransition || !origen) return aplicar(sig);

  const r = origen.getBoundingClientRect();
  const x = r.left + r.width / 2, y = r.top + r.height / 2;
  const fin = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
  // Sin transiciones CSS mientras se fotografía el tema nuevo: si no, cada
  // elemento animaría su color dentro del revelado y se perderían cuadros.
  raiz.classList.add('sin-trans');
  const vt = document.startViewTransition(() => aplicar(sig));
  vt.ready.then(() => {
    if (movimientoReducido()) return;
    raiz.animate(
      { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${fin}px at ${x}px ${y}px)`] },
      { duration: 560, easing: 'cubic-bezier(.22,.8,.2,1)', pseudoElement: '::view-transition-new(root)' },
    );
  }).catch(() => {});
  const terminar = () => raiz.classList.remove('sin-trans');
  vt.finished.then(terminar, terminar);
}
