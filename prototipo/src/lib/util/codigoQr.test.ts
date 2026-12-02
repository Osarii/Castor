import { expect, test } from 'bun:test';
import { construirCargaQr } from './codigoQr';
test('QR solo incorpora URLs HTTPS y coloca el código antes del fragmento', () => {
  for (const url of ['http://m.app', 'javascript:alert(1)', 'invalida', 'https://u:p@m.app']) {
    expect(construirCargaQr('K7M4P9X2', url)).toBe('K7M4P9X2');
  }
  const url = new URL(construirCargaQr('K7M4P9X2', 'https://m.app/#inicio'));
  expect(url.searchParams.get('c')).toBe('K7M4P9X2');
  expect(url.hash).toBe('#inicio');
});
