import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { conciliarObjetivos } from './objetivosListaModelo';

test('conserva la referencia de objetivos estables incluso al cambiar el orden o eliminar otro', () => {
  const a = { id: 'a', titulo: 'A' } as ObjetivoPersistente;
  const b = { id: 'b', titulo: 'B' } as ObjetivoPersistente;
  const actuales = [a, b];
  expect(conciliarObjetivos(actuales, [{ ...a }, { ...b }])).toBe(actuales);
  const nuevos = conciliarObjetivos(actuales, [{ ...b, titulo: 'Cambio' }, { ...a }]);
  expect(nuevos[1]).toBe(a);
  expect(nuevos[0]).not.toBe(b);
  expect(conciliarObjetivos(actuales, [{ ...b }])[0]).toBe(b);
});
