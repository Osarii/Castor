import { expect, test } from 'bun:test';
import { conPlazo } from './conPlazo';

test('conserva el resultado y el error de la operación', async () => {
  expect(await conPlazo(Promise.resolve(42), 'plazo', 10)).toBe(42);
  await expect(conPlazo(Promise.reject(new Error('original')), 'plazo', 10)).rejects.toThrow('original');
});

test('una importación o invocación pendiente termina con un error recuperable', async () => {
  await expect(conPlazo(new Promise(() => {}), 'Sin respuesta', 5)).rejects.toThrow('Sin respuesta');
});
