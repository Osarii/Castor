import { expect, test } from 'bun:test';
import { calcularDestinoVisible, esRuedaDiscreta, pasoDesplazamiento } from './desplazarModelo';

test('pasoDesplazamiento acota los extremos y aplica la curva power4.out', () => {
  expect(pasoDesplazamiento(100, 500, -0.5)).toBe(100);
  expect(pasoDesplazamiento(100, 500, 0)).toBe(100);
  expect(pasoDesplazamiento(100, 500, 1)).toBe(500);
  expect(pasoDesplazamiento(100, 500, 1.5)).toBe(500);

  // power4.out acelera al inicio y desacelera suavemente hacia el destino.
  const cuarto = pasoDesplazamiento(0, 1000, .25);
  const mitad = pasoDesplazamiento(0, 1000, .5);
  expect(cuarto).toBeGreaterThan(700);
  expect(mitad).toBeGreaterThan(cuarto);
  expect(mitad).toBeLessThan(1000);

  // También funciona al desplazarse hacia arriba (origen > destino).
  const regreso = pasoDesplazamiento(400, 100, .5, 'power2.out');
  expect(regreso).toBeLessThan(250);
  expect(regreso).toBeGreaterThan(100);
});

test('esRuedaDiscreta distingue saltos de ratón frente a gestos continuos de trackpad y zoom', () => {
  // Zoom con pellizco (ctrlKey) nunca se intercepta.
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 120, ctrlKey: true })).toBe(false);
  expect(esRuedaDiscreta({ deltaMode: 1, deltaY: 3, ctrlKey: true })).toBe(false);

  // Modos por línea o página siempre son discretos.
  expect(esRuedaDiscreta({ deltaMode: 1, deltaY: 3, ctrlKey: false })).toBe(true);
  expect(esRuedaDiscreta({ deltaMode: 2, deltaY: -1, ctrlKey: false })).toBe(true);

  // Saltos típicos de rueda de ratón en píxeles.
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 100, ctrlKey: false })).toBe(true);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: -120, ctrlKey: false })).toBe(true);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 48, ctrlKey: false })).toBe(true);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: -40, ctrlKey: false })).toBe(true);

  // Trackpad de macOS: deltas pequeños, decimales o no múltiplos de 4.
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 12, ctrlKey: false })).toBe(false);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: -24, ctrlKey: false })).toBe(false);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 48.5, ctrlKey: false })).toBe(false);
  expect(esRuedaDiscreta({ deltaMode: 0, deltaY: 50, ctrlKey: false })).toBe(false);
});

test('calcularDestinoVisible respeta bloque start, center, nearest y los límites del contenedor', () => {
  const contenedor = { scrollTop: 200, clientHeight: 400, scrollHeight: 1200, top: 50 };

  // Elemento ya visible dentro del margen: nearest no mueve el scroll.
  expect(calcularDestinoVisible(contenedor, { top: 150, height: 40 }, 'nearest', 12)).toBe(200);

  // Elemento por encima del área visible: sube hasta dejarlo con el margen superior.
  expect(calcularDestinoVisible(contenedor, { top: 30, height: 40 }, 'nearest', 12)).toBe(168);

  // Elemento por debajo del área visible: baja lo justo para mostrarlo con margen inferior.
  expect(calcularDestinoVisible(contenedor, { top: 470, height: 40 }, 'nearest', 12)).toBe(272);

  // Bloque start alinea al borde superior respetando el margen y el límite 0.
  expect(calcularDestinoVisible(contenedor, { top: 250, height: 40 }, 'start', 8)).toBe(392);
  expect(calcularDestinoVisible({ ...contenedor, scrollTop: 0 }, { top: 52, height: 40 }, 'start', 12)).toBe(0);

  // Bloque center centra verticalmente y acota al máximo (scrollHeight - clientHeight = 800).
  expect(calcularDestinoVisible(contenedor, { top: 250, height: 40 }, 'center')).toBe(220);
  expect(calcularDestinoVisible({ ...contenedor, scrollTop: 700 }, { top: 520, height: 40 }, 'center')).toBe(800);

  // Sin desbordamiento, siempre devuelve 0.
  expect(calcularDestinoVisible({ scrollTop: 0, clientHeight: 500, scrollHeight: 400, top: 0 }, { top: 120, height: 40 }, 'start')).toBe(0);
});
