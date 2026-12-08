import { expect, test } from 'bun:test';
import { VARIANTES, aspectoDe, prepararOrbe, reloj, type EstadoPuntos } from './puntos';
import { estilosOrbe } from './orbeModelo';

const aspectos = Object.entries(VARIANTES).flatMap(([estado, variantes]) =>
  variantes.map(variante => aspectoDe(estado as EstadoPuntos, variante)));

test('cada estado y variante dibuja puntos dentro del orbe en cualquier instante', () => {
  expect(aspectos).toHaveLength(15);
  for (const aspecto of aspectos) for (const tamano of [20, 32, 64]) {
    const orbe = prepararOrbe(aspecto, tamano);
    expect(orbe.cantidad).toBeGreaterThanOrEqual(8);
    for (const t of [0, 450, 2300, 9000, 61_000]) for (const p of orbe.cuadro(t)) {
      expect(Number.isFinite(p.x) && Number.isFinite(p.y)).toBe(true);
      expect(p.x).toBeGreaterThan(-tamano * .1);
      expect(p.x).toBeLessThan(tamano * 1.1);
      expect(p.r).toBeGreaterThanOrEqual(.45);
      expect(p.a).toBeGreaterThanOrEqual(0);
      expect(p.a).toBeLessThanOrEqual(1.0001);
    }
  }
});

test('una variante ajena cae en la forma por defecto', () => {
  expect(aspectoDe('working', 'gyro')).toBe('working-gyro');
  expect(aspectoDe('working', 'twins')).toBe('working');
  expect(aspectoDe('waiting', 'default')).toBe('waiting');
});

test('el reloj compartido no retrocede y limita saltos a 100 ms', () => {
  expect(reloj('prueba@1', 1000, 1)).toBe(0);
  expect(reloj('prueba@1', 1016, 1)).toBe(16);
  expect(reloj('prueba@1', 5000, 1)).toBe(116);
  expect(reloj('prueba@1', 900, 1)).toBe(116);
});

test('todos los estados del orbe usan una variante que existe', () => {
  for (const estilo of Object.values(estilosOrbe))
    expect((VARIANTES[estilo.forma] as readonly string[]).includes(estilo.variante)).toBe(true);
});
