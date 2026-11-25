import { expect, test } from 'bun:test';
import { cuentasElegibles, cuentasFasesParaEnvio, cuentasParaReparto, proveedorDeAgente } from './cuentasFaseModelo';
import type { CuentaCodex } from '$lib/servicios/cuentasCodex';

const c = (id: string, sesion = true): CuentaCodex => ({ id, nombre: id, ruta: '', predeterminada: false, elegida: false, sesion_iniciada: sesion, detalle: '' });

test('reconoce el proveedor del agente', () => {
  expect(proveedorDeAgente('antigravity')).toBe('agy');
  expect(proveedorDeAgente('otro')).toBeNull();
});
test('muestra solo cuentas del proveedor y con sesión primero', () => {
  const todas = { codex: [c('a', false), c('b')], claude: [c('k')] };
  expect(cuentasElegibles('codex', todas).map((x) => x.id)).toEqual(['b', 'a']);
  expect(cuentasElegibles('agy', todas)).toEqual([]);
  expect(cuentasElegibles('codex', { codex: [c('../x')] })).toEqual([]);
});
test('envía solo cuentas válidas de fases existentes', () => {
  expect(cuentasFasesParaEnvio({ f1: 'a', f2: '', f3: 'MAL ID', fx: 'b' }, ['f1', 'f2', 'f3'])).toEqual({ f1: 'a' });
});
test('el reparto exige dos cuentas con sesión por proveedor', () => {
  expect(cuentasParaReparto({ codex: [c('a'), c('b')], claude: [c('k'), c('j', false)] })).toEqual({ codex: ['a', 'b'] });
});
