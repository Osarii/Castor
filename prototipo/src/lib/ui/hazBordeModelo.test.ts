import { expect, test } from 'bun:test';
import { desfaseHaz, estadoHazProyecto, estiloHaz } from './hazBordeModelo';

test('el borde distingue actividad, atención, error y cierre', () => {
  expect(estiloHaz('inactivo')).toBeNull();
  expect(estiloHaz('necesita')?.color).toBe('var(--atn)');
  expect(estiloHaz('curso')?.color).toBe('var(--traza-en-curso)');
  expect(estiloHaz('error')?.color).toBe('var(--rojo)');
  expect((['necesita', 'curso', 'error', 'terminado'] as const).map(e => estiloHaz(e)?.duracion))
    .toEqual([5, 4, 3, 0]);
});

test('las fases reales determinan la prioridad del borde', () => {
  type Tarea = Parameters<typeof estadoHazProyecto>[0][number];
  const estado = (tarea: Tarea['estado'], ...fases: Tarea['objetivo']['tareas'][number]['estado'][]) =>
    estadoHazProyecto([{ estado: tarea, objetivo: { tareas: fases.map(estado => ({ estado })) } }]);
  expect(estado('trabajando')).toBe('inactivo');
  expect(estado('necesita', 'bloqueada', 'en_curso')).toBe('necesita');
  expect(estado('necesita', 'pendiente')).toBe('necesita');
  expect(estado('dormida', 'esperando_aprobacion')).toBe('necesita');
  expect(estadoHazProyecto([{ estado: 'error', objetivo: { estado: 'bloqueado', tareas: [{ estado: 'pendiente' }] } }])).toBe('necesita');
  expect(estado('necesita', 'fallida', 'bloqueada')).toBe('error');
  expect(estado('necesita', 'parcial')).toBe('necesita');
  expect(estado('trabajando', 'en_curso')).toBe('curso');
  expect(estado('hecha', 'verificada', 'pendiente')).toBe('inactivo');
  expect(estado('hecha', 'verificada')).toBe('terminado');
});

test('el punto inicial se mantiene por tarjeta', () => {
  expect(desfaseHaz('proyecto-a')).toBe(desfaseHaz('proyecto-a'));
  expect(desfaseHaz('proyecto-a')).not.toBe(desfaseHaz('proyecto-b'));
  expect(desfaseHaz('🪶')).toBeGreaterThanOrEqual(0);
  expect(desfaseHaz('🪶')).toBeLessThan(1);
});
