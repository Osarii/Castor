import { expect, test } from 'bun:test';
import { duraciones, resorte, sentidoPestana, tiemposMomento, cifraEnMomento } from './movimientoModelo';

test('los nombres anteriores son alias de los tokens de Movimiento 2.0', () => {
  expect(duraciones.micro).toBe(duraciones.pulso);
  expect(duraciones.rapido).toBe(duraciones.control);
  expect(duraciones.medio).toBe(duraciones.control);
  expect(duraciones.lento).toBe(duraciones.panel);
  expect(duraciones.entrada).toBe(duraciones.momento);
});

test('la coreografía termina en 780 ms y solapa las capas', () => {
  const capas = Object.values(tiemposMomento);
  expect(capas.map(({ inicio }) => inicio)).toEqual([0, .06, .12, .18, .18]);
  for (const [i, capa] of capas.entries()) {
    if (i) expect(capas[i - 1].inicio + capas[i - 1].dur).toBeGreaterThan(capa.inicio);
  }
  expect(Math.max(...capas.map(({ inicio, dur }) => inicio + dur))).toBeCloseTo(.78);
});

test('el resorte crítico sube hasta 1 sin pasarse y la respuesta cambia la velocidad', () => {
  const critico = resorte(1, .32, .55);
  expect(critico(0)).toBe(0);
  expect(critico(1)).toBe(1);
  for (let i = 1; i < 100; i++) {
    expect(critico(i / 100)).toBeGreaterThan(critico((i - 1) / 100));
    expect(critico(i / 100)).toBeLessThan(1);
  }
  expect(resorte(1, .2, .55)(.5)).toBeGreaterThan(critico(.5));
  expect(resorte(.9, .32, .42)(.9)).toBeGreaterThan(1);
});

test('el cambio de pestaña solo tiene dirección dentro del mismo segmentado', () => {
  const pestanas = ['chat', 'fases', 'diff', 'diseno', 'codigo'];
  expect(sentidoPestana(pestanas, 'chat', 'codigo')).toBe(1);
  expect(sentidoPestana(pestanas, 'diff', 'fases')).toBe(-1);
  expect(sentidoPestana(pestanas, 'fases', 'fases')).toBe(0);
  expect(sentidoPestana(pestanas, 'lienzo', 'chat')).toBe(0);
});

test('el conteo se acerca al valor real y termina exactamente en él', () => {
  expect(cifraEnMomento(250, -1)).toBe(0);
  expect(cifraEnMomento(250, .25)).toBe(171);
  expect(cifraEnMomento(250, 1)).toBe(250);
  expect(cifraEnMomento(250, 2)).toBe(250);
});
