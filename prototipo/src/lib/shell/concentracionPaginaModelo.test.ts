import { expect, test } from 'bun:test';
import { minutosDeConcentracion } from './concentracionPaginaModelo';

test('suma los minutos de las sesiones completadas', () => {
  expect(minutosDeConcentracion([])).toBe(0);
  expect(minutosDeConcentracion([{ minutos: 20, fin: 1 }, { minutos: 45, fin: 2 }])).toBe(65);
});
