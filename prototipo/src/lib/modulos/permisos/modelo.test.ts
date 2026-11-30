import { expect, test } from 'bun:test';
import { CONFIRMACION_COMPLETO, DESCRIPCIONES, LIMITACION_MOTOR, nombreGuardado, normalizarModo } from './modelo';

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

test('los avisos explican la excepción de Claude con sesión en el llavero', () => {
  for (const texto of [CONFIRMACION_COMPLETO, LIMITACION_MOTOR]) {
    expect(texto).toContain('sesión por archivo');
    expect(texto).toContain('Con sesión en el llavero, Claude trabaja con las reglas de siempre y sin el bloqueo privado');
  }
});
