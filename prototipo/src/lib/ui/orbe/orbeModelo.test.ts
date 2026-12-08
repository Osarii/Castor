import { expect, test } from 'bun:test';
import { estadoOrbe, estilosOrbe } from './orbeModelo';

const base = { estado: 'reposo', hayBorrador: false, yaRespondio: false } as const;

test('distingue dictado, error, aprobación y respuesta completada', () => {
  expect(estadoOrbe(base)).toBe('reposo');
  expect(estadoOrbe({ ...base, estado: 'error' })).toBe('error');
  expect(estadoOrbe({ ...base, estado: 'error', ultimaActividad: 'dictado' })).toBe('escuchando');
  expect(estadoOrbe({ ...base, hayBorrador: true, yaRespondio: true })).toBe('esperando');
  expect(estadoOrbe({ ...base, yaRespondio: true, ultimaActividad: 'texto' })).toBe('listo');
  expect(estilosOrbe.error.limite).toBe(0);
});

test('solo usa actividad observada durante una consulta', () => {
  const turno = { ...base, estado: 'pensando' } as const;
  expect(estadoOrbe(turno)).toBe('pensando');
  expect(estadoOrbe({ ...turno, ultimaActividad: 'razonamiento' })).toBe('razonando');
  expect(estadoOrbe({ ...turno, ultimaActividad: 'herramienta' })).toBe('herramienta');
  expect(estadoOrbe({ ...turno, ultimaActividad: 'resultado' })).toBe('resultado');
  expect(estadoOrbe({ ...turno, ultimaActividad: 'texto' })).toBe('escribiendo');
});
