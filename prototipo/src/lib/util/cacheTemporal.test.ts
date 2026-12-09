import { expect, test } from 'bun:test';
import { cacheTemporal } from './cacheTemporal';

test('reutiliza detección y versión en vuelo, permite forzar y vence desde la respuesta', async () => {
  let ahora = 0, lecturas = 0;
  const detectar = cacheTemporal(async (id: string) => `${id}:${++lecturas}`, 60_000, () => ahora);
  const pendiente = detectar('registro');
  expect(detectar('registro', true)).toBe(pendiente);
  ahora = 1000;
  expect(await pendiente).toBe('registro:1');
  ahora = 60_999;
  expect(await detectar('registro')).toBe('registro:1');
  ahora = 61_000;
  expect(await detectar('registro')).toBe('registro:2');
  expect(await detectar('codex')).toBe('codex:3');
  expect(await detectar('registro', true)).toBe('registro:4');
});

test('un fallo de detección permite reintentar de inmediato', async () => {
  let falla = true;
  const detectar = cacheTemporal(async () => {
    if (falla) throw new Error('CLI sin respuesta');
    return true;
  }, 60_000);
  await expect(detectar(undefined)).rejects.toThrow('CLI sin respuesta');
  falla = false;
  expect(await detectar(undefined)).toBe(true);
});
