import { expect, test } from 'bun:test';
import { agrupar, type FilaConsumo } from './consumo';

const fila: FilaConsumo = {
  run_id: 'misión', objetivo_id: null, objetivo_titulo: null, fase: null,
  fecha: null, en_curso: false, invocaciones: 4,
  recibos: [{ agent: 'codex', role: 'implementador', uso: { entrada: 12 } }],
  proveedores_sin_recibo: { claude: 1, agy: 1 },
};

test('atribuye llamadas sin recibo y conserva los tokens y la llamada sin proveedor', () => {
  expect(agrupar([fila], 'proveedor').map(g => [g.clave, g.recibos])).toEqual([
    ['codex', fila.recibos],
    ['claude', [{ agent: 'claude', role: '', uso: null }]],
    ['agy', [{ agent: 'agy', role: '', uso: null }]],
    ['sin proveedor', [{ agent: '', role: '', uso: null }]],
  ]);
});

test('un intento sin llamadas confirmadas y una corrida activa no suman llamadas sin recibo', () => {
  expect(agrupar([{ ...fila, recibos: [], invocaciones: 0 }], 'proveedor')).toEqual([]);
  expect(agrupar([{ ...fila, en_curso: true }], 'proveedor').map(g => g.clave)).toEqual(['codex']);
});
