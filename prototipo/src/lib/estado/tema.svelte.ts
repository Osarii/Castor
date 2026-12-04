import { flushSync } from 'svelte';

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

export function cambiarTema() {
  aplicar(tema.actual === 'dark' ? 'light' : 'dark');
}
