import { test, expect } from 'bun:test';
import { colocarVentana, limitarVentana } from './ventanasModelo';

test('las ventanas conservan su cabecera y controles dentro de un escritorio más pequeño', () => {
  const r = limitarVentana({ x:1200, y:-30, ancho:800, alto:900 }, { ancho:390, alto:560 });
  expect(r).toEqual({ x:0, y:0, ancho:390, alto:560 });
});
test('mover y reducir no permite perder la ventana fuera de los límites', () => {
  expect(limitarVentana({ x:-12, y:900, ancho:30, alto:40 }, { ancho:1000, alto:700 }))
    .toEqual({ x:0, y:460, ancho:320, alto:240 });
});
test('una superficie todavía no medida no produce dimensiones negativas', () => {
  expect(colocarVentana({ ancho:0, alto:0 }, 4)).toEqual({ x:0, y:0, ancho:0, alto:0 });
});
