import { describe, expect, test } from 'bun:test';
import { cargarConfigPuente, parsearEnv, validarUrlLoopback } from './config';

describe('puente/config', () => {
  test('rechaza Supabase sin HTTPS', () => {
    for (const SUPABASE_URL of ['http://demo.supabase.co', 'no-url', 'ftp://demo.supabase.co']) {
      expect(() => cargarConfigPuente({ SUPABASE_URL, SUPABASE_SERVICE_ROLE_KEY: 'prueba' })).toThrow(/HTTPS/);
    }
  });
  test('acepta URLs loopback válidas', () => {
    expect(validarUrlLoopback('http://127.0.0.1:4327')).toBe('http://127.0.0.1:4327');
    expect(validarUrlLoopback('http://localhost:4327/api')).toBe('http://localhost:4327');
    expect(validarUrlLoopback('http://[::1]:4327')).toBe('http://[::1]:4327');
  });

  test('rechaza cualquier FIBER_URL que no sea loopback', () => {
    expect(() => validarUrlLoopback('http://192.168.1.10:4327')).toThrow(/loopback/i);
    expect(() => validarUrlLoopback('https://fiber.ejemplo.com')).toThrow(/loopback/i);
    expect(() => validarUrlLoopback('http://0.0.0.0:4327')).toThrow(/loopback/i);
    expect(() => validarUrlLoopback('ftp://127.0.0.1:4327')).toThrow(/http/i);
  });

  test('exige SUPABASE_URL y SUPABASE_SERVICE_ROLE_KEY y valida FIBER_URL', () => {
    expect(() =>
      cargarConfigPuente({
        SUPABASE_URL: '',
        SUPABASE_SERVICE_ROLE_KEY: 'clave-prueba',
      })
    ).toThrow(/SUPABASE_URL/);

    expect(() =>
      cargarConfigPuente({
        SUPABASE_URL: 'https://demo.supabase.co',
        SUPABASE_SERVICE_ROLE_KEY: 'clave-prueba',
        FIBER_URL: 'https://remoto.example.com',
      })
    ).toThrow(/loopback/i);

    const cfg = cargarConfigPuente({
      SUPABASE_URL: 'https://demo.supabase.co',
      SUPABASE_SERVICE_ROLE_KEY: 'clave-prueba',
      FIBER_URL: 'http://127.0.0.1:4327',
    });
    expect(cfg.fiberUrl).toBe('http://127.0.0.1:4327');
    expect(cfg.intervaloMs).toBe(5000);
  });

  test('parsea archivos .env ignorando comentarios y comillas', () => {
    const mapa = parsearEnv('# comentario\nSUPABASE_URL="https://a.supabase.co"\nFIBER_URL=\'http://127.0.0.1:4327\'\n');
    expect(mapa.SUPABASE_URL).toBe('https://a.supabase.co');
    expect(mapa.FIBER_URL).toBe('http://127.0.0.1:4327');
  });
});
