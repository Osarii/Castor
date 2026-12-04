import { expect, mock, test } from 'bun:test';

mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => false }));
const { curvas, linealCss } = await import('./animar');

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

test('el módulo solo anima transform y opacity, sin will-change ni bucles por cuadro', async () => {
  const fuente = (await Bun.file(new URL('./animar.ts', import.meta.url)).text()).replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
  expect(fuente).not.toMatch(/will-change|boxShadow|filter:|width:\s*`|top:/);
  expect(fuente).not.toContain('requestAnimationFrame');
});
