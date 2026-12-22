import { expect, test } from 'bun:test';
import { alfaCamino, apotema, caminosPortada, type MedidasCaminos } from './caminosHoyModelo';

const medidas = (datos: Partial<MedidasCaminos> = {}): MedidasCaminos => ({
  ancho: 1216, alto: 492, lados: 6, figura: { x: 260, y: 246, lado: 440 }, texto: { x: 520, ancho: 520, alto: 260 }, ...datos,
});
const ys = (m: MedidasCaminos, cual: number) => caminosPortada(m)[cual].puntos.map(p => p[1]);

test('los caminos salen a la altura de la figura y arman la siguiente en el borde', () => {
  const m = medidas(), radio = apotema(440, 6), tramos = caminosPortada(m);
  expect(Math.min(...ys(m, 0))).toBeCloseTo(246 - radio);
  expect(Math.max(...ys(m, 1))).toBeCloseTo(246 + radio);
  expect(tramos.length).toBeGreaterThan(8);
  expect(tramos.every(t => t.puntos.flat().every(Number.isFinite))).toBe(true);
});

test('ningún camino tapa el texto, con cualquier cantidad de fases y con textos altos', () => {
  for (let lados = 3; lados <= 12; lados++) for (const alto of [200, 320, 400]) {
    const m = medidas({ lados, alto: 520, figura: { x: 260, y: 260, lado: 440 }, texto: { x: 520, ancho: 520, alto } });
    for (const [i, { puntos }] of caminosPortada(m).slice(0, 2).entries()) {
      const sobreTexto = puntos.filter(([x]) => x >= 520 && x <= 1040).map(([, y]) => y);
      if (i === 0) expect(Math.max(-Infinity, ...sobreTexto)).toBeLessThanOrEqual(260 - alto / 2);
      else expect(Math.min(Infinity, ...sobreTexto)).toBeGreaterThanOrEqual(260 + alto / 2);
    }
  }
});

test('en una ventana angosta quedan solo los dos caminos', () => {
  expect(caminosPortada(medidas({ ancho: 600, figura: { x: 130, y: 200, lado: 220 }, alto: 400, texto: { x: 260, ancho: 300, alto: 240 } }))).toHaveLength(2);
  expect(caminosPortada(medidas({ ancho: 0 }))).toEqual([]);
});

test('parpadean despacio y quedan completos sin movimiento', () => {
  expect(alfaCamino(null, 300)).toBe(1);
  expect(alfaCamino(0, 0)).toBe(0);
  expect(alfaCamino(2400, 0)).toBe(1);
  expect(alfaCamino(3600, 0)).toBeCloseTo(.35);
  expect(alfaCamino(3600 + 260, 260)).toBeCloseTo(.35);
});
