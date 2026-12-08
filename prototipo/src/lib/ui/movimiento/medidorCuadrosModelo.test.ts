import { expect, test } from 'bun:test';
import { resumirCuadros } from './medidorCuadrosModelo';

test('resume intervalos con percentil de rango más cercano y umbral estricto', () => {
  expect(resumirCuadros('Hoy', 82, [31, 20, 16, 15])).toEqual({
    interaccion: 'Hoy', duracionMs: 82, cuadros: 4, p50Ms: 16, p95Ms: 31, cuadrosSobre20Ms: 1,
  });
});

test('un intervalo sin cuadros no informa percentiles', () => {
  expect(resumirCuadros('Barra lateral', 0, [])).toMatchObject({ cuadros: 0, p50Ms: null, p95Ms: null });
});
