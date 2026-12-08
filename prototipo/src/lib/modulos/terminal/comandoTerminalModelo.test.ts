import { expect, test } from 'bun:test';
import { entradaComando } from './comandoTerminalModelo';

test('solo prepara una línea no vacía y deja espacio para el retorno del shell', () => {
  expect(entradaComando('  bun run dev  ')).toBe('bun run dev\r');
  for (const texto of [' ', 'bun dev\nexit', 'bun dev\r', 'ls\x1b[A', 'a'.repeat(8192), 'é'.repeat(4096)]) {
    expect(entradaComando(texto)).toBeUndefined();
  }
});
