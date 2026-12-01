import { expect, test } from 'bun:test';
import { errorRespuesta } from './preguntas';

test('valida respuestas vacías, Unicode y el límite que acepta el motor', () => {
  for (const texto of ['', '  \n', 'a\0b', 'a'.repeat(901)]) expect(errorRespuesta(texto)).not.toBe('');
  for (const texto of [' Sí, conservarlo. ', '界'.repeat(900), '🐼'.repeat(900)]) expect(errorRespuesta(texto)).toBe('');
});
