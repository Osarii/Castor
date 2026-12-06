import { expect, test } from 'bun:test';
import type { Proyecto } from '$lib/tipos';
import { fichasDeBusqueda, fichasRegistradas, filtrarColeccion } from './bibliotecaModelo';

test('clasifica por el origen que informa el buscador y mantiene el orden de relevancia', () => {
  const fichas = fichasDeBusqueda([
    { k: 'sesion:1:0', titulo: 'Requisito', meta: 'Cliente · requisito', sim: 0.9 },
    { k: 'proyecto:2', titulo: 'Proyecto', meta: 'proyecto · Entregado', sim: 0.8 },
    { k: '', titulo: 'Otra referencia', meta: 'Diagnóstico', sim: 0.7 },
  ]);
  expect(filtrarColeccion(fichas, 'todos').map(ficha => ficha.similitud)).toEqual([0.8, 0.7]);
  expect(filtrarColeccion(fichas, 'proyecto')[0].proyecto).toBe('2');
  expect(filtrarColeccion(fichas, 'caso')[0].titulo).toBe('Otra referencia');
});

test('presenta los registros existentes sin asignarles similitud', () => {
  const proyecto = { id: 'p', nombre: 'Inventario', estadoTexto: 'En curso', resumen: { texto: 'Conteo de existencias' } } as Proyecto;
  const fichas = fichasRegistradas([proyecto], [{ mision: 'm', objetivo: 'Reutilizar inventario', criterio: 'Importar registros' }], 'p');
  expect(fichas[0]).toMatchObject({ titulo: 'Inventario', detalle: 'Conteo de existencias', proyecto: 'p' });
  expect(fichas[1]).toMatchObject({ titulo: 'Reutilizar inventario', detalle: 'Importar registros', metadatos: 'm', proyecto: 'p' });
  expect(fichas.map(ficha => ficha.similitud)).toEqual([undefined, undefined]);
});
