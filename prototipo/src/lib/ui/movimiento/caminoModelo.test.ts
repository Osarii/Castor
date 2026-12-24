import { expect, test } from 'bun:test';
import { avanceEntre, medirCamino, posesDeCamino, type Punto } from './caminoModelo';
import { completarPuntos, transformarForma } from './formaModelo';

const ele: Punto[] = [[0, 0], [10, 0], [10, 10]];

test('el camino se recorre a distancia pareja aunque doble', () => {
  const camino = medirCamino(ele);
  expect(camino.largo).toBe(20);
  expect(camino.en(.25)).toEqual([5, 0]);
  expect(camino.en(.75)).toEqual([10, 5]);
  expect(camino.en(-1)).toEqual([0, 0]);
  expect(camino.en(2)).toEqual([10, 10]);
  expect(camino.angulo(.25)).toBeCloseTo(0);
  expect(camino.angulo(1)).toBeCloseTo(Math.PI / 2);
});

test('un tramo conserva las esquinas y uno vacío no dibuja nada', () => {
  const camino = medirCamino(ele);
  expect(camino.tramo(.25, .75)).toEqual([[5, 0], [10, 0], [10, 5]]);
  expect(camino.tramo(.75, .25)).toEqual([[5, 0], [10, 0], [10, 5]]);
  expect(camino.tramo(1.1, 1.3)).toEqual([]);
});

test('un solo punto o puntos repetidos no rompen el camino', () => {
  expect(medirCamino([[3, 4]]).en(.5)).toEqual([3, 4]);
  expect(medirCamino([[3, 4], [3, 4]]).en(.5)).toEqual([3, 4]);
  expect(() => medirCamino([])).toThrow('al menos un punto');
});

test('las poses empiezan y terminan exactas, y pueden ir al revés', () => {
  const camino = medirCamino(ele);
  const ida = posesDeCamino(camino, { orientar: true });
  expect(ida[0]).toMatchObject({ en: 0, x: 0, y: 0 });
  expect(ida.at(-1)).toMatchObject({ en: 1, x: 10, y: 10 });
  expect(ida.at(-1)!.rotar).toBeCloseTo(90);
  expect(posesDeCamino(camino, { desde: 1, hasta: 0 }).at(-1)).toEqual({ en: 1, x: 0, y: 0 });
});

test('la orientación nunca da una vuelta de más', () => {
  const vuelta = Array.from({ length: 41 }, (_, i): Punto => [Math.cos(i / 20 * Math.PI) * 10, Math.sin(i / 20 * Math.PI) * 10]);
  const giros = posesDeCamino(medirCamino(vuelta), { orientar: true, curva: 'lineal' }).map(p => p.rotar!);
  for (let i = 1; i < giros.length; i++) expect(Math.abs(giros[i] - giros[i - 1])).toBeLessThan(45);
});

test('el avance entre dos segundos es exacto en los extremos', () => {
  expect(avanceEntre(0, 1, 2)).toBe(0);
  expect(avanceEntre(1.5, 1, 2, 'lineal')).toBe(.5);
  expect(avanceEntre(3, 1, 2)).toBe(1);
  expect(avanceEntre(1, 1, 1)).toBe(0);
});

test('una forma se convierte en otra sin cambiar las siluetas de los extremos', () => {
  const cuadro: Punto[] = [[0, 0], [4, 0], [4, 4], [0, 4]];
  const rombo: Punto[] = [[2, 0], [0, 2], [2, 4], [4, 2]];
  const tri: Punto[] = [[0, 0], [4, 0], [2, 4]];
  const paso = transformarForma(cuadro, tri);
  expect(paso(0)).toEqual(cuadro.map(p => [...p]));
  for (const p of tri) expect(paso(1)).toContainEqual([...p]);
  expect(completarPuntos(tri, 7)).toHaveLength(7);
  // El rombo gira al revés: emparejado bien, a mitad de camino conserva casi toda su superficie.
  const medio = transformarForma(cuadro, rombo)(.5);
  const superficie = Math.abs(medio.reduce((s, [x, y], i) => { const [a, b] = medio[(i + 1) % medio.length]; return s + x * b - a * y; }, 0) / 2);
  expect(superficie).toBeGreaterThan(7);
  expect(() => transformarForma([[0, 0]], tri)).toThrow('tres puntos');
});
