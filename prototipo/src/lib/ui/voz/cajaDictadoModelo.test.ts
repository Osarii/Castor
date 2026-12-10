import { expect, test } from 'bun:test';
import { makeTimeline, palabraEn, phaseAt, resolver, stopEarly, vuelo } from './dictadoModelo';
import {
  crearParticulasPalabra,
  duracionAnimacionCaja,
  enModoCaja,
  envolventeMonticulo,
  estadoPalabra,
  etiquetaBotonDictado,
  formaMonticulo,
  formatoTiempo,
  puntoCurva,
  textoEstadoCaja,
  timelineCaja,
  unirTextoDictado,
} from './cajaDictadoModelo';

test('identifica cuándo la caja entra en modo dictado y sus textos accesibles', () => {
  expect(enModoCaja('reposo')).toBe(false);
  expect(enModoCaja('oferta')).toBe(false);
  expect(enModoCaja('descargando')).toBe(false);
  expect(enModoCaja('abriendo')).toBe(true);
  expect(enModoCaja('escuchando')).toBe(true);
  expect(enModoCaja('transcribiendo')).toBe(true);
  expect(enModoCaja('listo')).toBe(true);

  expect(etiquetaBotonDictado('reposo')).toBe('Dictar con el micrófono');
  expect(etiquetaBotonDictado('escuchando')).toBe('Detener dictado');
  expect(etiquetaBotonDictado('transcribiendo')).toBe('Transcribiendo dictado');

  expect(formatoTiempo(0)).toBe('0:00');
  expect(formatoTiempo(2)).toBe('0:02');
  expect(formatoTiempo(65)).toBe('1:00');
  expect(textoEstadoCaja('escuchando', 12)).toBe('0:12');
  expect(textoEstadoCaja('transcribiendo', 12)).toBe('Transcribiendo…');
  expect(textoEstadoCaja('reposo', 0)).toBe('');
});

test('conserva texto previo al unir palabras nuevas', () => {
  expect(unirTextoDictado('', 'Hola mundo')).toBe('Hola mundo');
  expect(unirTextoDictado('Borrador   ', 'nuevo texto')).toBe('Borrador nuevo texto');
  expect(unirTextoDictado('Solo previo', '   ')).toBe('Solo previo');
});

test('programa palabras pronto tras recibir la transcripción sin romper timeline', () => {
  const grabacion = stopEarly(makeTimeline(1_000), 2_500);
  const t = timelineCaja(grabacion, 3_000, 3);
  expect(palabraEn(t, 0)).toBe(3_140);
  expect(phaseAt(t, 3_000)).toBe('resolviendo');
  expect(duracionAnimacionCaja(t, 3, true, 3_000)).toBe(360);
  expect(duracionAnimacionCaja(t, 3, false, 3_000)).toBeGreaterThan(vuelo + resolver);
});

test('anima cada palabra solo con opacidad y desplazamiento Y, respetando movimiento reducido', () => {
  const inicio = 1_000;
  expect(estadoPalabra(inicio, inicio, false)).toEqual({ opacidad: 0, desplazamientoY: 4 });
  const mitad = estadoPalabra(inicio + vuelo + resolver / 2 - 100, inicio, false);
  expect(mitad.opacidad).toBeGreaterThan(0.25);
  expect(mitad.opacidad).toBeLessThan(1);
  expect(mitad.desplazamientoY).toBeGreaterThan(0);
  expect(mitad.desplazamientoY).toBeLessThan(4);
  expect(estadoPalabra(inicio + vuelo + resolver, inicio, false)).toEqual({ opacidad: 1, desplazamientoY: 0 });

  const reducidoInicio = estadoPalabra(inicio, inicio, true);
  expect(reducidoInicio.desplazamientoY).toBe(0);
  expect(estadoPalabra(inicio + resolver, inicio, true)).toEqual({ opacidad: 1, desplazamientoY: 0 });
});

test('genera partículas que parten del montículo y aterrizan en el destino de la palabra', () => {
  const destino = { x: 24, y: 18, ancho: 60, alto: 20 };
  const particulas = crearParticulasPalabra(0, 1_000, destino, 200, 110, 400, 6, 'glyph', () => 0.5);
  expect(particulas.length).toBeGreaterThan(10);
  expect(particulas.length).toBeLessThanOrEqual(24);
  const p = particulas[0];
  expect(puntoCurva(p, 0)).toEqual([p.x0, p.y0]);
  const [fx, fy] = puntoCurva(p, 1);
  expect(fx).toBeCloseTo(p.x1, 5);
  expect(fy).toBeCloseTo(p.y1, 5);
  expect(fx).toBeGreaterThanOrEqual(destino.x);
  expect(fx).toBeLessThanOrEqual(destino.x + destino.ancho);
});

test('calcula la envolvente y forma del montículo con nivel real y modo quieto', () => {
  const grabacion = makeTimeline(0, 5_000);
  expect(envolventeMonticulo('escuchando', 0, grabacion, 6_000)).toBe(0);
  expect(envolventeMonticulo('escuchando', 500, grabacion, 6_000)).toBe(1);
  expect(envolventeMonticulo('transcribiendo', 6_000, grabacion, 6_500)).toBeCloseTo(0.28, 2);
  expect(envolventeMonticulo('listo', 7_000, grabacion, 6_500)).toBe(0);

  const centroBajo = formaMonticulo(208, 400, 1, false, 0);
  const centroAlto = formaMonticulo(208, 400, 1, false, 1);
  expect(centroAlto).toBeGreaterThan(centroBajo);
  expect(formaMonticulo(208, 400, 1, true, 1)).toBeGreaterThan(0);
});
