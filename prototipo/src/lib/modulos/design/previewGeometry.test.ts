import { expect, test } from 'bun:test';
import { previewPoint } from './previewGeometry';

test('solo convierte coordenadas cuando la captura y el contenedor tienen tamaño', () => {
  const page = { width: 1000, height: 600 };
  const rect = { x: 20, y: 40, width: 500, height: 300 };
  const pointer = { clientX: 270, clientY: 190 };
  expect(previewPoint(page, rect, pointer)).toEqual({ x: 500, y: 300 });
  for (const key of ['width', 'height'] as const) {
    expect(previewPoint({ ...page, [key]: 0 }, rect, pointer)).toBeNull();
    expect(previewPoint(page, { ...rect, [key]: 0 }, pointer)).toBeNull();
  }
});
