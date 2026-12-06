import { expect, test } from 'bun:test';
import { consumoDelDia, diasRegistrados, llamadasProveedor, resumirConsumo } from './consumoVistaModelo';
import type { FilaConsumo } from '$lib/servicios/consumo';

const fila: FilaConsumo = {
  run_id: '1', objetivo_id: null, objetivo_titulo: null, fase: null, fecha: null, en_curso: false,
  invocaciones: 3,
  recibos: [
    { agent: 'antigravity', role: 'supervisor', fecha_ms: 1, uso: { entrada: 23 } },
    { agent: 'agy', role: 'supervisor', fecha_ms: 2 },
  ],
};

test('conserva el denominador real y agrupa Gravity con sus alias', () => {
  const resumen = resumirConsumo([fila], {});
  expect(resumen.llamadas).toBe(3);
  expect(resumen.proveedores).toBe(1);
  expect(resumen.tokens).toBe(23);
  expect(resumen.conTokens).toBe(1);
  expect(resumen.agentes.map(g => [g.clave, g.total.invocaciones])).toEqual([['agy', 2], ['sin proveedor', 1]]);
  expect(llamadasProveedor([fila], 'agy', {}).map(c => c.recibo.fecha_ms)).toEqual([2, 1]);
  expect(llamadasProveedor([fila], 'sin proveedor', {})).toEqual([]);
});

test('restringe el día a los recibos fechados y deja las llamadas sin fecha en el historial completo', () => {
  const filas = [{
    ...fila,
    recibos: [...fila.recibos, { agent: 'codex', role: 'auditor', fecha_ms: 86_400_002 }, { agent: 'agy', role: 'auditor' }],
    invocaciones: 6,
  }];
  const dias = diasRegistrados(filas);
  expect(dias).toHaveLength(2);
  expect(resumirConsumo(consumoDelDia(filas, dias[0]), {}).llamadas).toBe(1);
  expect(resumirConsumo(consumoDelDia(filas, dias[1]), {}).llamadas).toBe(2);
  expect(resumirConsumo(consumoDelDia(filas, ''), {}).llamadas).toBe(6);
});
