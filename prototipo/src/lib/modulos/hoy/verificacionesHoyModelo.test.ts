import { expect, test } from 'bun:test';
import type { TareaProyecto } from './hoyModelo';
import { estadosDeFases } from './verificacionesHoyModelo';

test('el estado de una fase conserva la identidad de su tarea', () => {
  const tareas = [
    { id: 'activa', objetivo: { tareas: [{ id: 'fase', estado: 'en_curso' }] } },
    { id: 'cerrada', objetivo: { tareas: [{ id: 'fase', estado: 'verificada' }] } },
  ] as TareaProyecto[];
  const estados = estadosDeFases(tareas);
  expect(estados.get('activa')?.get('fase')).toBe('en_curso');
  expect(estados.get('cerrada')?.get('fase')).toBe('verificada');
  expect(estados.get('activa')?.get('sin dato')).toBeUndefined();
});
