import { expect, test } from 'bun:test';
import { cubicOut } from 'svelte/easing';

const fuente = await Bun.file(new URL('./transicion.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader:'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export function', 'function'),
);
const crear = new Function('getComputedStyle', 'movimientoReducido', 'cubicOut', 'fondo = false', `${codigo}; return suave({ matches: () => fondo });`);
test('la transición conserva el centrado del diálogo y usa solo opacidad y transformación', () => {
  let lecturas = 0;
  const matriz = 'matrix(1, 0, 0, 1, -320, -200)';
  const transicion = crear(() => { lecturas++; return { transform:matriz, getPropertyValue: () => '200ms' }; }, () => false, cubicOut);
  expect(transicion.duration).toBe(200);
  expect(transicion.easing(.5)).toBe(.875);
  for (const t of [0, .5, 1]) {
    expect(transicion.css(t)).toContain(`transform:${matriz} `);
    expect(transicion.css(t).split(';').map((s: string) => s.split(':')[0])).toEqual(['opacity', 'transform']);
  }
  expect(lecturas).toBe(1);
});

test('el movimiento reducido suprime la transición y un elemento sin transformación no agrega una matriz', () => {
  const transicion = crear(() => ({ transform:'none', getPropertyValue: () => '200ms' }), () => true, cubicOut);
  expect(transicion.duration).toBe(0);
  expect(transicion.css(1)).toBe('opacity:1;transform: translateY(0px) scale(1)');
});

test('el fondo de un diálogo se desvanece sin mover sus bordes', () => {
  const transicion = crear(() => ({ transform:'none', getPropertyValue: () => '200ms' }), () => false, cubicOut, true);
  expect(transicion.css(.5)).toBe('opacity:0.5');
});
