import { expect, test } from 'bun:test';
import { capturaMasReciente, direccionLocal, estadoServidor } from './proyectosNavegadorModelo';

test('distingue proceso nuevo, servidor accesible y caída después de responder', () => {
  expect(estadoServidor({ proceso: true, responde: false, estuvoActivo: false, esperando: true })).toBe('levantando');
  expect(estadoServidor({ proceso: true, responde: true, estuvoActivo: false, esperando: true })).toBe('activo');
  expect(estadoServidor({ proceso: false, responde: true, estuvoActivo: false, esperando: false })).toBe('activo');
  expect(estadoServidor({ proceso: true, responde: false, estuvoActivo: true, esperando: true })).toBe('caido');
  expect(estadoServidor({ proceso: false, estuvoActivo: false, esperando: false })).toBe('sin-dato');
  expect(estadoServidor({ proceso: true, estuvoActivo: false, esperando: false })).toBe('proceso');
});

test('la miniatura usa la captura más reciente con imagen y no convierte direcciones ajenas en servidores locales', () => {
  const primera = { original: { screenshot: 'imagen' } };
  expect(capturaMasReciente([{ original: { screenshot: null } }, primera, { original: { screenshot: 'anterior' } }])).toBe(primera);
  expect(capturaMasReciente([])).toBeUndefined();
  expect(direccionLocal('http://localhost:4321')).toBe('http://localhost:4321/');
  expect(direccionLocal('https://[::1]:8443/')).toBe('https://[::1]:8443/');
  expect(direccionLocal('file:///inicio')).toBeUndefined();
  expect(direccionLocal('http://localhost.example.test')).toBeUndefined();
  expect(direccionLocal('http://persona@localhost:4321')).toBeUndefined();
});
