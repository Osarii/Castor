import { expect, test } from 'bun:test';
import { estadoDelParche, misionesAntesDeAprobar, misionesDeFases } from './alcanceCambiosModelo';
test('el alcance usa el estado registrado al aprobar', () => {
  const anteriores = misionesAntesDeAprobar([{ tipo: 'aprobar_tarea', documento: { tareas: [{ mision: 'a' }] } }]);
  const todas = misionesDeFases([{ historial_misiones: ['a'], mision: 'b' }, { mision: 'b' }]);
  expect(todas.filter(id => !anteriores?.has(id))).toEqual(['b']);
  expect(misionesAntesDeAprobar([])).toBeUndefined();
  expect(estadoDelParche('deleted file mode 100644\n')).toBe('Borrado');
});
