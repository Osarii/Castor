import { expect, test, spyOn } from 'bun:test';
import { Dictado, type Voz, type PuenteVoz } from './voz';

const reposo: Voz = { estado: 'reposo', texto: '', error: '' };
const escuchando: Voz = { ...reposo, estado: 'escuchando' };
const turno = async () => { await Promise.resolve(); await Promise.resolve(); };

test('no abre voz al crear; pulsar prepara, soltar entrega texto editable una vez', async () => {
  const llamadas: string[] = [], vistos: [Voz, boolean][] = [];
  const d = new Dictado(async op => {
    llamadas.push(op);
    return op === 'detener' ? { ...reposo, texto: 'Abre proyectos' } : escuchando;
  }, (v, fin) => vistos.push([v, fin]));
  expect(llamadas).toEqual([]);
  d.iniciar(false); d.iniciar(false);
  expect(vistos[0][0].estado).toBe('preparando');
  await turno();
  expect(vistos.at(-1)?.[0].estado).toBe('escuchando');
  await d.detener(); await d.detener();
  expect(llamadas).toEqual(['iniciar', 'detener']);
  expect(vistos.at(-1)).toEqual([{ ...reposo, texto: 'Abre proyectos' }, true]);
  expect(d.activo).toBe(false);
  await d.detener(true);
  expect(llamadas.at(-1)).toBe('cancelar'); // Al cerrar también borra el último texto del puente.
});

test('cancelar u ocultar descarta el dictado y las respuestas tardías', async () => {
  let resolver!: (v: Voz) => void;
  const vistos: Voz[] = [];
  const d = new Dictado(op => op === 'iniciar' ? new Promise(resolve => resolver = resolve) : Promise.resolve({ ...reposo, texto: 'descartar' }), v => vistos.push(v));
  d.iniciar(false);
  await d.detener(true);
  resolver(escuchando); await turno();
  expect(d.activo).toBe(false);
  expect(vistos.map(v => v.estado)).toEqual(['preparando', 'reposo']);
  expect(vistos.some(v => v.texto)).toBe(false);
});

test('el consentimiento y la denegación detienen el sondeo; la aceptación se pasa explícitamente', async () => {
  const aceptaciones: boolean[] = [], vistos: Voz[] = [];
  const d = new Dictado(async (_, __, aceptar) => {
    aceptaciones.push(aceptar);
    return aceptar ? { ...reposo, error: 'Permiso denegado' } : { ...reposo, estado: 'consentimiento' };
  }, v => vistos.push(v));
  d.iniciar(false); await turno();
  expect(d.activo).toBe(false);
  expect(vistos.at(-1)?.estado).toBe('consentimiento');
  d.iniciar(true); await turno();
  expect(d.activo).toBe(false);
  expect(vistos.at(-1)?.error).toBe('Permiso denegado');
  expect(aceptaciones).toEqual([false, true]);
});

test('un error de transporte intenta cerrar el micrófono', async () => {
  const llamadas: string[] = [], vistos: Voz[] = [];
  const puente: PuenteVoz = async op => { llamadas.push(op); if (op === 'iniciar') throw new Error('Fallo'); return reposo; };
  const d = new Dictado(puente, v => vistos.push(v));
  d.iniciar(false); await turno();
  expect(llamadas).toEqual(['iniciar', 'cancelar']);
  expect(d.activo).toBe(false);
  expect(vistos.at(-1)?.error).toContain('Fallo');
});

test('al soltar espera las últimas palabras sin volver a iniciar captura', async () => {
  let sondear!: () => void;
  const reloj = spyOn(globalThis, 'setTimeout').mockImplementation(((fn: () => void, ms: number) => {
    if (ms === 150) sondear = fn;
    return 0;
  }) as typeof setTimeout);
  try {
    const llamadas: string[] = [], finales: string[] = [];
    const d = new Dictado(async op => {
      llamadas.push(op);
      if (op === 'iniciar') return escuchando;
      if (op === 'detener') return { ...reposo, estado: 'transcribiendo' };
      return { ...reposo, texto: 'Las últimas palabras' };
    }, (v, fin) => { if (fin) finales.push(v.texto); });
    d.iniciar(false); await turno(); await d.detener();
    expect(d.activo).toBe(true);
    expect(finales).toEqual([]);
    sondear(); await turno();
    expect(llamadas).toEqual(['iniciar', 'detener', 'estado']);
    expect(finales).toEqual(['Las últimas palabras']);
    expect(d.activo).toBe(false);
  } finally { reloj.mockRestore(); }
});

test('el límite de 30 segundos detiene una captura activa', async () => {
  let vencer!: () => void;
  const reloj = spyOn(globalThis, 'setTimeout').mockImplementation(((fn: () => void, ms: number) => {
    if (ms === 30_000) vencer = fn;
    return 0;
  }) as typeof setTimeout);
  try {
    const llamadas: string[] = [];
    const d = new Dictado(async op => { llamadas.push(op); return op === 'detener' ? reposo : escuchando; }, () => {});
    d.iniciar(false); await turno(); vencer(); await turno();
    expect(d.activo).toBe(false);
    expect(llamadas).toEqual(['iniciar', 'detener']);
  } finally { reloj.mockRestore(); }
});
