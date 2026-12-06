import { expect, test } from 'bun:test';
import { contarMensajes } from './conversarPaginaModelo';

test('cuenta mensajes del historial completo de conversaciones', () => {
  expect(contarMensajes([])).toBe(0);
  expect(contarMensajes([
    { id: 'a', mensajes: [{ id: '1', rol: 'usuario', fecha: 1, texto: 'Consulta' }] },
    { id: 'b', mensajes: [{ id: '2', rol: 'asistente', fecha: 2, texto: 'Respuesta' }] },
  ])).toBe(2);
});
