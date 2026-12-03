import { expect, test } from 'bun:test';
import type { Turno } from '$lib/tipos';
import { resumirContradicciones } from './contradicciones';

const consulta: Turno = { t: '00:12', quien: 'fde', texto: '¿Qué necesitan?' };
const primerChoque: Turno = { t: '00:24', quien: 'emp', texto: 'Sin internet', choque: true };
const otroChoque: Turno = { t: '00:36', quien: 'sin', texto: 'Solo con nube', choque: true };

test('distingue una transcripción sin contradicciones marcadas', () => {
  expect(resumirContradicciones([])).toEqual({ choques: [], etiqueta: 'Sin contradicciones' });
  expect(resumirContradicciones([consulta])).toEqual({ choques: [], etiqueta: 'Sin contradicciones' });
});

test('cuenta y conserva en orden los turnos que requieren aclaración, de cualquier pista', () => {
  expect(resumirContradicciones([consulta, primerChoque])).toEqual({ choques: [primerChoque], etiqueta: '1 por aclarar' });
  expect(resumirContradicciones([primerChoque, consulta, otroChoque])).toEqual({
    choques: [primerChoque, otroChoque],
    etiqueta: '2 por aclarar',
  });
});
