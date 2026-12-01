import { expect, test } from 'bun:test';

const fuente = await Bun.file(new URL('./tema.svelte.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader: 'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export ', ''),
);

test('el tema usa solo opacidad y conserva persistencia, atajos y movimiento reducido', async () => {
  for (const reducido of [false, true]) for (const boton of [false, true]) {
    const animaciones: unknown[][] = [], clases = new Set<string>();
    let guardado: unknown, capturas = 0;
    const raiz = {
      dataset: { theme: 'dark' },
      classList: { add: (s: string) => clases.add(s), remove: (s: string) => clases.delete(s) },
      animate: (...args: unknown[]) => animaciones.push(args),
    };
    const meta = { content: '' };
    const document = {
      documentElement: raiz, querySelectorAll: () => [meta],
      startViewTransition: (aplicar: () => void) => {
        capturas++; aplicar();
        return { ready: Promise.resolve(), finished: Promise.resolve() };
      },
    };
    const crear = new Function('document', 'localStorage', '$state', 'flushSync', 'movimientoReducido', 'getComputedStyle', `${codigo}; return cambiarTema;`);
    const cambiar = crear(document, { getItem: () => 'dark', setItem: (_: string, t: unknown) => guardado = t }, (v: unknown) => v, () => {}, () => reducido, () => ({ getPropertyValue: (n: string) => n === '--t-medio' ? '200ms' : 'cubic-bezier(.333333, 1, .666667, 1)' }));
    cambiar(boton ? {} : undefined);
    await Promise.resolve();
    expect([raiz.dataset.theme, guardado, meta.content]).toEqual(['light', 'light', '#f5f5f6']);
    expect(capturas).toBe(!reducido && boton ? 1 : 0);
    expect(animaciones).toEqual(!reducido && boton ? [[{ opacity: [0, 1] }, { duration: 200, easing: 'cubic-bezier(.333333, 1, .666667, 1)', pseudoElement: '::view-transition-new(root)' }]] : []);
    expect(clases.size).toBe(0);
  }
});
