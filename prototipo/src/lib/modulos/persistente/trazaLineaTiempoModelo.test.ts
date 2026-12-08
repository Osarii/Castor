import { expect, test } from 'bun:test';
import { ventanaTraza } from '$lib/ui/trazaTiempo';
import { AcumuladorTraza, type SpanTraza } from './trazaModelo';
import { aplanarTraza, barraTraza, construirTraza, escalaTraza, incluirPasoVivo, marcasDeRegla, tiempoInterpolado, tramoVisible } from './trazaLineaTiempoModelo';

test('revela los tramos hasta el cabezal y conserva los eventos puntuales', () => {
  expect(tramoVisible(300, 500, 100)).toEqual({ punto: false, visible: false, avance: 0 });
  expect(tramoVisible(300, 500, 350)).toEqual({ punto: false, visible: true, avance: .25 });
  expect(tramoVisible(300, 500, 800)).toEqual({ punto: false, visible: true, avance: 1 });
  expect(tramoVisible(400, 400, 399)).toEqual({ punto: true, visible: false, avance: 0 });
  expect(tramoVisible(400, 400, 400)).toEqual({ punto: true, visible: true, avance: 1 });
  expect(tiempoInterpolado(400, 800, .5)).toBe(600);
  expect(tiempoInterpolado(undefined, 800, .5)).toBe(800);
});

function span(id: string, datos: Partial<SpanTraza> = {}): SpanTraza {
  return { id, start: 0, end: 1000, status: 'ok', kind: 'tool', label: id, ...datos };
}

test('una corrida vacía tiene un eje de duración cero y ninguna fila', () => {
  const traza = construirTraza([]);
  expect(traza.filas).toEqual([]);
  expect(escalaTraza(traza, 3000)).toMatchObject({ inicio: 0, fin: 0, total: 0 });
  expect(marcasDeRegla(0, 220)).toEqual([{ tiempo: 0, posicion: 0 }]);
});

test('una sola fila fija el inicio y el fin y ocupa el ancho completo', () => {
  const paso = span('a', { start: 40, end: 1040 });
  const escala = escalaTraza(construirTraza([paso]), undefined);
  expect(escala).toMatchObject({ inicio: 40, fin: 1040, total: 1000, estado: 'Terminada' });
  expect(barraTraza(paso, escala, 1040)).toEqual({ duracion: 1000, posicion: 0, ancho: 100, futura: false });
});

test('conserva hijos anidados, padres ausentes y reintentos al plegar', () => {
  const retry = span('retry', { parentId: 'hijo', attempt: 2 });
  const { filas } = construirTraza([retry, span('raiz'), span('hijo', { parentId: 'raiz' }), span('suelto', { parentId: 'ausente' })]);
  expect(filas.map(f => [f.span.id, f.nivel, f.hijos])).toEqual([
    ['raiz', 0, true], ['hijo', 1, true], ['retry', 2, false], ['suelto', 0, false],
  ]);
  expect(filas[2].span).toBe(retry);
  expect(filas.map(fila => [fila.posicion, fila.grupo.cantidad])).toEqual([[1, 2], [1, 1], [1, 1], [2, 2]]);
  expect(aplanarTraza(filas, new Set(['hijo'])).map(f => f.span.id)).toEqual(['raiz', 'hijo', 'suelto']);
  expect(aplanarTraza(filas, new Set(['raiz'])).map(f => f.span.id)).toEqual(['raiz', 'suelto']);
});

test('la barra en curso llega hasta ahora y solo atenúa pasos que comienzan después del cabezal', () => {
  const paso = span('a', { start: 1000, end: 1200, status: 'running' });
  const traza = construirTraza([span('inicio'), paso, span('error', { start: 2000, end: 2000, status: 'error' })]);
  const escala = escalaTraza(traza, 4000);
  expect(escala.estado).toBe('En curso');
  expect(barraTraza(paso, escala, 500)).toEqual({ duracion: 3000, posicion: 25, ancho: 75, futura: true });
  expect(barraTraza(paso, escala, 1000).futura).toBe(false);
  const final = escalaTraza(traza, undefined);
  expect(final.estado).toBe('Con error');
  expect(barraTraza(paso, final, 2000).duracion).toBe(200);
  expect(escalaTraza(construirTraza([paso]), undefined, 'Con error').estado).toBe('Con error');
  expect(escalaTraza(traza, undefined, 'Terminada').estado).toBe('Terminada');
});

test('recorta un fin anterior al inicio y distribuye menos marcas en una regla angosta', () => {
  const paso = span('a', { start: 2000, end: 1000 });
  const escala = escalaTraza(construirTraza([paso]), undefined);
  expect(escala.total).toBe(0);
  expect(barraTraza(paso, escala, 2000)).toMatchObject({ duracion: 0, ancho: 0 });
  expect(marcasDeRegla(100_000, 220).map(marca => marca.tiempo)).toEqual([0, 60_000]);
  expect(marcasDeRegla(100_000, 440).map(marca => marca.tiempo)).toEqual([0, 30_000, 60_000, 90_000]);
});

test('la preparación existe antes del primer evento y su cierre conserva la duración real', () => {
  const inicio_ms = 1000;
  const vivos = incluirPasoVivo([], { tipo: 'dependencias', inicio_ms, agente: null, rol: null });
  expect(vivos[0]).toMatchObject({ label: 'Instalando las dependencias', start: 0, status: 'running' });
  const acumulador = new AcumuladorTraza();
  acumulador.agregar([{ id: 'etapa', ts: 3000, duracion_ms: 2000, tipo: 'etapa', titulo: 'Dependencias instaladas', fallo: false, en_curso: false }]);
  const registrados = acumulador.instantanea();
  expect(incluirPasoVivo(registrados, null)).toBe(registrados);
  expect(registrados).toHaveLength(1);
  expect(registrados[0]).toMatchObject({ label: 'Dependencias instaladas', start: -2000, end: 0, status: 'ok' });
});

test('la invocación activa amplía la fila del agente sin duplicarla', () => {
  const vivo = { tipo: 'invocacion', inicio_ms: 2000, agente: 'claude', rol: 'auditor' };
  const paso = span('agente', { start: 500, kind: 'agent', status: 'running', agente: { nombre: 'Claude', rol: 'auditor' } });
  expect(incluirPasoVivo([paso], vivo, 1800)).toEqual([{ ...paso, start: 200 }]);
  const cerrado = [{ ...paso, status: 'error' } as const];
  expect(incluirPasoVivo(cerrado, vivo, 1800)).toBe(cerrado);
});

test('la ventana de filas sigue acotada al desplazarse por una corrida larga', () => {
  const filas = construirTraza(Array.from({ length: 400 }, (_, i) => span(String(i)))).filas;
  const ventana = ventanaTraza(filas.length, 300 * 24, 240, 24);
  expect(filas.slice(ventana.desde, ventana.hasta).map(f => f.span.id)).toHaveLength(18);
  expect(ventana.arriba).toBe(296 * 24);
  expect(ventana.abajo).toBe(86 * 24);
});
