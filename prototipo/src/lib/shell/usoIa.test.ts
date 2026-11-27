import { expect, test } from 'bun:test';
import { nombreVentana, porcentaje, reinicio } from './usoIa';

test('solo muestra cuotas válidas y conserva la duración real', () => {
  expect(porcentaje({ usedPercent: 0 })).toBe(0);
  expect(porcentaje({ usedPercent: 85.5 })).toBe(85.5);
  expect(porcentaje({ usedPercent: 101 })).toBeNull();
  expect(porcentaje({ usedPercent: NaN })).toBeNull();
  expect(nombreVentana({ windowDurationMins: 300 })).toBe('5 h');
  expect(nombreVentana({ windowDurationMins: 10080 })).toBe('7 d');
});

test('reinicios conocidos y desconocidos', () => {
  expect(reinicio({ resetText: 'Nov 27 at 12:40pm (America/Costa_Rica)' })).toBe('27 nov, 12:40 p. m.');
  expect(reinicio({ resetText: '1970-01-01T00:00:00Z' })).toBeNull();
  expect(reinicio({ resetText: 'otra fecha' })).toBeNull();
});
