import { expect, test } from 'bun:test';
import { viga } from '$lib/ui/orbe/figura';
import { carasAngulo, carasCubos, carasEco, carasTunel, DURACION_ANGULO, hueco, ilusionTrabajo, nivelesEco, presentar } from './ilusionesModelo';
import type { TonoLado } from './portadaHoyModelo';

const lados: TonoLado[] = ['lista', 'lista', 'curso', 'pendiente', 'pendiente', 'atencion'];
const finitas = (caras: { puntos: number[][] }[]) => caras.every(c => c.puntos.flat().every(Number.isFinite));

test('de frente los pedazos forman exactamente la figura, con el color de cada fase', () => {
  for (const n of [4, 6, 12]) {
    const tonos = Array.from({ length: n }, (_, i) => lados[i % 6]);
    const frentes = carasAngulo(tonos, DURACION_ANGULO).filter(c => c.orla);
    expect(frentes).toHaveLength(n);
    for (let i = 0; i < n; i++) {
      const esperada = viga(n, -Math.PI / 2, i);
      expect(frentes.some(f => f.tono === tonos[i] && f.puntos.every(([x, y], j) => Math.hypot(x - esperada[j][0], y - esperada[j][1]) < 1e-9))).toBe(true);
    }
  }
  const antes = carasAngulo(lados, 0);
  expect(finitas(antes)).toBe(true);
  expect(antes.every(c => c.alfa === 0)).toBe(true);
});

test('los cubos suben, bajan y el ciclo cierra sin salto', () => {
  const y = (ms: number) => carasCubos(ms).map(c => c.puntos[0][1]);
  const a = y(0), b = y(700), c = y(2800);
  expect(a.some((v, i) => Math.abs(v - b[i]) > .05)).toBe(true);
  a.forEach((v, i) => expect(c[i]).toBeCloseTo(v, 9));
  expect(hueco(5)).toHaveLength(5);
});

test('el túnel sigue sin salto al pasar de un ciclo a otro y no se sale del lienzo', () => {
  const antes = carasTunel(lados, 2600 - .001), despues = carasTunel(lados, 2600 + .001);
  expect(finitas(antes)).toBe(true);
  const cerca = antes.filter(c => c.alfa > .05);
  for (const cara of cerca) {
    expect(despues.some(d => d.tono === cara.tono && d.sombra === cara.sombra && Math.hypot(d.puntos[0][0] - cara.puntos[0][0], d.puntos[0][1] - cara.puntos[0][1]) < 1e-3)).toBe(true);
  }
});

test('de noche va el túnel y la presentación sale una sola vez', () => {
  expect([20, 21, 23, 0, 5, 6].map(ilusionTrabajo)).toEqual(['cubos', 'tunel', 'tunel', 'tunel', 'tunel', 'cubos']);
  expect([presentar('p'), presentar('p'), presentar('q'), presentar(undefined)]).toEqual([true, false, true, false]);
});

test('la figura quieta se repite hacia adentro sin salirse del hueco y conserva sus colores', () => {
  const n = lados.length;
  for (const medidas of [[148 / 186, 118 / 186], [.72, .5]] as const) {
    const caras = carasEco(lados, 3, medidas);
    expect(caras).toHaveLength(3 * n);
    expect(finitas(caras)).toBe(true);
    for (let k = 0; k < 3; k++) expect(caras.slice(k * n, (k + 1) * n).map(c => c.tono)).toEqual(lados);
    const limite = medidas[1] / Math.cos(Math.PI / n);
    expect(Math.max(...caras.flatMap(c => c.puntos.map(([x, y]) => Math.hypot(x, y))))).toBeLessThanOrEqual(limite);
  }
  expect(carasEco(lados, 1, [.72, .5], [1, 1, 1, 1, 1, .4])[5].alfa).toBe(.4);
  expect([20, 42, 98, 300].map(nivelesEco)).toEqual([1, 1, 2, 4]);
});
