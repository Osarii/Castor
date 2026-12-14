import { describe, expect, it } from 'bun:test';
import {
  CUADROS_BRILLO,
  DURACION_BRILLO_DEFECTO,
  parsearHex,
  pildora,
  pintarBordeBrillo,
} from './bordeBrilloModelo';

describe('bordeBrilloModelo', () => {
  it('parsea colores hex de 3 y 6 dígitos con respaldo seguro', () => {
    expect(parsearHex('#992F3D', [0, 0, 0])).toEqual([153, 47, 61]);
    expect(parsearHex('#A8B64F', [0, 0, 0])).toEqual([168, 182, 79]);
    expect(parsearHex('#fff', [0, 0, 0])).toEqual([255, 255, 255]);
    expect(parsearHex('invalido', [1, 2, 3])).toEqual([1, 2, 3]);
  });

  it('calcula perímetro exacto de píldora y continuidad en los extremos', () => {
    const geom = pildora(180, 40);
    expect(geom.perimetro).toBeCloseTo(2 * 140 + 2 * Math.PI * 20, 4);
    const [x0, y0] = geom.punto(0);
    expect(x0).toBeCloseTo(0, 5);
    expect(y0).toBeCloseTo(-20, 5);
    expect(geom.distanciaEnGrados(360) - geom.distanciaEnGrados(0)).toBeCloseTo(geom.perimetro, 4);
  });

  it('genera conic-gradient válido con duración serena por defecto', () => {
    expect(DURACION_BRILLO_DEFECTO).toBeGreaterThanOrEqual(8);
    const geom = pildora(160, 42);
    const grad = pintarBordeBrillo(geom, 42, 0, [153, 47, 61], [229, 225, 230]);
    expect(grad.startsWith('conic-gradient(')).toBe(true);
    expect(grad.endsWith('360.00deg)')).toBe(true);
    const gradMitad = pintarBordeBrillo(geom, 42, CUADROS_BRILLO / 2, [153, 47, 61], [229, 225, 230]);
    expect(gradMitad).not.toBe(grad);
  });
});
