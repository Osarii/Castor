import { expect, test } from 'bun:test';
import { editarTope } from './costosApiModelo';

test('aplica, quita y valida el tope de un proyecto', () => {
  const anterior = { p: 2, otro: 5 };
  expect(editarTope(anterior, 'p', '0.05')).toEqual({ p: 0.05, otro: 5 });
  expect(editarTope(anterior, 'p', '')).toEqual({ otro: 5 });
  expect(anterior.p).toBe(2);
  expect(() => editarTope(anterior, 'p', '0')).toThrow();
  expect(() => editarTope(anterior, 'p', 'Infinity')).toThrow();
});
