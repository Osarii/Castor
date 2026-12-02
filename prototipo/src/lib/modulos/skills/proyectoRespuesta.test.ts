import { expect, test } from 'bun:test';
import { respuestaDelProyecto } from './proyectoRespuesta';

test('el cambio de proyecto oculta filas y acciones aunque coincidan los identificadores', () => {
  const p = { id: 'p', nombre: 'P' };
  const q = { id: 'q', nombre: 'Q' };
  const anterior = { proyectoId: p.id, elementos: [{ id: 'mismo', commitSha: 'v1' }] };
  const nueva = { proyectoId: q.id, elementos: [{ id: 'mismo', commitSha: 'v2' }] };
  expect(respuestaDelProyecto(anterior, p)).toBe(anterior);
  expect(respuestaDelProyecto(anterior, q)).toBeNull();
  expect(respuestaDelProyecto(anterior, null)).toBeNull();
  expect(respuestaDelProyecto(null, q)).toBeNull();
  expect(respuestaDelProyecto(nueva, q)).toBe(nueva);
  expect(respuestaDelProyecto(nueva, p)).toBeNull();
});
