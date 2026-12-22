import { expect, test } from 'bun:test';
import { curvaDe, funciones, type NombreCurva } from './curvasModelo';
import { leerCurva } from './familiasCurvas';

const familias = ['power1', 'power2', 'power3', 'power4', 'sine', 'circ', 'expoPura', 'back', 'elastic', 'bounce'] as const;

test('todas las familias empiezan en 0 y terminan en 1 en los tres sentidos', () => {
  for (const familia of familias) for (const sentido of ['in', 'out', 'inOut'] as const) {
    const curva = curvaDe(`${familia}.${sentido}`);
    expect(curva(0), `${familia}.${sentido}`).toBeCloseTo(0, 10);
    expect(curva(1), `${familia}.${sentido}`).toBeCloseTo(1, 10);
    for (let i = 1; i < 50; i++) expect(Number.isFinite(curva(i / 50))).toBe(true);
  }
  expect(curvaDe('power2.inOut')(.5)).toBeCloseTo(.5);
});

test('las curvas que ya usaba Quimera conservan su función', () => {
  for (const nombre of Object.keys(funciones) as (keyof typeof funciones)[]) expect(curvaDe(nombre)).toBe(funciones[nombre]);
});

test('los parámetros cambian la curva y los inválidos se rechazan', () => {
  const maximo = (nombre: NombreCurva) => Math.max(...Array.from({ length: 101 }, (_, i) => curvaDe(nombre)(i / 100)));
  expect(maximo('back.out(3)')).toBeGreaterThan(maximo('back.out(1.2)'));
  expect(leerCurva('steps(4)')?.css).toBe('steps(4, end)');
  expect([0, .24, .25, .99, 1].map(curvaDe('steps(4)'))).toEqual([0, 0, .25, .75, 1]);
  expect(leerCurva('bezier(.2, .8, .2, 1)')?.css).toBe('cubic-bezier(0.2, 0.8, 0.2, 1)');
  expect(curvaDe('bezier(0, 0, 1, 1)')(.3)).toBeCloseTo(.3, 4);
  for (const mala of ['nada.out', 'power2', 'steps(0)', 'bezier(2, 0, 1, 1)', 'back.out(x)']) expect(leerCurva(mala), mala).toBeUndefined();
  expect(() => curvaDe('nada.out' as NombreCurva)).toThrow('Curva desconocida');
});
