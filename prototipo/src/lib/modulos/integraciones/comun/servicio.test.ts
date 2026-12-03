import { describe, expect, test } from 'bun:test';
import { crearIntegraciones, mensajeSeguro } from './servicio';

describe('cliente nativo de integraciones', () => {
  test('conecta/desconecta y devuelve estados sin acceder al token', async () => {
    const llamadas: string[] = [];
    const api = crearIntegraciones(async comando => { llamadas.push(comando); return [{ proveedor: 'trello', conectado: true }]; });
    const estados = await api.estado();
    await api.desconectar('trello');
    expect(estados[0].conectado).toBe(true);
    expect(llamadas).toEqual(['integraciones_estado', 'integraciones_desconectar']);
  });

  test('las funciones de correo y tarjetas pasan confirmación al comando nativo', async () => {
    const args: Record<string, unknown>[] = [];
    const api = crearIntegraciones(async (_comando, argumentos) => { args.push(argumentos ?? {}); return undefined; });
    await api.gmailEnviar('a@example.com', 'Asunto', 'Texto', true);
    await api.crearTarjeta('lista', 'Tarjeta', '', true);
    await api.moverTarjeta('tarjeta', 'lista-2', true);
    expect(args.map(a => a.confirmado)).toEqual([true, true, true]);
  });

  test('un invoke fallido se conserva como error de red y los errores sensibles se ocultan', async () => {
    const api = crearIntegraciones(async () => { throw new Error('offline'); });
    await expect(api.spotifyBuscar('jazz')).rejects.toThrow('offline');
    expect(mensajeSeguro('https://api.service/path?token=abc123secret', 'Trello')).toContain('No se pudo completar');
  });
});
