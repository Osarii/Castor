import { describe, expect, test } from 'bun:test';
import { notaValida } from './mensajesCola';

describe('notas de cola', () => {
  test('acepta de 1 a 1000 caracteres tras recortar', () => {
    expect(notaValida('  hola  ')).toBe(true);
    expect(notaValida(' '.repeat(20))).toBe(false);
    expect(notaValida('a'.repeat(1000))).toBe(true);
    expect(notaValida('a'.repeat(1001))).toBe(false);
    expect(notaValida('a\0b')).toBe(false);
  });
});
