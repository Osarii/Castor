import test from 'node:test';
import assert from 'node:assert/strict';
import { formatearMoneda, formatearNumero } from '../src/lib/formato.js';

test('formatearMoneda formatea montos a colones costarricenses (CRC)', () => {
  const resultado = formatearMoneda(12500);
  assert.ok(resultado.includes('₡'), 'Debe incluir el símbolo de colón ₡');
  assert.ok(resultado.includes('12'), 'Debe incluir parte entera');
  assert.ok(resultado.includes('500'), 'Debe incluir parte entera');
  assert.ok(resultado.includes('00'), 'Debe incluir los dos decimales');

  const decimal = formatearMoneda(12.5);
  assert.ok(decimal.includes('₡'));
  assert.ok(decimal.includes('12,50'));

  const cero = formatearMoneda(0);
  assert.ok(cero.includes('₡'));
  assert.ok(cero.includes('0,00'));
});

test('formatearNumero formatea números con localización es-CR', () => {
  const numero = formatearNumero(1234567.89);
  assert.ok(numero.includes('89'));
  assert.ok(numero.includes('567'));
});
