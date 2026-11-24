import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { nav, historial, irSeccion, irProyecto, irPestana, retroceder, avanzar } = await import('./navegacion.svelte');

test('Atrás y Adelante restauran la pestaña y el proyecto', () => {
  irSeccion('proyectos');
  irProyecto('proyecto-1', 'chat');
  irPestana('fases');
  retroceder();
  expect(nav.proyecto).toBe('proyecto-1');
  expect(nav.pestana).toBe('chat');
  expect(historial.adelante).toBe(true);
  avanzar();
  expect(nav.pestana).toBe('fases');
  retroceder();
  retroceder();
  expect(nav.proyecto).toBeNull();
  avanzar();
  expect(nav.proyecto).toBe('proyecto-1');
  irSeccion('hoy');
  expect(historial.adelante).toBe(false);
  avanzar();
  expect(nav.seccion).toBe('hoy');
});
