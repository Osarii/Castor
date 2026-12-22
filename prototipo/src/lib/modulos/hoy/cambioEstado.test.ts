import { expect, test } from 'bun:test';
import { DURACION_RECORRIDO, recorrido } from './caminosHoyModelo';
import { cambioLado, DURACION_CAMBIO, esperaCambio, separarViga } from './portadaHoyModelo';

test('al cambiar de estado la viga se separa, cambia de color y encaja', () => {
  const espera = esperaCambio('atencion');
  expect(cambioLado('atencion', 'curso', espera)).toEqual({ fuera: 0, mezcla: 0 });
  const medio = cambioLado('atencion', 'curso', espera + DURACION_CAMBIO / 2);
  expect(medio.fuera).toBeCloseTo(.07);
  expect(medio.mezcla).toBeGreaterThan(.5);
  const final = cambioLado('atencion', 'curso', espera + DURACION_CAMBIO);
  expect(final.fuera).toBeCloseTo(0);
  expect(final.mezcla).toBe(1);
  expect(cambioLado('lista', 'lista', 0)).toEqual({ fuera: 0, mezcla: 1 });
  const [[x, y]] = separarViga([[0, 0]], 4, 0, 1);
  expect(Math.hypot(x, y)).toBeCloseTo(1);
  expect([recorrido(0), recorrido(DURACION_RECORRIDO), recorrido(9e9)]).toEqual([0, 1, 1]);
});
