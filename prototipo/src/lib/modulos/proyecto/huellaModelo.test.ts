import { expect, test } from 'bun:test';
import { avisoHuella } from './huellaModelo';

test('muestra escrituras bloqueadas y distingue falta de huella', () => {
  expect(avisoHuella(undefined)).toBeUndefined();
  expect(avisoHuella({ escrituras_bloqueadas: 0, no_disponible: false })).toBeUndefined();
  expect(avisoHuella({ escrituras_bloqueadas: 0, no_disponible: true })?.texto).toBe('Huella del sistema no disponible');
  expect(avisoHuella({ escrituras_bloqueadas: 1, no_disponible: false })?.texto).toBe('El agente intentó escribir fuera de su alcance una vez');
  expect(avisoHuella({ escrituras_bloqueadas: 2, no_disponible: false })).toEqual({
    texto: 'El agente intentó escribir fuera de su alcance 2 veces', bloqueo: true
  });
});
