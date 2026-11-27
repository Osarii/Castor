import { expect, test } from 'bun:test';
import { nombreVentana, porcentaje } from './usoIa';

test('solo muestra cuotas válidas y conserva la duración real', () => {
  expect(porcentaje({ usedPercent: 0 })).toBe(0);
  expect(porcentaje({ usedPercent: 85.5 })).toBe(85.5);
  expect(porcentaje({ usedPercent: 101 })).toBeNull();
  expect(porcentaje({ usedPercent: NaN })).toBeNull();
  expect(nombreVentana({ windowDurationMins: 300 })).toBe('5 h');
  expect(nombreVentana({ windowDurationMins: 10080 })).toBe('7 d');
});
