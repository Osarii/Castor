import { expect, test } from 'bun:test';
import { atajoLateral, guardarPlegada, leerPlegada, posicionMenuLateral } from './barraLateralModelo';

test('recuerda el estado por aplicación y tolera almacenamiento inaccesible', () => {
  const datos = new Map<string, string>();
  const almacen = { getItem: (key: string) => datos.get(key) ?? null, setItem: (key: string, valor: string) => { datos.set(key, valor); } };
  guardarPlegada(almacen, 'notas', true);
  guardarPlegada(almacen, 'trabajos', false);
  expect(leerPlegada(almacen, 'notas')).toBe(true);
  expect(leerPlegada(almacen, 'trabajos')).toBe(false);
  expect(leerPlegada(almacen, 'ajustes')).toBe(false);
  expect(leerPlegada({ ...almacen, getItem: () => { throw Error(); } }, 'notas')).toBe(false);
  expect(() => guardarPlegada({ ...almacen, setItem: () => { throw Error(); } }, 'notas', false)).not.toThrow();
});

test('solo toma el atajo completo una vez por pulsación', () => {
  const e = { code: 'KeyS', key: 'S', metaKey: true, shiftKey: true, altKey: false, ctrlKey: false, repeat: false };
  expect(atajoLateral(e)).toBe(true);
  expect(atajoLateral({ ...e, shiftKey: false })).toBe(false);
  expect(atajoLateral({ ...e, repeat: true })).toBe(false);
  expect(atajoLateral({ ...e, code: 'KeyA', key: 'A' })).toBe(false);
});

test('el menú flotante queda junto a la fila y sube cuando falta espacio al pie', () => {
  expect(posicionMenuLateral({ top: 96, right: 44 }, 120, 600)).toEqual({ x: 44, y: 96 });
  expect(posicionMenuLateral({ top: 540, right: 44 }, 120, 600)).toEqual({ x: 44, y: 472 });
  expect(posicionMenuLateral({ top: 0, right: 44 }, 120, 600)).toEqual({ x: 44, y: 8 });
});
