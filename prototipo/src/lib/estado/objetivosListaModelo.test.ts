import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import type { ImportacionProyecto } from '$lib/modulos/importacion/importacionModelo';
import type { ConversacionProyecto } from './chats.svelte';
import { conciliarObjetivos, idsObjetivosVinculados, objetivosPorCarpeta } from './objetivosListaModelo';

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

test('una fase actualizada conserva los avisos, la política y las otras fases', () => {
  const inicial = {
    id: 'obj', avisos: ['Primer aviso'], politica: { modo: 'supervisado' },
    tareas: [{ id: 'fase-1', estado: 'verificada' }, { id: 'fase-2', estado: 'en_curso' }],
  } as ObjetivoPersistente;
  const lectura = structuredClone(inicial);
  lectura.tareas[1].motivo = 'Llegó una actualización';
  const [actualizado] = conciliarObjetivos([inicial], [lectura]);
  expect(actualizado.tareas[0]).toBe(inicial.tareas[0]);
  expect(actualizado.tareas[1]).toEqual(lectura.tareas[1]);
  expect(actualizado.avisos).toBe(inicial.avisos);
  expect(actualizado.politica).toBe(inicial.politica);
});

const enCarpeta = (id: string, ...repos: (string | undefined)[]) => ({ id, tareas: repos.map((repo, i) => ({
  id: `fase-${i}`, variantes: [{ agente: 'codex', manifiesto: { project: { repo } } }],
})) }) as unknown as ObjetivoPersistente;

test('un objetivo que ningún chat conoce se enlaza por la carpeta de su proyecto', () => {
  const proyectos = [{ id: 'libros', repo: '/apps/libros/' }, { id: 'politica', repo: '/apps/politica' }, { id: 'sin-carpeta' }];
  const enlaces = objetivosPorCarpeta(proyectos,
    [enCarpeta('a', '/apps/libros', '/apps/libros'), enCarpeta('b', '/apps/politica'), enCarpeta('c', '/apps/libros')], new Set(['c']));
  expect([...enlaces]).toEqual([['libros', ['a']], ['politica', ['b']]]);
});

test('una carpeta dudosa no enlaza el objetivo con ningún proyecto', () => {
  const repetidos = [{ id: 'uno', repo: '/apps/x' }, { id: 'dos', repo: '/apps/x' }, { id: 'tres', repo: '/apps/x' }];
  expect(objetivosPorCarpeta(repetidos, [enCarpeta('a', '/apps/x')], new Set()).size).toBe(0);
  const unico = [{ id: 'uno', repo: '/apps/x' }, { id: 'sin-carpeta', repo: '' }];
  const dudosos = [enCarpeta('b', '/apps/x', '/apps/y'), enCarpeta('c'), enCarpeta('d', undefined), enCarpeta('e', '/apps/x-otra'),
    { id: 'f', tareas: [{ id: 't', variantes: [{ agente: 'codex', manifiesto: null }] }] } as unknown as ObjetivoPersistente];
  expect(objetivosPorCarpeta(unico, dudosos, new Set()).size).toBe(0);
});
