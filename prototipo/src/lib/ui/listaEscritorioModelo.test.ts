import { expect, test } from 'bun:test';
import { siguienteFila } from './listaEscritorioModelo';

test('mueve el foco por las filas y respeta los extremos de la lista', () => {
  expect(siguienteFila('j', 0, 3)).toBe(1);
  expect(siguienteFila('ArrowUp', 0, 3)).toBe(0);
  expect(siguienteFila('End', 0, 3)).toBe(2);
  expect(siguienteFila('Home', 2, 3)).toBe(0);
  expect(siguienteFila('k', 2, 3)).toBe(1);
  expect(siguienteFila('ArrowDown', 2, 3)).toBe(2);
  expect(siguienteFila('Enter', 0, 3)).toBeNull();
  expect(siguienteFila('j', -1, 0)).toBeNull();
});

test('las pestañas horizontales responden también a las flechas laterales', () => {
  expect(siguienteFila('ArrowRight', 0, 3, true)).toBe(1);
  expect(siguienteFila('ArrowLeft', 2, 3, true)).toBe(1);
  expect(siguienteFila('ArrowRight', 2, 3, true)).toBe(2);
  expect(siguienteFila('ArrowRight', 0, 3)).toBeNull();
});
