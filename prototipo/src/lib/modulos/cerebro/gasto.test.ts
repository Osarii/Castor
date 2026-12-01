import { expect, test } from 'bun:test';
import { presupuestoGasto, importeEditable, importeUSD } from './gasto';

test('presupuesto en centavos sin redondeos ni precios inventados', () => {
  expect(presupuestoGasto('1,01', '0.10', true)).toEqual({ diario_centavos: 101, invocacion_centavos: 10, estimacion_aceptada: true });
  expect(presupuestoGasto(' 1000000 ', '1000000.00', true).diario_centavos).toBe(100_000_000);
  expect(importeEditable(101)).toBe('1.01');
  expect(importeUSD(1)).toBe('0,01 USD');
});

test('rechaza importes inválidos, exceso por invocación y estimación sin aceptar', () => {
  for (const invalido of ['', '0', '-1', '1.001', '1e2', 'NaN', 'Infinity', '1,000.00', '1000000.01']) {
    expect(() => presupuestoGasto(invalido, '0.01', true)).toThrow();
    expect(() => presupuestoGasto('1', invalido, true)).toThrow();
  }
  expect(() => presupuestoGasto('1', '1.01', true)).toThrow('no puede superar');
  expect(() => presupuestoGasto('1', '1', false)).toThrow('Acepta');
});
