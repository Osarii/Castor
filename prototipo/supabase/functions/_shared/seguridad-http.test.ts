import { expect, test } from 'bun:test';
import { protegerPost, responderJson } from './seguridad-http';

const url = 'https://api.example/functions/v1/prueba';
const origen = 'https://quimera.example';

test('autoriza el preflight solo para el origen, método y cabeceras previstos', async () => {
  const manejar = protegerPost(origen, () => {
    throw new Error('Un preflight no debe ejecutar el handler');
  });
  const enviar = (origin: string, metodo = 'POST', cabeceras = 'Authorization, Content-Type') =>
    manejar(new Request(url, {
      method: 'OPTIONS',
      headers: {
        Origin: origin,
        'Access-Control-Request-Method': metodo,
        'Access-Control-Request-Headers': cabeceras,
      },
    }));

  const permitido = await enviar(origen);
  expect(permitido.status).toBe(204);
  expect(permitido.headers.get('Access-Control-Allow-Origin')).toBe(origen);
  expect(permitido.headers.get('Access-Control-Allow-Methods')).toBe('POST');
  expect(permitido.headers.get('Access-Control-Allow-Headers')).toBe(
    'authorization, x-client-info, apikey, content-type',
  );
  expect(permitido.headers.get('Vary')).toContain('Origin');

  const denegado = await enviar('https://otro.example');
  expect(denegado.status).toBe(403);
  expect(denegado.headers.has('Access-Control-Allow-Origin')).toBe(false);
  expect((await enviar(origen, 'GET')).status).toBe(403);
  expect((await enviar(origen, 'POST', 'x-ajena')).status).toBe(403);
});

test('conserva el cuerpo y la variación de la respuesta y prohíbe almacenarla', async () => {
  const original = new Response('{"estado":"creado"}', {
    status: 201,
    headers: { Vary: 'Accept-Encoding, origin', 'Content-Type': 'application/json' },
  });
  const manejar = protegerPost(origen, () => original);
  const respuesta = await manejar(new Request(url, {
    method: 'POST',
    headers: { Origin: origen, 'Content-Type': 'application/json' },
  }));

  expect(respuesta.status).toBe(201);
  expect(await respuesta.json()).toEqual({ estado: 'creado' });
  expect(respuesta.headers.get('Access-Control-Allow-Origin')).toBe(origen);
  expect(respuesta.headers.get('Cache-Control')).toBe('no-store');
  expect(respuesta.headers.get('Vary')).toBe(
    'Accept-Encoding, origin, Access-Control-Request-Method, Access-Control-Request-Headers',
  );
  expect(original.headers.has('Cache-Control')).toBe(false);
});

test('un método no permitido devuelve 405 sin ejecutar el endpoint', async () => {
  const manejar = protegerPost(origen, () => {
    throw new Error('El método no debe ejecutar el endpoint');
  });
  const respuesta = await manejar(new Request(url, { headers: { Origin: origen } }));
  expect(respuesta.status).toBe(405);
  expect(respuesta.headers.get('Allow')).toBe('POST, OPTIONS');
  expect(respuesta.headers.get('Access-Control-Allow-Origin')).toBe(origen);
});

test('rechaza un origen ajeno y formularios antes de producir efectos', async () => {
  let llamadas = 0;
  const manejar = protegerPost(origen, () => {
    llamadas++;
    return responderJson(400, { error: 'Datos inválidos' });
  });
  const enviar = (headers: HeadersInit) => manejar(new Request(url, { method: 'POST', headers }));
  expect((await enviar({ Origin: 'https://otro.example', 'Content-Type': 'application/json' })).status).toBe(403);
  expect((await enviar({ Origin: origen, 'Content-Type': 'application/x-www-form-urlencoded' })).status).toBe(415);
  expect(llamadas).toBe(0);

  const autorizado = await enviar({ Origin: origen, 'Content-Type': 'application/json; charset=UTF-8' });
  expect(autorizado.status).toBe(400);
  expect(autorizado.headers.get('Access-Control-Allow-Origin')).toBe(origen);
  const nativo = await enviar({ 'Content-Type': 'application/json' });
  expect(nativo.status).toBe(400);
  expect(nativo.headers.has('Access-Control-Allow-Origin')).toBe(false);
  expect(llamadas).toBe(2);
});

test('sin orígenes configurados o con comodín no se concede acceso web', async () => {
  for (const lista of [undefined, '*', 'null']) {
    const manejar = protegerPost(lista, () => new Response(null, { status: 204 }));
    for (const origin of [origen, '*', 'null']) {
      const respuesta = await manejar(new Request(url, {
        method: 'POST',
        headers: { Origin: origin, 'Content-Type': 'application/json' },
      }));
      expect(respuesta.status).toBe(403);
      expect(respuesta.headers.has('Access-Control-Allow-Origin')).toBe(false);
    }
  }
});
