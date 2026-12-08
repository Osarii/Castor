import { expect, test } from 'bun:test';
import { buscarAjustes, categoriasAjustes } from './ajustesVistaModelo';

test('encuentra categorías por controles, sin distinguir tildes ni mayúsculas', () => {
  expect(buscarAjustes('   ')).toEqual([...categoriasAjustes]);
  expect(buscarAjustes('DALTOnico texto').map(v => v.id)).toEqual(['accesibilidad']);
  expect(buscarAjustes('Claude concurréncia').map(v => v.id)).toEqual(['agentes']);
  expect(buscarAjustes('zzzz')).toEqual([]);
});
