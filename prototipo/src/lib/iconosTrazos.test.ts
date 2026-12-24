import { expect, test } from 'bun:test';
import { trazosIcono } from './iconosTrazos';

test('cada icono es de rectas y arranca dentro de su cuadrícula', () => {
  for (const [nombre, trazos] of Object.entries(trazosIcono)) for (const d of trazos) {
    expect(d, nombre).toMatch(/^[MmLlHhVvZz\d\s.,-]+$/);
    for (const [, x, y] of d!.matchAll(/M([\d.]+) ([\d.]+)/g)) expect(Math.max(+x, +y), nombre).toBeLessThanOrEqual(23);
  }
});

test('dos secciones distintas del menú no comparten dibujo', () => {
  const menu = ['nodo', 'herramienta', 'reloj', 'portatil', 'globo', 'notas', 'ajustes', 'buscar'] as const;
  expect(new Set(menu.map(n => trazosIcono[n].join())).size).toBe(menu.length);
});
