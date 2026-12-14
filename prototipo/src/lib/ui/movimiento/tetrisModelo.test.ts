import { describe, expect, it } from 'bun:test';
import { generarCuadrosTetris, generarCuadrosTetrisProgreso } from './tetrisModelo';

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

  it('llena el tablero proporcionalmente al porcentaje de avance', () => {
    const bajo = generarCuadrosTetrisProgreso(8, 14, 25);
    const alto = generarCuadrosTetrisProgreso(8, 14, 85);
    const ocupadas = (tablero: number[]) => tablero.filter(v => v > 0).length;
    expect(ocupadas(alto[0])).toBeGreaterThan(ocupadas(bajo[0]));
    const lleno = generarCuadrosTetrisProgreso(8, 14, 100);
    expect(ocupadas(lleno[0])).toBe(8 * 14);
  });
});
