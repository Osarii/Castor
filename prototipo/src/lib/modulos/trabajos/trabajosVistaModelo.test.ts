import { expect, test } from 'bun:test';
import { agruparTrabajos, estadoVisualTrabajo } from './trabajosVistaModelo';

test('respeta fijados, orden de los sectores y la lista sin agrupar', () => {
  const primero = { sector: 'Salud' };
  const segundo = { sector: 'Servicios', fijado: true };
  const tercero = { sector: 'Salud', fijado: true };
  const lista = [primero, segundo, tercero];
  expect(agruparTrabajos(lista, 'sector')).toEqual([{ titulo: 'Salud', items: [primero, tercero] }, { titulo: 'Servicios', items: [segundo] }]);
  expect(agruparTrabajos(lista, 'estado').map(grupo => grupo.items)).toEqual([[segundo, tercero], [primero]]);
  expect(agruparTrabajos(lista, 'ninguno')[0].items).toBe(lista);
});

test('comparte la semántica de color del Lienzo sin marcar toda pausa como error', () => {
  expect(estadoVisualTrabajo({ estado: 'cerrado', esperandoFde: true })).toBe('terminado');
  expect(estadoVisualTrabajo({ estado: 'pausado', reparacionesUsadas: 3 })).toBe('error');
  expect(estadoVisualTrabajo({ estado: 'pausado', reparacionesUsadas: 2 })).toBe('necesita');
  expect(estadoVisualTrabajo({ estado: 'abierto', esperandoFde: true })).toBe('necesita');
  expect(estadoVisualTrabajo({ estado: 'en_curso' })).toBe('curso');
  expect(estadoVisualTrabajo({ estado: 'abierto' })).toBe('inactivo');
});
