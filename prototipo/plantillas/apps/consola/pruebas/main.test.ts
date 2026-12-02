import { expect, test } from 'bun:test';
import { mensaje } from '../src/main';

test('define un saludo para la consola', () => {
  expect(mensaje).toBe('Hola. Esta es tu app de consola.');
});
