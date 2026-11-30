import { expect, test } from 'bun:test';
import { DESCRIPCIONES, nombreGuardado, normalizarModo } from './modelo';

test('solo Completo explícito es Completo; entradas ausentes o desconocidas son Medio', () => {
  for (const valor of [undefined, null, '', 'FULL', 'completo ', {}, 1]) expect(normalizarModo(valor)).toBe('medio');
  for (const modo of ['completo', 'medio', 'estricto'] as const) {
    expect(normalizarModo(modo)).toBe(modo);
    expect(DESCRIPCIONES[modo].length).toBeGreaterThan(20);
  }
});

test('el indicador distingue datos heredados y modos nuevos', () => {
  expect(nombreGuardado(undefined)).toContain('Heredado');
  expect(nombreGuardado('completo')).toBe('Completo');
  expect(nombreGuardado('medio')).toBe('Medio');
  expect(nombreGuardado('estricto')).toBe('Estricto');
  expect(nombreGuardado('desconocido')).toBe('Medio');
});
