import { expect, test } from 'bun:test';
import { contarAvisosResueltos, contarEquiposEnLinea } from './trabajosPaginaModelo';

test('cuenta los avisos resueltos y los equipos que están en línea', () => {
  expect(contarAvisosResueltos([])).toBe(0);
  expect(contarAvisosResueltos([{ resuelto: true }, { resuelto: false }])).toBe(1);
  expect(contarEquiposEnLinea([])).toBe(0);
  expect(contarEquiposEnLinea([{ enLinea: false }, { enLinea: true }])).toBe(1);
});
