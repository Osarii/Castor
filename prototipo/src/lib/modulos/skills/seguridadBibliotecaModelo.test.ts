import { expect, test } from 'bun:test';
import { hallazgosDe } from './seguridadBibliotecaModelo';
import type { RevisionSeguridad } from './catalogoModelo';

test('las filas presentan los tres primeros hallazgos y la ficha conserva el detalle publicado', () => {
  const revision: RevisionSeguridad = {
    score: 90, severity: 'CRITICAL', recommendation: 'CAUTION', issueCount: 4,
    hallazgos: [{ message: 'Permisos', file: 'SKILL.md', line: 9 }, 'Red', 'Archivos', 'Variables'],
  };
  expect(hallazgosDe(revision, 3).map(h => h.titulo)).toEqual(['Permisos', 'Red', 'Archivos']);
  expect(hallazgosDe(revision)[0].detalle).toBe('file — SKILL.md\nline — 9');
  expect(hallazgosDe(revision)).toHaveLength(4);
  expect(hallazgosDe(null)).toEqual([]);
});
