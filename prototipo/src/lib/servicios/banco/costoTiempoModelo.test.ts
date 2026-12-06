import { expect, test } from 'bun:test';
import { duracionEventos, nombreDelBanco, resumirRecibos } from './costoTiempoModelo';

test('reconoce marcas, acentos y evita coincidencias parciales', () => {
  expect(nombreDelBanco('Aplicación NØVA')).toBe('NØVA');
  expect(nombreDelBanco('Landing de cafetería')).toBe('Cafetería');
  expect(nombreDelBanco('Innovación')).toBeNull();
});

test('calcula duración solo con límites válidos', () => {
  expect(duracionEventos('2026-12-06T00:00:00Z', '2026-12-06T00:00:02Z')).toBe(2000);
  expect(duracionEventos(undefined, '2026-12-06T00:00:02Z')).toBeNull();
  expect(duracionEventos('2026-12-06T00:00:02Z', '2026-12-06T00:00:00Z')).toBeNull();
});

test('distingue recibos, llamadas sin rol y costos parciales', () => {
  const resultado = resumirRecibos([
    { agent: 'codex', role: 'reparación', modelo: 'gpt-6-sol', uso: { entrada: 1_000_000 } }
  ], 3, { antigravity: 1 });
  expect(resultado.porRol).toEqual({ 'codex/reparación': 1, 'agy/sin dato': 1, 'sin dato/sin dato': 1 });
  expect(resultado.reparaciones).toBe(1);
  expect(resultado.usd_api).toBe(2);
  expect(resultado.usd_parcial).toBe(true);
  expect(resumirRecibos([], undefined).llamadas).toBeNull();
});
