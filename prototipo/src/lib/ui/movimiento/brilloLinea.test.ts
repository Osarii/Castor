import { expect, test } from 'bun:test';
import {
  cuadrosBrilloLinea,
  debeAnimarBrilloLinea,
  DURACION_BRILLO_LINEA,
  normalizarBrilloLinea,
} from './brilloLineaModelo';

test('brilloLinea solo genera fotogramas de transform y opacity con extremos en opacidad cero', () => {
  const cuadros = cuadrosBrilloLinea(16);
  expect(cuadros).toHaveLength(17);
  expect(cuadros[0].opacity).toBe(0);
  expect(cuadros.at(-1)?.opacity).toBe(0);
  expect(cuadros[8].opacity).toBeGreaterThan(0.5);
  for (const cuadro of cuadros) {
    expect(Object.keys(cuadro).sort()).toEqual(['offset', 'opacity', 'transform']);
    expect(cuadro.transform).toMatch(/^translateX\(-?\d+\.\d%\)$/);
  }
});

test('brilloLinea normaliza duración y solo anima cuando está activo, permitido y visible', () => {
  expect(normalizarBrilloLinea()).toEqual({ activo: true, segundos: DURACION_BRILLO_LINEA });
  expect(normalizarBrilloLinea({ activo: false, segundos: -2 })).toEqual({
    activo: false,
    segundos: DURACION_BRILLO_LINEA,
  });
  expect(debeAnimarBrilloLinea(true, true, false)).toBe(true);
  expect(debeAnimarBrilloLinea(false, true, false)).toBe(false);
  expect(debeAnimarBrilloLinea(true, false, false)).toBe(false);
  expect(debeAnimarBrilloLinea(true, true, true)).toBe(false);
});
