import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { ImportacionProyecto } from '$lib/modulos/importacion/importacionModelo';
import type { ConversacionProyecto } from './chats.svelte';
import { conciliarObjetivos, idsObjetivosVinculados } from './objetivosListaModelo';

test('el plan importado y aceptado se lista aunque todavía no exista un chat', () => {
  const importacion = { id: 'plan-importado', estado: 'aceptado' } as ImportacionProyecto;
  expect(idsObjetivosVinculados(undefined, importacion)).toEqual(['plan-importado']);
  expect(idsObjetivosVinculados(undefined, { ...importacion, estado: 'listo' })).toEqual([]);
  const chat = { objetivoActivoId: 'plan-importado', mensajes: [{ objetivoId: 'otro' }] } as ConversacionProyecto;
  expect(idsObjetivosVinculados(chat, importacion)).toEqual(['plan-importado', 'otro']);
});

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
