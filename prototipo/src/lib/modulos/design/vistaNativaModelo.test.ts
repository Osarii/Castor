import { expect, test } from 'bun:test';
import { esEscape, libreDeAviso, lugarPagina } from './vistaNativaModelo';

const hoja = { x: 200, y: 150, width: 1200, height: 800 };
test('ajustada ocupa toda la hoja, sin reducir', () => {
  expect(lugarPagina(hoja, 'ajustar')).toEqual({ ...hoja, zoom: 1 });
});
test('un teléfono que cabe queda centrado y a tamaño real', () => {
  expect(lugarPagina({ ...hoja, height: 900 }, '390x844')).toEqual({ x: 605, y: 150, width: 390, height: 844, zoom: 1 });
});
test('un tamaño mayor que la hoja se ve completo y nunca se sale', () => {
  const lugar = lugarPagina(hoja, '1440x900');
  expect(lugar.zoom).toBeCloseTo(0.8333, 3);
  expect(lugar.width).toBeLessThanOrEqual(hoja.width);
  expect(lugar.height).toBeLessThanOrEqual(hoja.height);
});
test('distingue tocar un punto de salir', () => {
  expect(esEscape({ escape: true })).toBe(true);
  expect(esEscape({ x: 1, y: 2 })).toBe(false);
  expect(esEscape(null)).toBe(false);
});
test('termina antes de un aviso que flota sobre su borde', () => {
  expect(libreDeAviso(hoja, { x: 1000, y: 940, width: 300, height: 40 }).height).toBe(782);
  expect(libreDeAviso(hoja, { x: 1000, y: 960, width: 300, height: 40 })).toEqual(hoja);
  expect(libreDeAviso(hoja, { x: 1000, y: 200, width: 300, height: 40 })).toEqual(hoja);
  expect(libreDeAviso(hoja, null)).toEqual(hoja);
});
