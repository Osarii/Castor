import { expect, test } from 'bun:test';
import { abreviarTokens, agrupar, costoEstimado, sumar, tarifaModelo, type FilaConsumo } from './consumo';

test('abrevia tokens sin ocultar el valor exacto de origen', () => {
  expect(abreviarTokens(999)).toBe('999');
  expect(abreviarTokens(184_000)).toBe('184 mil');
  expect(abreviarTokens(1_200_000)).toBe('1,2 M');
});

test('ausencias no se convierten en cero ni en costo total', () => {
  const recibos = [{ agent: 'codex', role: 'implementer', modelo: 'gpt-6.2-sol', uso: { entrada: 100 } }, { agent: 'codex', role: 'auditor', uso: null }];
  expect(sumar(recibos).valores.entrada).toBe(100);
  expect(sumar(recibos).faltantes.entrada).toBe(1);
  expect(sumar(recibos).valores.salida).toBeUndefined();
  expect(costoEstimado(recibos)).toEqual({ valor: 0.0002, parcial: true, disponible: true });
  expect(costoEstimado([{ ...recibos[0], modelo: 'modelo-desconocido' }]).disponible).toBe(false);
  expect(tarifaModelo('claude-sonnet-4-5-20250929')?.entrada).toBe(3);
  expect(tarifaModelo('gemini-4-argon', Date.parse('2026-12-01'))?.entrada).toBe(4);
  expect(tarifaModelo('gemini-4-argon')).toBeNull();
  expect(tarifaModelo('claude-haiku-5-5', null, { entrada: 100_001, cache_lectura: 0, cache_escritura: 0 })?.entrada).toBe(.50);
  const filas = [{ run_id: '1', objetivo_id: null, objetivo_titulo: null, fase: null, fecha: null, en_curso: false, recibos }] as FilaConsumo[];
  expect(agrupar(filas, 'proveedor')).toHaveLength(1);
  expect(sumar(agrupar([{ ...filas[0], invocaciones: 3 }], 'corrida')[0].recibos).faltantes.entrada).toBe(2);
});
