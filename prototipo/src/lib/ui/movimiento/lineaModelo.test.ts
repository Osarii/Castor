import { expect, test } from 'bun:test';
import { cruza, posicion } from './lineaModelo';
import { agruparRenglones, letrasDe, textoMezclado } from './textoModelo';

test('las posiciones aceptan el final anterior, el retroceso y las etiquetas', () => {
  const contexto = { finAnterior: .8, etiquetas: new Map([['intro', 1]]) };
  expect(posicion('>', .5, 2, contexto)).toBe(.8);
  expect(posicion('>0.2', .5, 2, contexto)).toBeCloseTo(1);
  expect(posicion('-=0.5', .5, 2)).toBe(1.5);
  expect(posicion('-=9', .5, 2)).toBe(0);
  expect(posicion('@intro', .5, 2, contexto)).toBe(1);
  expect(posicion('@intro+=0.25', .5, 2, contexto)).toBe(1.25);
  expect(posicion('@intro-=0.25', .5, 2, contexto)).toBe(.75);
  expect(() => posicion('@falta', 0, 1, contexto)).toThrow('falta');
});

test('un aviso suena una vez al cruzarlo en cualquier sentido', () => {
  expect(cruza(-1, 0, 0)).toBe(true);
  expect(cruza(0, .5, .5)).toBe(true);
  expect(cruza(.5, 1, .5)).toBe(false);
  expect(cruza(1, .4, .5)).toBe(true);
  expect(cruza(.5, .5, .5)).toBe(false);
});

test('el texto mezclado conserva largo y espacios y termina exacto', () => {
  expect(textoMezclado('Hola qué tal', 1, 1)).toBe('Hola qué tal');
  const medio = textoMezclado('Hola qué tal', .5, 1);
  expect(medio).toHaveLength(12);
  expect(medio[4]).toBe(' ');
  expect(medio.startsWith('Hola q')).toBe(true);
});

test('las letras no parten acentos combinados y los renglones siguen la altura', () => {
  expect(letrasDe('e\u0301a')).toHaveLength(2);
  expect(agruparRenglones([10, 10.5, 40, 40], n => n)).toEqual([[10, 10.5], [40, 40]]);
});
