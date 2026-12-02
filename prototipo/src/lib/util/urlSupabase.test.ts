import { expect, test } from 'bun:test';
import { urlSupabaseValida } from './urlSupabase';

test('Supabase exige HTTPS salvo loopback en desarrollo', () => {
  for (const valor of ['http://remoto.test', 'http://127.0.0.1', 'javascript:alert(1)', 'https://usuario:clave@remoto.test', 'invalida']) {
    expect(urlSupabaseValida(valor)).toBeNull();
  }
  expect(urlSupabaseValida('https://remoto.test/')).not.toBeNull();
  expect(urlSupabaseValida('http://remoto.test', true)).toBeNull();
  for (const host of ['localhost', '127.0.0.1', '[::1]']) {
    expect(urlSupabaseValida(`http://${host}:54321`, true)).not.toBeNull();
  }
});
