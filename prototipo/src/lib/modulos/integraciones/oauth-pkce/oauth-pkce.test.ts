import { expect, test } from 'bun:test';
import { crearIntegraciones, mensajeSeguro } from '../comun/servicio';

test('el cliente inicia OAuth nativo sin recibir verifier ni tokens', async () => {
  const llamadas: [string, Record<string, unknown> | undefined][] = [];
  const api = crearIntegraciones(async (comando, argumentos) => { llamadas.push([comando, argumentos]); return undefined; });
  await api.oauth('gmail'); await api.oauth('spotify');
  expect(llamadas).toEqual([
    ['integraciones_oauth_conectar', { proveedor: 'gmail' }],
    ['integraciones_oauth_conectar', { proveedor: 'spotify' }],
  ]);
  expect(JSON.stringify(llamadas)).not.toMatch(/verifier|access_token|refresh_token/i);
});

test('los errores que contienen credenciales se sustituyen por mensajes seguros', () => {
  expect(mensajeSeguro('Bearer token-super-secreto', 'Gmail')).not.toContain('token-super-secreto');
  expect(mensajeSeguro('Permiso denegado', 'Gmail')).toBe('Permiso denegado');
});
