import { expect, test } from 'bun:test';
import { responder } from '../server';

test('sirve la página inicial en la ruta raíz', async () => {
  const respuesta = await responder('/');
  expect(respuesta.status).toBe(200);
  expect(await respuesta.text()).toContain('<h1>Mi app</h1>');
});

test('rechaza rutas desconocidas', async () => {
  expect((await responder('/privado')).status).toBe(404);
});

test('expone la disponibilidad del servidor como JSON', async () => {
  const respuesta = responder('/api/salud');
  expect(respuesta.status).toBe(200);
  expect(await respuesta.json()).toEqual({ estado: 'disponible' });
});
