import { vi } from 'vitest';

/**
 * Simula globalThis.fetch para pruebas de componentes y servicios.
 *
 * @param {Record<string, { status?: number, body?: any } | Promise<any> | Function>} rutas
 *   Mapa de rutas esperadas con método y ruta, por ejemplo:
 *   {
 *     'GET /api/health': { status: 200, body: { ok: true } },
 *     'POST /api/productos': { status: 201, body: '{ "id": 10 }' }
 *   }
 * @returns {Function & { restore: Function, llamadas: Array<{ url: string, path: string, method: string, init: any, clave: string }>, fn: any }}
 *   Función de restauración que también expone `llamadas` y el espía `fn`.
 */
export function mockFetch(rutas = {}) {
  const originalFetch = globalThis.fetch;
  const llamadas = [];

  const fn = vi.fn(async (input, init = {}) => {
    const rawUrl = typeof input === 'string' ? input : (input?.url || String(input));
    const method = (init?.method || (typeof input === 'object' && input?.method) || 'GET').toUpperCase();

    let path = rawUrl;
    try {
      if (rawUrl.startsWith('http://') || rawUrl.startsWith('https://')) {
        path = new URL(rawUrl).pathname;
      }
    } catch {
      // Ignorar error de parseo de URL
    }

    const claveDirecta = `${method} ${rawUrl}`;
    const clavePath = `${method} ${path}`;

    const llamada = {
      url: rawUrl,
      path,
      method,
      init,
      clave: claveDirecta,
    };
    llamadas.push(llamada);

    const config = rutas[claveDirecta] ?? rutas[clavePath];
    if (!config) {
      return {
        ok: false,
        status: 404,
        statusText: 'Not Found',
        json: async () => ({ error: `Ruta no declarada en mockFetch: ${claveDirecta}` }),
        text: async () => JSON.stringify({ error: `Ruta no declarada en mockFetch: ${claveDirecta}` }),
      };
    }

    // Permitir respuestas síncronas, asíncronas o funciones
    const resConfig = typeof config === 'function' ? await config(llamada) : await config;

    const status = resConfig?.status ?? 200;
    const ok = status >= 200 && status < 300;
    const body = resConfig?.body !== undefined ? resConfig.body : {};
    const resolvedBody = typeof body === 'function' ? await body() : await body;

    return {
      ok,
      status,
      statusText: ok ? 'OK' : 'Error',
      json: async () => {
        if (typeof resolvedBody === 'string') {
          return JSON.parse(resolvedBody);
        }
        return resolvedBody;
      },
      text: async () => (typeof resolvedBody === 'string' ? resolvedBody : JSON.stringify(resolvedBody)),
    };
  });

  globalThis.fetch = fn;

  const restore = () => {
    globalThis.fetch = originalFetch;
  };
  restore.restore = restore;
  restore.llamadas = llamadas;
  restore.fn = fn;

  return restore;
}
