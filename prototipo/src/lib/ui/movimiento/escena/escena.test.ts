import { expect, mock, test } from 'bun:test';
mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => false }));
const { avanzarMuelle } = await import('./muelle');
const { progresoEntre, scrollEn } = await import('./scrollModelo');
const { poseDesde } = await import('./imagen');
const { capasVisibles, leerRgb, mezclarColores } = await import('./fondoModelo');

test('el muelle llega sin pasarse y da lo mismo a 60 y a 120 Hz', () => {
  const recorrer = (hz: number) => {
    let m = { valor: 0, velocidad: 0 };
    for (let i = 0; i < hz * .3; i++) { m = avanzarMuelle(m, 100, 1 / hz, .45); expect(m.valor).toBeLessThanOrEqual(100); }
    return m.valor;
  };
  expect(recorrer(60)).toBeCloseTo(recorrer(120), 6);
  expect(recorrer(60)).toBeGreaterThan(85);
  expect(avanzarMuelle({ valor: 3, velocidad: 9 }, 7, .01, 0)).toEqual({ valor: 7, velocidad: 0 });
});

test('cambiar el destino conserva la velocidad', () => {
  let m = { valor: 0, velocidad: 0 };
  for (let i = 0; i < 6; i++) m = avanzarMuelle(m, 100, 1 / 60, .45);
  const siguiente = avanzarMuelle(m, -100, 1 / 1000, .45);
  expect(siguiente.valor).toBeGreaterThan(m.valor);
});

test('el avance del scroll queda entre 0 y 1', () => {
  const desde = scrollEn([0, 1], 1000, 400, 800), hasta = scrollEn([1, 0], 1000, 400, 800);
  expect([desde, hasta]).toEqual([200, 1400]);
  expect([0, 200, 800, 1400, 9000].map(p => progresoEntre(p, desde, hasta))).toEqual([0, 0, .5, 1, 1]);
  expect(progresoEntre(5, 5, 5)).toBe(1);
});

test('la miniatura crece con escala pareja y recorta solo lo que sobra', () => {
  const pose = poseDesde({ left: 0, top: 0, width: 100, height: 100 }, { left: 0, top: 0, width: 400, height: 200 })!;
  expect(pose.transform).toBe('translate(-150px, -50px) scale(0.5)');
  expect(pose.clipPath).toBe('inset(0px 100px 0px 100px round 0px)');
  expect(poseDesde({ left: 0, top: 0, width: 0, height: 0 }, { left: 0, top: 0, width: 4, height: 2 })).toBeUndefined();
});

test('la tinta mezcla solo las secciones que ya entraron', () => {
  const colores = [leerRgb('rgb(0, 0, 0)')!, leerRgb('rgba(200, 100, 50, 1)')!, leerRgb('rgb(10 20 30)')!];
  expect(mezclarColores(colores, [1, 0, 0])).toBe('rgb(0, 0, 0)');
  expect(mezclarColores(colores, [1, .5, 0])).toBe('rgb(100, 50, 25)');
  expect(mezclarColores(colores, [1, 1, 1])).toBe('rgb(10, 20, 30)');
  expect(leerRgb('nada')).toBeUndefined();
});

test('las capas tapadas o transparentes no se dibujan', () => {
  expect(capasVisibles([1, 0, 0])).toEqual([true, false, false]);
  expect(capasVisibles([1, .4, 0])).toEqual([true, true, false]);
  expect(capasVisibles([1, 1, .4])).toEqual([false, true, true]);
});
