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

test('Ajustes se abre sin proyecto ni tarea y permite volver a la tarea', async () => {
  const { irTarea } = await import('./navegacion.svelte');
  irTarea('proyecto-1', 'tarea-1', 'fases');
  irSeccion('ajustes');
  expect(nav.seccion).toBe('ajustes');
  expect(nav.proyecto).toBeNull();
  expect(nav.tarea).toBeNull();
  retroceder();
  expect(nav.tarea).toBe('tarea-1');
  expect(nav.pestana).toBe('fases');
});
