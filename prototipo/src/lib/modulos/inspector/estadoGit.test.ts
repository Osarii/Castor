import { expect, test } from 'bun:test';
import { etiquetaEstadoGit } from './estadoGit';

test('localiza los estados de Git y conserva las dos columnas de un cambio mixto', () => {
  expect(etiquetaEstadoGit(' M')).toBe('Modificado');
  expect(etiquetaEstadoGit('A ')).toBe('Índice: Agregado');
  expect(etiquetaEstadoGit(' D')).toBe('Eliminado');
  expect(etiquetaEstadoGit(' C')).toBe('Copiado');
  expect(etiquetaEstadoGit(' T')).toBe('Tipo cambiado');
  expect(etiquetaEstadoGit('RM')).toBe('Índice: Renombrado · Proyecto: Modificado');
  expect(etiquetaEstadoGit('AD')).toBe('Índice: Agregado · Proyecto: Eliminado');
});

test('distingue conflictos, archivos sin seguimiento y estados desconocidos', () => {
  for (const estado of ['DD', 'AU', 'UD', 'UA', 'DU', 'AA', 'UU']) {
    expect(etiquetaEstadoGit(estado)).toBe('En conflicto');
  }
  expect(etiquetaEstadoGit('??')).toBe('Sin seguimiento');
  expect(etiquetaEstadoGit('!!')).toBe('Ignorado');
  expect(etiquetaEstadoGit(' X')).toBe('Estado desconocido');
  expect(etiquetaEstadoGit('')).toBe('Estado desconocido');
});
