import { expect, test } from 'bun:test';
import { baseCasos, coincideConsulta, filaActual, permiteLeerHead } from './cerebroVistaModelo';

test('la consulta de casos toma el primer SHA válido sin convertir ramas en commits', () => {
  const sha = 'a'.repeat(40);
  expect(baseCasos('HEAD', ` ${sha} `)).toBe(sha);
  expect(baseCasos(undefined, 'main')).toBe('');
  expect(permiteLeerHead('/proyecto', ' HEAD ')).toBe(true);
  expect(permiteLeerHead('/proyecto', undefined)).toBe(true);
  expect(permiteLeerHead('/proyecto', 'main')).toBe(false);
  expect(permiteLeerHead('', undefined)).toBe(false);
});

test('busca en el contenido visible y conserva la selección si sigue en la lista', () => {
  expect(coincideConsulta('  REVISION ', 'Fase 1', 'Revisión de archivos')).toBe(true);
  expect(coincideConsulta('ausente', 'Revisión de archivos')).toBe(false);
  expect(filaActual([{ id: 'a' }, { id: 'b' }], 'b')).toEqual({ id: 'b' });
  expect(filaActual([{ id: 'a' }], 'b')).toEqual({ id: 'a' });
  expect(filaActual([], 'b')).toBeUndefined();
});
