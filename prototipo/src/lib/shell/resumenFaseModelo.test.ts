import { expect, test } from 'bun:test';
import { contarCriterios, resumirObjetivo } from './resumenFaseModelo';

test('resume un objetivo largo sin cortar palabras', () => {
  const resumen = resumirObjetivo('palabra '.repeat(60))!;
  expect(resumen.length).toBeLessThanOrEqual(141);
  expect(resumen.endsWith('palabra…')).toBe(true);
  expect(resumirObjetivo('Corto')).toBe('Corto');
  expect(resumirObjetivo('')).toBeUndefined();
});

test('cuenta los criterios en lugar de listarlos', () => {
  expect(contarCriterios(['a'])).toBe('1 criterio · detalle en Fases');
  expect(contarCriterios(['a', 'b'])).toBe('2 criterios · detalle en Fases');
  expect(contarCriterios([])).toBeUndefined();
});
