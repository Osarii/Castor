import { expect, test } from 'bun:test';
import { agrupar, costoEstimado, sumar, type FilaConsumo } from './consumo';

test('ausencias no se convierten en cero ni en costo total', () => {
  const recibos = [{ agent: 'codex', role: 'implementer', uso: { entrada: 100 } }, { agent: 'codex', role: 'auditor', uso: null }];
  expect(sumar(recibos).valores.entrada).toBe(100);
  expect(sumar(recibos).faltantes.entrada).toBe(1);
  expect(sumar(recibos).valores.salida).toBeUndefined();
  expect(costoEstimado(recibos, { codex: { entrada: 2 } })).toEqual({ valor: 0.0002, parcial: true, disponible: true });
  const filas = [{ run_id: '1', objetivo_id: null, objetivo_titulo: null, fase: null, fecha: null, en_curso: false, recibos }] as FilaConsumo[];
  expect(agrupar(filas, 'proveedor')).toHaveLength(1);
  expect(sumar(agrupar([{ ...filas[0], invocaciones: 3 }], 'corrida')[0].recibos).faltantes.entrada).toBe(2);
});
