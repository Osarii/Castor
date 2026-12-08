import { flushSync } from 'svelte';

export type Tema = 'light' | 'dark';
export type PreferenciaTema = Tema | 'system';
const CLAVE = 'castor-tema';
const consulta = typeof matchMedia === 'function' ? matchMedia('(prefers-color-scheme: dark)') : null;
const sistema = (): Tema => consulta?.matches ? 'dark' : 'light';

function guardado(): PreferenciaTema {
  try {
    const t = localStorage.getItem(CLAVE);
    if (t === 'light' || t === 'dark') return t;
  } catch {}
  return 'system';
}

const inicial = guardado();
export const tema = $state({ preferencia: inicial, actual: inicial === 'system' ? sistema() : inicial });

function aplicar(t: PreferenciaTema) {
  tema.preferencia = t;
  tema.actual = t === 'system' ? sistema() : t;
  document.documentElement.dataset.theme = tema.actual;
  if (typeof getComputedStyle === 'function') {
    const fondo = getComputedStyle(document.documentElement).getPropertyValue('--bg').trim();
    if (fondo) document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]').forEach(meta => { meta.content = fondo; });
  }
}

export function iniciarTema() {
  aplicar(guardado());
  const alCambiar = () => aplicar(tema.preferencia);
  const alGuardar = (evento: StorageEvent) => { if (evento.key === CLAVE) aplicar(guardado()); };
  consulta?.addEventListener('change', alCambiar);
  window.addEventListener('storage', alGuardar);
  return () => { consulta?.removeEventListener('change', alCambiar); window.removeEventListener('storage', alGuardar); };
}

export function elegirTema(t: PreferenciaTema) {
  aplicar(t);
  flushSync();
  try { localStorage.setItem(CLAVE, t); } catch {}
}

export function cambiarTema() {
  elegirTema(tema.actual === 'dark' ? 'light' : 'dark');
}
