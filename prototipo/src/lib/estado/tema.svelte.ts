import { flushSync } from 'svelte';
import { movimientoReducido } from './accesibilidad.svelte';
import { tiempoMovimiento } from '$lib/ui/transicion';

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

/** El cambio por botón usa un fundido de la captura, sin recortar toda la pantalla. */
export function cambiarTema(origen?: HTMLElement) {
  const sig: Tema = tema.actual === 'dark' ? 'light' : 'dark';
  const raiz = document.documentElement;
  const reduce = movimientoReducido();
  if (reduce || !document.startViewTransition || !origen) return aplicar(sig);

  // Sin transiciones CSS mientras se fotografía el tema nuevo: si no, cada
  // elemento animaría su color dentro del fundido y se perderían cuadros.
  raiz.classList.add('sin-trans');
  const vt = document.startViewTransition(() => aplicar(sig));
  vt.ready.then(() => {
    if (movimientoReducido()) return;
    const estilo = getComputedStyle(raiz);
    raiz.animate(
      { opacity: [0, 1] },
      { duration: tiempoMovimiento(estilo), easing: estilo.getPropertyValue('--e-out').trim() || 'ease-out', pseudoElement: '::view-transition-new(root)' },
    );
  }).catch(() => {});
  const terminar = () => raiz.classList.remove('sin-trans');
  vt.finished.then(terminar, terminar);
}
