import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { comprobarProveedorGithub, errorGithub } from './githubEscritorio';

const fetchOriginal = globalThis.fetch;
const urlOriginal = process.env.VITE_SUPABASE_URL;
beforeEach(() => { process.env.VITE_SUPABASE_URL = 'https://supabase.example/base///'; });
afterEach(() => { globalThis.fetch = fetchOriginal;
  if (urlOriginal === undefined) delete process.env.VITE_SUPABASE_URL;
  else process.env.VITE_SUPABASE_URL = urlOriginal; });

describe('configuración de GitHub sin servicios reales', () => {
  test('detecta proveedor desactivado antes de abrir el navegador', async () => {
    globalThis.fetch = (async () => Response.json({ external: { github: false } })) as unknown as typeof fetch;
    await expect(comprobarProveedorGithub(new AbortController().signal)).rejects.toThrow('no está activado');
  });
  test('acepta proveedor activo', async () => {
    globalThis.fetch = (async () => Response.json({ external: { github: true } })) as unknown as typeof fetch;
    await comprobarProveedorGithub(new AbortController().signal);
  });
  test('red y configuración inválida no exponen la respuesta remota', async () => {
    for (const respuesta of [new Response('secreto-remoto', { status: 500 }), Response.json(null)]) {
      globalThis.fetch = (async () => respuesta) as unknown as typeof fetch;
      await expect(comprobarProveedorGithub(new AbortController().signal)).rejects.toThrow('Revisa la conexión');
    }
    expect(errorGithub(new Error('Unsupported provider: secret=privado'))).toContain('no está activado');
    expect(errorGithub(new Error('token=privado'))).not.toContain('privado');
  });
  test('URL inválida no envía la clave y la ruta no conserva el prefijo', async () => {
    globalThis.fetch = (async (url: URL) => {
      expect(url.href).toBe('https://supabase.example/auth/v1/settings');
      return Response.json({ external: { github: true } });
    }) as unknown as typeof fetch;
    await comprobarProveedorGithub(new AbortController().signal);
    process.env.VITE_SUPABASE_URL = 'http://remoto.example';
    let llamadas = 0;
    globalThis.fetch = (async () => { llamadas++; return Response.json({}); }) as unknown as typeof fetch;
    await expect(comprobarProveedorGithub(new AbortController().signal)).rejects.toThrow();
    expect(llamadas).toBe(0);
  });
  test('cancelado no inicia una consulta', async () => {
    let llamadas = 0;
    globalThis.fetch = (async () => { llamadas++; return Response.json({}); }) as unknown as typeof fetch;
    const control = new AbortController();
    control.abort();
    await expect(comprobarProveedorGithub(control.signal)).rejects.toThrow();
    expect(llamadas).toBe(0);
  });
});
