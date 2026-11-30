import { expect, test } from 'bun:test';
import { areaWeb } from './geometria';

test('la vista nativa usa el rectángulo transformado en píxeles lógicos', () => {
  const rect = { x: 23.5, y: 89, width: 700, height: 450 };
  expect(areaWeb(rect, 1024, 768)).toEqual(rect);
});
test('oculta vistas vacías o recortadas para no desplazar sus eventos', () => {
  for (const rect of [
    { x: NaN, y: 0, width: 20, height: 20 },
    { x: -1, y: 0, width: 20, height: 20 },
    { x: 0, y: 0, width: 0, height: 20 },
    { x: 1000, y: 0, width: 40, height: 20 },
  ]) expect(areaWeb(rect, 1024, 768)).toBeNull();
});
