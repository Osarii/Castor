import { expect, test } from 'bun:test';
import { resumirTablero } from './resumenTableroModelo';
import type { TareaTablero } from './tableroModelo';

test('resume estados de Fiber, proyectos activos y cierres del día local', () => {
  const p = { id: 'p', nombre: 'Proyecto', estado: 'nuevo' } as const;
  const q = { id: 'q', nombre: 'Otro', estado: 'curso' } as const;
  const r = { id: 'r', nombre: 'Listo', estado: 'ok' } as const;
  const tarea = (id: string, estado: TareaTablero['objetivo']['estado'], proyecto = p): TareaTablero =>
    ({ id, titulo: id, proyecto, objetivo: { estado, tareas: [] } });
  const resumen = resumirTablero([p, q, r], [
    tarea('a', 'esperando_operador'), tarea('b', 'en_curso'), tarea('c', 'verificado'),
    tarea('d', 'verificado'), tarea('e', 'verificado'),
  ], { c: Date.parse('2026-12-04T00:00:00'), d: Date.parse('2026-12-05T00:00:00') }, new Date(2026, 11, 4));
  expect(resumen.necesitan).toBe(1);
  expect(resumen.enCurso).toBe(1);
  expect(resumen.terminadas.map(fila => fila.tarea.id)).toEqual(['c']);
  expect(resumen.sinFecha).toBe(1);
  expect(resumen.proyectos).toEqual([p, q]);
});
