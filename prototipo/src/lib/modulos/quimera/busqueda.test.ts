import { expect, test } from 'bun:test';
import { estadoBusqueda, type RespuestaBusqueda } from './busqueda';

test('la biblioteca muestra la invitación a buscar al abrirse o borrar la consulta', () => {
  expect(estadoBusqueda('', null)).toEqual({ tipo: 'sin-consulta' });
  expect(estadoBusqueda('', { consulta: 'inicio', tipo: 'resultados', casos: [] })).toEqual({ tipo: 'sin-consulta' });
});

test('la consulta se muestra pendiente hasta que llega una respuesta que le corresponde', () => {
  expect(estadoBusqueda('inicio', null)).toEqual({ tipo: 'buscando' });
  expect(estadoBusqueda('inicio', { consulta: 'anterior', tipo: 'resultados', casos: [] })).toEqual({ tipo: 'buscando' });
  expect(estadoBusqueda('inicio', { consulta: 'anterior', tipo: 'error', mensaje: 'Error anterior' })).toEqual({ tipo: 'buscando' });
});

test('la respuesta vigente distingue coincidencias, lista vacía y error', () => {
  const consulta = 'inicio';
  const resultado: RespuestaBusqueda = {
    consulta, tipo: 'resultados', casos: [{ k: '1', titulo: 'Error al iniciar', meta: 'Caso de prueba', sim: 0.8 }],
  };
  const error: RespuestaBusqueda = { consulta, tipo: 'error', mensaje: 'No se pudo buscar' };

  expect(estadoBusqueda(consulta, { consulta, tipo: 'resultados', casos: [] })).toEqual({ tipo: 'sin-coincidencias', consulta });
  expect(estadoBusqueda(consulta, resultado)).toEqual(resultado);
  expect(estadoBusqueda(consulta, error)).toEqual(error);
});
