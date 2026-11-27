import { test, expect } from 'bun:test';
import { caida, cuadrosVentana } from './movimiento';

test('la lupa termina fuera del alcance y crece bajo el puntero', () => {
  expect(caida(0)).toBe(1);
  expect(caida(45)).toBe(.5);
  expect(caida(90)).toBe(0);
});

test('la ventana maximizada vuela desde su centro al botón, sin recorte', () => {
  const cuadros = cuadrosVentana(
    { left:120, top:80, width:800, height:600 } as DOMRect,
    { left:450, top:710, width:40, height:36 } as DOMRect,
    { left:300, right:700 } as DOMRect,
  );
  expect(cuadros[0].transform).toBe('translate3d(0, 0, 0) scale(1)');
  expect(cuadros[1].opacity).toBe(.9);
  expect(cuadros[2].transform).toBe('translate3d(-50px, 348px, 0) scale(0.05)');
  expect(cuadros[2].opacity).toBe(0);
  expect(cuadros[2].clipPath).toBeUndefined();
});

test('si el botón quedó oculto por scroll, el vuelo acaba en el borde visible de la barra', () => {
  const cuadros = cuadrosVentana(
    { left:200, top:100, width:400, height:300 } as DOMRect,
    { left:900, top:600, width:40, height:36 } as DOMRect,
    { left:300, right:700 } as DOMRect,
  );
  expect(cuadros[2].transform).toBe('translate3d(300px, 368px, 0) scale(0.1)');
});
