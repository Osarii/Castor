import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { tareasUI, abrirPestanaTarea, cerrarPestanaTarea } = await import('./tareas.svelte');

test('abre sin duplicar y al cerrar selecciona el vecino anterior (o siguiente primero)', () => {
  tareasUI.abiertas = [];
  abrirPestanaTarea('a'); abrirPestanaTarea('b'); abrirPestanaTarea('b'); abrirPestanaTarea('c');
  expect(tareasUI.abiertas).toEqual(['a', 'b', 'c']);
  expect(cerrarPestanaTarea('b')).toBe('c');
  expect(cerrarPestanaTarea('a')).toBe('c');
  expect(cerrarPestanaTarea('c')).toBeNull();
});
