import { describe, expect, test } from 'bun:test';
import { nombrePermitido, valorPermitido } from './secretos';

describe('claves privadas', () => {
  test('valida nombres y reservas', () => {
    expect(nombrePermitido('MI_CLAVE_2')).toBe(true);
    for (const nombre of ['A', 'x_CLAVE', 'PATH', 'LD_PRELOAD', 'API_PROXY', 'SERVICIO_BASE_URL']) expect(nombrePermitido(nombre)).toBe(false);
  });
  test('valida bytes y saltos de línea', () => {
    expect(valorPermitido('falso-123')).toBe(true);
    expect(valorPermitido('corto')).toBe(false);
    expect(valorPermitido('falso\n123')).toBe(false);
  });
});
