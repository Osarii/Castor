import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { nav, irSeccion, irProyecto, irPestana, retroceder } = await import('./navegacion.svelte');

test('la pestaña conserva el proyecto y Esc vuelve a la lista', () => {
  irProyecto('proyecto-1', 'chat');
  irPestana('fases');
  expect(nav.proyecto).toBe('proyecto-1');
  expect(nav.pestana).toBe('fases');
  retroceder();
  expect(nav.seccion).toBe('proyectos');
  expect(nav.proyecto).toBeNull();
  irSeccion('hoy');
});
