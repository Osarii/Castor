import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { crearNavegacion } = await import('./navegacion.svelte');

test('abre Automatizaciones con el filtro del proyecto y lo restaura al navegar', () => {
  const n = crearNavegacion();
  n.irProyecto('facturas');
  n.irSeccion('automatizaciones', 'facturas');
  expect(n.nav.seccion).toBe('automatizaciones');
  expect(n.nav.proyecto).toBeNull();
  expect(n.nav.automatizaciones).toEqual({ proyecto: 'facturas', filtrar: true });
  n.retroceder();
  expect(n.nav.proyecto).toBe('facturas');
  n.avanzar();
  expect(n.nav.automatizaciones).toEqual({ proyecto: 'facturas', filtrar: true });
});

test('usa el proyecto abierto para el borrador sin aplicar un filtro al entrar desde la barra', () => {
  const n = crearNavegacion();
  n.irProyecto('facturas');
  n.irSeccion('automatizaciones');
  expect(n.nav.automatizaciones).toEqual({ proyecto: 'facturas', filtrar: false });
  n.irSeccion('hoy');
  n.irSeccion('automatizaciones');
  expect(n.nav.automatizaciones).toBeNull();
});
