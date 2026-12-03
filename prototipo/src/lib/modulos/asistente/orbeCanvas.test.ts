import { expect, test } from 'bun:test';
import { createOrb } from './orbeCanvas';

function superficie(tamaño: number, radio: number) {
  const radios: number[] = [];
  const colores = new Set<string>();
  const contexto = {
    fillStyle: '', clearRect() {}, beginPath() {}, setTransform() {},
    arc(_x: number, _y: number, radio: number) { radios.push(radio); },
    fill() { colores.add(this.fillStyle); },
  };
  const canvas = { width: 0, height: 0, getContext: () => contexto };
  const motor = createOrb(canvas as unknown as HTMLCanvasElement, tamaño, radio);
  return { motor, radios, colores, canvas };
}

test('el canvas escala los puntos al radio y el barrido pinta con el token recibido', () => {
  const parametros = { apertura: 1, opacidad: 1, giro: 0, barrido: 0, vortice: 0, programa: 0, estatico: true };
  const pequeño = superficie(60, 24), grande = superficie(160, 66);
  pequeño.motor.dibujar(0, { ...parametros, apertura: 0 }, 'luz', 'listo');
  expect(pequeño.radios).toHaveLength(0);
  pequeño.motor.dibujar(0, parametros, 'luz', 'listo');
  grande.motor.dibujar(0, parametros, 'luz', 'listo');
  expect(pequeño.canvas).toMatchObject({ width: 60, height: 60 });
  expect(pequeño.radios[0] / grande.radios[0]).toBeCloseTo(24 / 66);
  expect(pequeño.colores).toEqual(new Set(['luz']));
  pequeño.motor.dibujar(0, { ...parametros, barrido: 1 }, 'luz', 'listo');
  expect(pequeño.colores.has('listo')).toBe(true);
});
