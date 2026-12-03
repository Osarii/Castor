import { expect, test } from 'bun:test';
import { ASSEMBLE, CONDENSE, RESOLVE, R_IN, R_OUT, R_RESOLVE, R_UNFOLD, T, UNFOLD,
  cubicBezier, faseOrbe, launch, muestra, play, sleep } from './orbeTiempo';

test('el easing conserva extremos y resuelve la posición en x', () => {
  const lineal = cubicBezier(.25, .25, .75, .75);
  expect(lineal(-1)).toBe(0);
  expect(lineal(.25)).toBeCloseTo(.25, 5);
  expect(lineal(2)).toBe(1);
  expect(cubicBezier(.22, 1, .36, 1)(.5)).toBeGreaterThan(.8);
});

test('las pistas usan el ancho del contenedor y alcanzan sus destinos', () => {
  expect(muestra(launch(380, 48, 1), 0)).toEqual({ formulario: 1 });
  expect(muestra(launch(380, 48, 1), 340)).toEqual({ formulario: 0, ancho: 48, bola: 1 });
  expect(muestra(ASSEMBLE, 520)).toMatchObject({ orbK: 1, orbAlpha: 1, bola: 0 });
  expect(muestra(RESOLVE, 420)).toMatchObject({ orbSweep: 1 });
  expect(muestra(CONDENSE, 340)).toMatchObject({ orbK: 0, orbAlpha: 0, bola: 1 });
  expect(muestra(UNFOLD(48, 340), 400)).toMatchObject({ ancho: 340, bola: 0, tarjeta: 1 });
  expect(muestra([T('opacidad', 0, 1, 0, 100), T('opacidad', 1, 0, 100, 200)], 100)).toEqual({ opacidad: 1 });
  expect(muestra([...R_OUT(1, 0, 0), ...R_IN], 180)).toEqual({ formulario: 0, bola: 0, tarjeta: 0, orbAlpha: 1, rotulo: 1 });
  expect(muestra(R_RESOLVE, 0)).toEqual({ orbSweep: 1 });
  expect(muestra(R_UNFOLD, 180)).toEqual({ tarjeta: 1 });
});

test('el borrador pasa a bola, la consulta real a orbe y la respuesta a tarjeta', () => {
  expect(faseOrbe(false, 'reposo', '', false)).toBe('reposo');
  expect(faseOrbe(true, 'reposo', '', true)).toBe('bola');
  expect(faseOrbe(true, 'leyendo', '', false)).toBe('reposo');
  for (const estado of ['comprobando', 'pensando', 'ejecutando'] as const)
    expect(faseOrbe(true, estado, '', false)).toBe('orbe');
  for (const estado of ['listo', 'esperando'] as const)
    expect(faseOrbe(true, estado, 'Ya quedó.', false)).toBe('tarjeta');
  expect(faseOrbe(true, 'error', 'Ya quedó.', true)).toBe('reposo');
  expect(faseOrbe(false, 'listo', 'Ya quedó.', false)).toBe('reposo');
});

test('un aborto interrumpe las esperas y evita que la pista vuelva a pintar', async () => {
  const control = new AbortController();
  const espera = sleep(5000, control.signal);
  control.abort();
  await espera;
  let pinturas = 0;
  await play(ASSEMBLE, control.signal, () => pinturas++);
  expect(pinturas).toBe(0);
});
