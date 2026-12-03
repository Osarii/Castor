import { expect, test } from 'bun:test';
import { ALTO_FILA, formatoDuracion, marcasTiempo, ordenarFilas, pintarFila, ventanaTraza } from './trazaTiempo';
import type { SpanTraza } from '$lib/modulos/persistente/trazaModelo';

test('las marcas sirven para milisegundos, segundos, minutos y horas', () => {
  expect(marcasTiempo(0)).toEqual([]);
  expect(marcasTiempo(120)).toEqual([50, 100]);
  expect(marcasTiempo(10_400)).toEqual([2000, 4000, 6000, 8000, 10_000]);
  expect(marcasTiempo(600_000)).toEqual([120_000, 240_000, 360_000, 480_000]);
  expect(marcasTiempo(14_400_000)).toEqual([3_600_000, 7_200_000, 10_800_000]);
  expect(marcasTiempo(600_000, 2)).toEqual([300_000]);
  expect(marcasTiempo(10_400, 1)).toEqual([]);
  expect(formatoDuracion(3_601_000)).toBe('1:00:01 h');
  expect(formatoDuracion(6450, true)).toBe('6.45 s');
});

test('el cursor determina progreso, resultado y estado de cada fila, incluido el fallo en rojo', () => {
  const fallo: SpanTraza = { id: '1', kind: 'tool', label: 'Ejecutó pruebas', start: 100, end: 1088,
    status: 'error', detail: 'código 1' };
  expect(pintarFila(fallo, 99, false)).toMatchObject({ estado: 'queued', progreso: 0, resultado: '' });
  expect(pintarFila(fallo, 594, false)).toMatchObject({ estado: 'running', progreso: .5, duracion: '494 ms' });
  expect(pintarFila(fallo, 1088, true)).toMatchObject({ estado: 'error', duracion: '988 ms', resultado: 'código 1' });
  expect(pintarFila({ ...fallo, status: 'running' }, 1088, true).estado).toBe('running');
  expect(pintarFila({ ...fallo, status: 'queued' }, 1088, true).estado).toBe('queued');
  expect(pintarFila({ ...fallo, status: 'cached' }, 1088, true).estado).toBe('cached');
});

test('la ventana mantiene menos de 30 filas y conserva la altura total con 500 spans', () => {
  for (const scroll of [0, 3417, 500 * ALTO_FILA - 380]) {
    const v = ventanaTraza(500, scroll, 380);
    expect(v.desde).toBeLessThanOrEqual(Math.floor(scroll / ALTO_FILA));
    expect(v.hasta).toBeGreaterThanOrEqual(Math.ceil((scroll + 380) / ALTO_FILA));
    expect(v.hasta - v.desde).toBeLessThan(30);
    expect(v.arriba + v.abajo + (v.hasta - v.desde) * ALTO_FILA).toBe(500 * ALTO_FILA);
  }
});

test('las filas anidadas conservan la identidad del span', () => {
  const raiz: SpanTraza = { id: '1', start: 0, end: 10, kind: 'agent', label: 'Supervisor', status: 'ok' };
  const hija: SpanTraza = { ...raiz, id: '2', parentId: raiz.id };
  const nieta: SpanTraza = { ...hija, id: '3', parentId: hija.id };
  const filas = ordenarFilas([raiz, hija, { ...raiz, id: '4' }, nieta]);
  expect(filas.map(f => [f.span.id, f.nivel])).toEqual([['1', 0], ['2', 1], ['3', 2], ['4', 0]]);
  expect(filas[2].span).toBe(nieta);
});
