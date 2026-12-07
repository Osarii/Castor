import { expect, test } from 'bun:test';
import { clearSpan, errorMicrofono, makeTimeline, palabraEn, phaseAt, remuestrear, stopEarly } from './dictadoModelo';

test('promedia las muestras para bajar a 16 kHz sin aumentar la duración', () => {
  expect([...remuestrear(Float32Array.of(1, 0, -1, 1, 1, 1), 48_000)]).toEqual([0, 1]);
  const pcm = new Float32Array(44_100).fill(.25);
  const reducido = remuestrear(pcm, 44_100);
  expect(reducido.length).toBe(16_000);
  expect([...reducido].every(m => m === .25)).toBe(true);
  expect(remuestrear(pcm, 16_000)).toBe(pcm);
  expect([...remuestrear(Float32Array.of(.5), 8_000)]).toEqual([.5, .5]);
});

test('espera la transcripción real tras detener y respeta el tope', () => {
  const grabacion = makeTimeline(1_000);
  expect(grabacion.finGrabacion).toBe(61_000);
  expect(phaseAt(grabacion, 60_999)).toBe('escuchando');
  expect(phaseAt(stopEarly(grabacion, 1_300), 1_300)).toBe('transcribiendo');
  expect(stopEarly(grabacion, 80_000).finGrabacion).toBe(61_000);
  expect(phaseAt(makeTimeline(1_000, 1_300, 3_000), 3_000)).toBe('listo');
});

test('programa las palabras tras recibirlas y acota la secuencia en textos largos', () => {
  const t = makeTimeline(0, 750, 1_200, 2);
  expect(palabraEn(t, 0)).toBe(2_600);
  expect(palabraEn(t, 1)).toBe(2_900);
  expect(phaseAt(t, 4_019)).toBe('resolviendo');
  expect(phaseAt(t, 4_020)).toBe('listo');
  expect(makeTimeline(0, 750, 1200, 40).intervalo).toBe(60);
  expect(clearSpan(3)).toBe(440);
  expect(clearSpan(0)).toBe(0);
});

test('explica cómo habilitar un permiso denegado', () => {
  expect(errorMicrofono(new DOMException('', 'NotAllowedError'))).toContain('Privacidad y seguridad');
});
