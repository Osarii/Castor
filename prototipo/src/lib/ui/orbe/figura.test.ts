import { expect, test } from 'bun:test';
import { ARISTA, CICLO_REPOSO, INTERIOR, interiorPara, reloj, viga, vigasDe, type Gesto } from './figura';
import { estilosOrbe } from './orbeModelo';

const gestos: Gesto[] = ['reposo', 'rodar', 'pasos', 'relevo', 'pulsos', 'abrir', 'retroceso', 'compactar', 'armar', 'rota'];
const area = (p: [number, number][]) => Math.abs(p.reduce((s, [x, y], i) => {
  const [a, b] = p[(i + 1) % p.length];
  return s + x * b - a * y;
}, 0)) / 2;
const anillo = 6 * Math.tan(Math.PI / 6) * (1 - INTERIOR ** 2);

test('cada gesto dibuja sus seis vigas dentro del lienzo en cualquier instante', () => {
  for (const gesto of gestos) for (const t of [0, 90, 450, 1871, 2300, 9000, 61_000]) {
    const vigas = vigasDe(gesto, t);
    expect(vigas).toHaveLength(6);
    for (const { puntos, alfa } of vigas) {
      expect(alfa).toBeGreaterThanOrEqual(0);
      expect(alfa).toBeLessThanOrEqual(1);
      for (const [x, y] of puntos) expect(Math.hypot(x, y)).toBeLessThan(1.5);
    }
  }
});

test('las vigas en reposo llenan el anillo sin huecos ni solapes, con cualquier cantidad de lados', () => {
  for (const lados of [3, 4, 5, 6, 7, 9]) {
    const total = Array.from({ length: lados }, (_, i) => area(viga(lados, .3, i))).reduce((a, b) => a + b);
    expect(total).toBeCloseTo(lados * Math.tan(Math.PI / lados) * (1 - INTERIOR ** 2), 6);
  }
  expect(INTERIOR).toBeLessThan(ARISTA);
});

test('rodar no da saltos: ni al cambiar de tramo ni al repetir el ciclo', () => {
  for (const instante of [2600 * .72, 2600, 5200, 7800]) {
    const antes = vigasDe('rodar', instante - .01), despues = vigasDe('rodar', instante + .01);
    antes.forEach((v, i) => {
      expect(v.alfa).toBe(despues[i].alfa);
      // Los tramos tienen distinta cantidad de vértices: se compara la superficie y el centro.
      const centro = (p: [number, number][]) => {
        let a = 0, cx = 0, cy = 0;
        p.forEach(([x, y], k) => { const [x2, y2] = p[(k + 1) % p.length], c = x * y2 - x2 * y; a += c; cx += (x + x2) * c; cy += (y + y2) * c; });
        return [cx / (3 * a), cy / (3 * a)];
      };
      const [a, b] = [centro(v.puntos), centro(despues[i].puntos)];
      expect(area(v.puntos)).toBeCloseTo(area(despues[i].puntos), 3);
      expect(Math.hypot(a[0] - b[0], a[1] - b[1])).toBeLessThan(.001);
    });
  }
  // En todo el recorrido, juntas incluidas, las vigas cubren justo el anillo.
  for (let t = 0; t < 2600; t += 65)
    expect(vigasDe('rodar', t).reduce((s, v) => s + area(v.puntos), 0)).toBeCloseTo(anillo, 6);
});

test('en reposo gira entera y sus vigas también ruedan, desde la forma del logo', () => {
  const logo = Array.from({ length: 6 }, (_, i) => viga(6, -Math.PI / 2, i));
  vigasDe('reposo', 0).forEach(({ puntos }, i) => puntos.forEach(([x, y], k) => {
    expect(x).toBeCloseTo(logo[i][k][0], 6);
    expect(y).toBeCloseTo(logo[i][k][1], 6);
  }));
  // Sin la vuelta general, la viga cambia de forma: se mueve por dentro.
  const medio = vigasDe('reposo', CICLO_REPOSO / 4)[0].puntos;
  const girada = viga(6, -Math.PI / 2 + CICLO_REPOSO / 4 / 24_000 * Math.PI * 2, 0);
  expect(Math.hypot(medio[0][0] - girada[0][0], medio[0][1] - girada[0][1])).toBeGreaterThan(.05);
  // Recorre dos ciclos sin saltos ni huecos.
  let antes = vigasDe('reposo', 0);
  for (let t = 40; t <= CICLO_REPOSO * 2; t += 40) {
    const ahora = vigasDe('reposo', t);
    expect(ahora.reduce((s, v) => s + area(v.puntos), 0)).toBeCloseTo(anillo, 6);
    ahora.forEach((v, i) => expect(Math.abs(area(v.puntos) - area(antes[i].puntos))).toBeLessThan(.03));
    antes = ahora;
  }
});

test('el reloj compartido no retrocede y limita saltos a 100 ms', () => {
  expect(reloj('prueba@1', 1000, 1)).toBe(0);
  expect(reloj('prueba@1', 1016, 1)).toBe(16);
  expect(reloj('prueba@1', 5000, 1)).toBe(116);
  expect(reloj('prueba@1', 900, 1)).toBe(116);
});

test('todos los estados usan un gesto que existe', () => {
  for (const estilo of Object.values(estilosOrbe)) expect(gestos).toContain(estilo.gesto);
});

test('la figura engorda en tamaños chicos', () => {
  expect(interiorPara(20)).toBeLessThan(interiorPara(32));
  expect(interiorPara(32)).toBeLessThan(interiorPara(96));
});
