import { describe, expect, test } from 'bun:test';
import {
  generarManifiestoDesdeObjeto,
  MAX_OBJETIVO_MANIFIESTO,
  normalizarObjetivo,
  slugDesdeTexto,
} from './manifiesto';

const PLANTILLA_BASE = {
  schema: 'orchestor.e2e-manifest/v1',
  name: 'plantilla',
  project: {
    id: 'old-id',
    repo: '/tmp/old',
    base_commit: '0000000',
    test_command: 'npm test (node --test)',
  },
  objective: 'viejo',
  assignments: [],
  authorized_files: [],
};

describe('puente/manifiesto', () => {
  test('genera slug ASCII seguro sin acentos ni caracteres especiales', () => {
    expect(slugDesdeTexto('Facturación & Cierre de Caja #1')).toBe('facturacion-cierre-de-caja-1');
    expect(slugDesdeTexto('   ')).toBe('trabajo');
  });

  test('limita el objetivo a 1200 caracteres y rechaza objetivos vacíos', () => {
    expect(() => normalizarObjetivo('   ')).toThrow();
    const largo = 'palabra '.repeat(250);
    const norm = normalizarObjetivo(largo);
    expect(norm.length).toBeLessThanOrEqual(MAX_OBJETIVO_MANIFIESTO);
    expect(norm.length).toBeGreaterThan(1000);
  });

  test('genera manifiesto con proyecto, commit base, objetivo y scopes separados para codex y antigravity', () => {
    const m = generarManifiestoDesdeObjeto(PLANTILLA_BASE, {
      proyectoId: 'project-123',
      repoPath: '/tmp/repo-123',
      baseCommit: 'abc123def',
      objetivo: 'Construir reporte de ventas diarias con pruebas.',
      nombreTrabajo: 'Reporte Ventas',
    });

    expect(m.project.id).toBe('project-123');
    expect(m.project.repo).toBe('/tmp/repo-123');
    expect(m.project.base_commit).toBe('abc123def');
    expect(m.objective).toBe('Construir reporte de ventas diarias con pruebas.');
    expect(m.assignments).toHaveLength(2);
    expect(m.assignments[0].agent).toBe('codex');
    expect(m.assignments[0].write_scope).toEqual([
      'src/reporte-ventas-nucleo.js',
      'tests/reporte-ventas-nucleo.test.js',
    ]);
    expect(m.assignments[1].agent).toBe('antigravity');
    expect(m.assignments[1].write_scope).toEqual([
      'src/reporte-ventas-extras.js',
      'tests/reporte-ventas-extras.test.js',
    ]);
    expect(m.authorized_files).toEqual([
      'src/reporte-ventas-nucleo.js',
      'tests/reporte-ventas-nucleo.test.js',
      'src/reporte-ventas-extras.js',
      'tests/reporte-ventas-extras.test.js',
    ]);
  });
});
