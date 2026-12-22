import { expect, test } from 'bun:test';
import { repartir } from './escalonado';

test('reparte desde el inicio, el final, el centro y los extremos', () => {
  const r = (desde: 'inicio' | 'final' | 'centro' | 'extremos') => repartir(5, { cada: 1, desde });
  expect(r('inicio')).toEqual([0, 1, 2, 3, 4]);
  expect(r('final')).toEqual([4, 3, 2, 1, 0]);
  expect(r('centro')).toEqual([2, 1, 0, 1, 2]);
  expect(r('extremos')).toEqual([0, 1, 2, 1, 0]);
  expect(repartir(3, { cada: 1, desde: 1 })).toEqual([1, 0, 1]);
});

test('el total limita toda la cascada y tiene prioridad', () => {
  expect(repartir(5, { cada: 9, total: 1 })).toEqual([0, .25, .5, .75, 1]);
  expect(repartir(1, { total: 1 })).toEqual([0]);
  expect(repartir(0, { total: 1 })).toEqual([]);
});

test('la cuadrícula avanza por distancia y por eje', () => {
  expect(repartir(9, { cada: 1, desde: 'centro', rejilla: [3, 3] })[4]).toBe(0);
  expect(repartir(4, { cada: 1, rejilla: [2, 2], eje: 'y' })).toEqual([0, 0, 1, 1]);
});

test('el azar se repite con la misma semilla y usa cada turno una vez', () => {
  const uno = repartir(8, { cada: 1, desde: 'azar', semilla: 7 });
  expect(repartir(8, { cada: 1, desde: 'azar', semilla: 7 })).toEqual(uno);
  expect([...uno].sort((a, b) => a - b)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
  expect(repartir(8, { cada: 1, desde: 'azar', semilla: 8 })).not.toEqual(uno);
});
