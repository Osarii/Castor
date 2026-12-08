import { expect, test } from 'bun:test';
import { ventanas, type Lectura } from './modelo';

test('el historial local muestra tokens en cada ventana sin porcentajes ni reinicios', () => {
  const lectura: Lectura = { proveedor: 'claude', cuenta: 'predeterminada', recibidoEn: 0, motivo: null, datos: null,
    usoLocal: { ultimasCincoHoras: 0, ultimosSieteDias: 12 } };
  const filas = ventanas(lectura);
  expect(filas.map(f => f.tokensLocales)).toEqual([0, 12]);
  expect(filas.map(f => [f.usado, f.restante, f.reinicio])).toEqual([[null, null, 'Sin dato'], [null, null, 'Sin dato']]);
  expect(ventanas({ ...lectura, usoLocal: { ultimasCincoHoras: -1, ultimosSieteDias: NaN } }).map(f => f.tokensLocales)).toEqual([null, null]);
});
