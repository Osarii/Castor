import { expect, test } from 'bun:test';
import { responder } from '../server';

test('sirve la página inicial', async () => {
  const respuesta = await responder('/index.html');
  expect(respuesta.status).toBe(200);
  expect(await respuesta.text()).toContain('<h1>Mi app web</h1>');
});

test('devuelve 404 para una ruta desconocida', async () => {
  expect((await responder('/desconocido')).status).toBe(404);
});
