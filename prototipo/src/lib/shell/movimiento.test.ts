import { test, expect } from 'bun:test';
import { caida, cuadrosGenio } from './movimiento';

test('la lupa termina fuera del alcance y crece bajo el puntero', () => {
  expect(caida(0)).toBe(1);
  expect(caida(45)).toBe(.5);
  expect(caida(90)).toBe(0);
});

test('el genio conserva la forma del polígono y termina en el hueco', () => {
  const cuadros = cuadrosGenio({ left:100, top:100, right:700, bottom:500, width:600, height:400 } as DOMRect,
    { left:350, top:700, right:390, bottom:740 } as DOMRect);
  expect(cuadros).toHaveLength(17);
  expect(String(cuadros[0].clipPath).match(/px/g)?.length).toBe(52);
  expect(String(cuadros.at(-1)?.clipPath).match(/px/g)?.length).toBe(52);
  expect(cuadros[0].transform).toBe('translate3d(0, 0px, 0)');
  expect(cuadros.at(-1)?.opacity).toBe(0);
});
