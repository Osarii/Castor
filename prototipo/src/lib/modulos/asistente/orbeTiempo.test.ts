import { expect, test } from 'bun:test';
import { faseOrbe } from './orbeTiempo';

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
