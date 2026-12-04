import { expect, mock, test } from 'bun:test';

mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => false }));
const { curvas, curvaCss, linealCss, puedeAnimar } = await import('./animar');

test('las curvas empiezan en 0, terminan en 1 y las elásticas rebasan', () => {
  for (const c of [curvas.expoOut, curvas.expoInOut, (t: number) => curvas.backOut(t), (t: number) => curvas.elasticOut(t)]) {
    expect(c(0)).toBeCloseTo(0, 3); expect(c(1)).toBeCloseTo(1, 3);
  }
  const muestras = Array.from({ length: 50 }, (_, i) => curvas.elasticOut(i / 49));
  expect(Math.max(...muestras)).toBeGreaterThan(1);
});

test('linear() muestreado', () => {
  const css = linealCss(curvas.expoOut, 10);
  expect(css.startsWith('linear(0,')).toBe(true);
  expect(css.endsWith(',1)')).toBe(true);
});

test('las herramientas conservan el respaldo CSS y detectan soporte sin iniciar animaciones', async () => {
  const fuente = (await Bun.file(new URL('./animar.ts', import.meta.url)).text()).replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
  expect(fuente).not.toMatch(/will-change|boxShadow|filter:|width:\s*`|top:/);
  expect(fuente).not.toMatch(/requestAnimationFrame|\.animate\(/);
  expect(curvaCss('expo.out')).toContain('cubic-bezier');
  expect(puedeAnimar()).toBe(false);
  expect(puedeAnimar({ animate() { throw new Error('No se debe iniciar una animación'); } } as unknown as Element)).toBe(true);
});
