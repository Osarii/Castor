import { expect, test } from 'bun:test';
import { crearServicioPreparacion } from './preparacion';

test('envía el commit y el hash vistos al comando Tauri', async () => {
  const llamadas: unknown[] = [];
  const servicio = crearServicioPreparacion(async <T>(comando: string, datos: Record<string, unknown>) => {
    llamadas.push([comando, datos]);
    return undefined as T;
  });
  await servicio.aprobar('/repo', 'a'.repeat(40), 'hash');
  await servicio.estado('/repo');
  await servicio.revocar('/repo');
  expect(llamadas).toEqual([
    ['preparacion_aprobar', { repo: '/repo', commit: 'a'.repeat(40), hash: 'hash' }],
    ['preparacion_estado', { repo: '/repo', commit: null }],
    ['preparacion_revocar', { repo: '/repo' }],
  ]);
});
