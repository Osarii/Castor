import { expect, test } from 'bun:test';
import { contarTareasPendientes } from './listaPaginaModelo';

test('cuenta las tareas que necesitan atención y las que tienen error', () => {
  expect(contarTareasPendientes([])).toBe(0);
  expect(contarTareasPendientes([{ estado: 'necesita' }, { estado: 'error' }, { estado: 'lista' }])).toBe(2);
});
