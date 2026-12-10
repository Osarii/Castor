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

test('en reposo el orbe sigue girando, a la mitad de cuadros por segundo', async () => {
  const { fpsOrbe, FPS_ORBE } = await import('./orbeModelo');
  const { cuadrosOrbe } = await import('./cuadrosOrbe');
  expect(estilosOrbe.reposo.limite).toBe(Infinity);
  expect(fpsOrbe('reposo')).toBe(FPS_ORBE / 2);
  expect(fpsOrbe('pensando')).toBe(FPS_ORBE);
  let pintados = 0;
  const cuadros = cuadrosOrbe(estilosOrbe.reposo.limite, () => { pintados++; }, fpsOrbe('reposo'));
  // Diez segundos simulados a 60 Hz: sigue animando y pinta ~12 cuadros por segundo.
  let animando = true;
  for (let ms = 0; ms <= 10_000; ms += 1000 / 60) animando = cuadros.cuadro(ms, false);
  expect(animando).toBe(true);
  expect(pintados).toBeGreaterThan(100);
  expect(pintados).toBeLessThan(130);
});
