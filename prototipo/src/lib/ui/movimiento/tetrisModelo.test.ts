import { describe, expect, it } from 'bun:test';
import { generarCuadrosTetris } from './tetrisModelo';

describe('tetrisModelo', () => {
  it('genera una partida completa con dimensiones acotadas y valores válidos', () => {
    const cuadros = generarCuadrosTetris(8, 12);
    expect(cuadros.length).toBeGreaterThan(20);
    expect(cuadros[0].length).toBe(8 * 12);
    for (const celda of cuadros[Math.floor(cuadros.length / 2)]) {
      expect(celda).toBeGreaterThanOrEqual(0);
      expect(celda).toBeLessThanOrEqual(9);
    }
    expect(cuadros.at(-1)?.every(v => v === 0)).toBe(true);
  });
});
