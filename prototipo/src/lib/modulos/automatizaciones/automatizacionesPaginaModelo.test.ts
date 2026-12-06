import { expect, test } from 'bun:test';
import { totalEjecuciones } from './automatizacionesPaginaModelo';

test('suma el historial registrado en todas las programaciones', () => {
  expect(totalEjecuciones([])).toBe(0);
  expect(totalEjecuciones([{ historial: [1, 2] }, { historial: [] }, { historial: [3] }])).toBe(3);
});
