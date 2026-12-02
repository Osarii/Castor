import { expect, test } from 'bun:test';

const fuente = await Bun.file(new URL('./tema.svelte.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader: 'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export ', ''),
);

const transicion = await Bun.file(new URL('../ui/transicion.ts', import.meta.url)).text();
const codigoTransicion = new Bun.Transpiler({ loader: 'ts' }).transformSync(
  transicion.replace(/^import .*$/gm, '').replaceAll('export ', ''),
);
const tiempo = new Function('movimientoReducido', `${codigoTransicion}; return tiempoMovimiento;`);

test('el tema usa solo opacidad y conserva persistencia, atajos y movimiento reducido', async () => {
  for (const reducido of [false, true]) for (const boton of [false, true]) for (const token of ['200ms', '.2s', '']) {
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
    const crear = new Function('document', 'localStorage', '$state', 'flushSync', 'movimientoReducido', 'getComputedStyle', 'tiempoMovimiento', `${codigo}; return cambiarTema;`);
    const cambiar = crear(document, { getItem: () => 'dark', setItem: (_: string, t: unknown) => guardado = t }, (v: unknown) => v, () => {}, () => reducido, () => ({ getPropertyValue: (n: string) => n === '--t-medio' ? token : '' }), tiempo(() => reducido));
    cambiar(boton ? {} : undefined);
    await Promise.resolve();
    expect([raiz.dataset.theme, guardado, meta.content]).toEqual(['light', 'light', '#f5f5f6']);
    expect(capturas).toBe(!reducido && boton ? 1 : 0);
    expect(animaciones).toEqual(!reducido && boton ? [[{ opacity: [0, 1] }, { duration: token ? 200 : 0, easing: 'ease-out', pseudoElement: '::view-transition-new(root)' }]] : []);
    expect(clases.size).toBe(0);
  }
});

test('sin-trans suprime transiciones y animaciones en elementos y pseudoelementos', async () => {
  const css = await Bun.file(new URL('../ui/base.css', import.meta.url)).text();
  const regla = css.match(/:root\.sin-trans[^{}]*\{([^}]+)\}/);
  expect(regla).not.toBeNull();
  for (const selector of [':root.sin-trans', ':root.sin-trans *', ':root.sin-trans *::before', ':root.sin-trans *::after']) {
    expect(regla![0]).toContain(selector);
  }
  expect(regla![1]).toContain('transition: none !important');
  expect(regla![1]).toContain('animation: none !important');
});
