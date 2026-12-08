import { expect, test } from 'bun:test';
import { agruparTrazaHumana, archivoAmigable, formatoReproduccion, mensajeDeTraza, tiempoReproducido } from './trazaHumanaModelo';
import { AcumuladorTraza, type SpanTraza } from './trazaModelo';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';

const archivo = 'frontend/src/Marketplace.tsx';
const script = 'scripts/verify-marketplace-ui.mjs';
function span(id: string, datos: Partial<SpanTraza>): SpanTraza {
  return { id, label: '', start: 0, end: 0, kind: 'io', status: 'ok', ...datos };
}

test('agrupa la corrida de supervisor, resumen e implementación con los mensajes como resumen', () => {
  const spans = [
    span('inicio', { label: 'Recolección de evidencia inicial' }),
    span('plan', { kind: 'agent', agente: { nombre: 'Claude', rol: 'supervisor' }, end: 1000 }),
    span('cambio1', { parentId: 'plan', label: 'Editó un archivo', rutas: [archivo], start: 50, end: 9999 }),
    span('cambio2', { parentId: 'plan', label: 'Editó un archivo', rutas: [script], start: 500 }),
    span('plan-listo', { parentId: 'plan', label: 'Mensaje del agente', start: 650, crudo: '**Revisé el alcance y preparé el plan.**' }),
    span('resumen', { kind: 'agent', agente: { nombre: 'Claude', rol: 'redactor' }, start: 1000, end: 2100 }),
    span('implementacion', { kind: 'agent', agente: { nombre: 'Codex', rol: 'implementador' }, start: 2200, end: 4200, status: 'running' }),
    span('lee', { parentId: 'implementacion', label: 'Leyó un archivo', rutas: [script], start: 2500, end: 81000 }),
    span('lee-de-nuevo', { parentId: 'implementacion', label: 'Leyó un archivo', rutas: [script, archivo], start: 2700 }),
    span('piensa', { parentId: 'implementacion', label: 'Razonó', kind: 'model', start: 2900 }),
    span('editando', { parentId: 'implementacion', label: 'Editó un archivo', rutas: [archivo], start: 3000 }),
  ];
  const hitos = agruparTrazaHumana(spans, true);
  expect(hitos.filter(hito => !hito.parentId).map(hito => hito.label)).toEqual([
    'Claude planificó la fase', 'Claude resumió el trabajo', 'Codex está haciendo los cambios',
  ]);
  expect(hitos[0]).toMatchObject({ resumen: 'Revisé el alcance y preparé el plan.', end: 1000 });
  expect(hitos[1]).toMatchObject({ label: 'Cambió 2 archivos', archivos: ['Marketplace', 'Verify marketplace ui'] });
  const lecturas = hitos.find(hito => hito.label === 'Revisó 2 archivos');
  expect(lecturas?.marcas.map(({ start, end }) => [start, end])).toEqual([[2500, 2500], [2700, 2700]]);
  expect(hitos.some(hito => hito.label === 'Pensó el enfoque')).toBe(true);
  expect(hitos.filter(hito => hito.parentId).every(hito => hito.agente === undefined)).toBe(true);
  expect(agruparTrazaHumana(spans.map(s => s.id === 'implementacion' ? { ...s, status: 'ok' } : s), false)
    .some(h => h.label === 'Codex hizo los cambios')).toBe(true);
});

test('resume el intento de interfaz, conserva sus tres intervalos y traduce los fallos', () => {
  const agente = { nombre: 'Codex', rol: 'implementador' } as const;
  const comando = '/bin/zsh -lc "rtk npm run verify:marketplace-ui"';
  const salida = "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'playwright' imported from /Users/alguien/Library/Proyecto/scripts/verify.mjs";
  const primera = span('anterior', { kind: 'agent', agente, status: 'error', end: 2000 });
  const actual = span('actual', { kind: 'agent', agente, status: 'running', start: 2500, end: 8000 });
  const registros = [
    primera, actual,
    ...[4000, 5000, 6000].map((start, i) => span('prueba' + i, {
      parentId: actual.id, kind: 'tool', start, end: start + 100, comando, salida, status: 'error',
    })),
    span('compila', { parentId: actual.id, kind: 'tool', start: 7100, end: 7200, comando: 'bun run build',
      salida: 'sh: vite: command not found', status: 'error' }),
  ];
  const [etapa, prueba, compilacion] = agruparTrazaHumana(registros, true);
  expect(etapa).toMatchObject({ label: 'Codex está haciendo los cambios', attempt: 2, start: 0, end: 8000, status: 'running' });
  expect(prueba).toMatchObject({ label: 'Probó la verificación de la interfaz', status: 'error', attempt: 3, registros: ['prueba2', 'prueba1', 'prueba0'] });
  expect(prueba.fallo).toContain('falta una herramienta o librería: Playwright');
  expect(prueba.marcas.map(({ start, end }) => [start, end])).toEqual([[4000, 4100], [5000, 5100], [6000, 6100]]);
  expect(compilacion).toMatchObject({ label: 'Intentó compilar la app', status: 'error' });
  expect(compilacion.fallo).toContain('Falta un programa: vite');
  for (const hito of [etapa, prueba, compilacion]) {
    expect([hito.label, hito.resumen, hito.fallo, ...hito.archivos].join(' ')).not.toMatch(/[/\\]|\b[A-Z]+_[A-Z_]+\b|exit=|«[^»]*[/\\]/);
  }
});

test('conserva un inicio y fin explícitos y deja puntuales los eventos sin duración propia', () => {
  const acumulador = new AcumuladorTraza();
  const registro = (id: string, tipo: string, ts: number, valores: Partial<PasoActividadRust> = {}): PasoActividadRust =>
    ({ id, tipo, ts, titulo: 'codex · implementador', en_curso: false, fallo: false, ...valores });
  acumulador.agregar([
    registro('inicio', 'inicio', 1000),
    registro('lectura', 'lectura', 1010, { ruta: script }),
    registro('mensaje', 'salida', 1050, { cuerpo: 'Revisé las pantallas.' }),
    registro('edicion', 'edicion', 2000, { ruta: archivo, duracion_ms: 80 }),
    registro('prueba', 'comando', 3500, { comando: 'bun test', duracion_ms: 600 }),
    registro('fin', 'fin', 5000, { codigo_salida: 0 }),
  ]);
  const hitos = agruparTrazaHumana(acumulador.instantanea(), false);
  const intervalos = hitos.slice(1).map(hito => hito.marcas.map(({ start, end }) => [start, end]));
  expect(intervalos).toEqual([[[10, 10]], [[920, 1000]], [[1900, 2500]]]);
  expect(hitos[0].resumen).toBe('Revisé las pantallas.');
});

test('el resumen de arranque persistido por Fiber queda como etapa terminada con autor y texto', () => {
  const acumulador = new AcumuladorTraza();
  acumulador.agregar([{
    id: 'arranque', tipo: 'arranque_fase', ts: 1000, titulo: 'Resumen de arranque', agente: 'claude', rol: 'supervisor',
    cuerpo: 'El plan incluye una revisión de la interfaz.', fallo: false, en_curso: false,
  }]);
  expect(agruparTrazaHumana(acumulador.instantanea(), true)).toMatchObject([{
    label: 'Claude resumió el trabajo', resumen: 'El plan incluye una revisión de la interfaz.', status: 'ok', start: 0, end: 0,
  }]);
});

test('Evidencia conserva toda la salida entregada por el motor para la acción enlazada', () => {
  const acumulador = new AcumuladorTraza(true);
  const cuerpo = 'comienzo\n' + 'detalle\n'.repeat(500) + 'fin';
  acumulador.agregar([{
    id: 'prueba', tipo: 'comando', titulo: 'codex · implementador', comando: 'bun test',
    cuerpo, fallo: true, en_curso: false, codigo_salida: 1,
  }]);
  expect(acumulador.instantanea()[1]).toMatchObject({ comando: 'bun test', salida: cuerpo });
});

test('da nombres amistosos y conserva solo prosa utilizable del mensaje', () => {
  expect(archivoAmigable(archivo)).toBe('Marketplace');
  expect(archivoAmigable(script)).toBe('Verify marketplace ui');
  expect(archivoAmigable('C:\\proyecto\\vistas\\miPantallaPrincipal.svelte')).toBe('Mi pantalla principal');
  expect(mensajeDeTraza('## Resultado\n**La pantalla quedó lista.**\n'
    + 'Revisé frontend/src/Marketplace.tsx.\nLa prueba salió con TEST_SANDBOX_CANARY_FAILED.\n'
    + 'Ejecuté bun test para revisar la app.\nThe work is complete.\nLa navegación se puede usar con teclado.'))
    .toBe('La pantalla quedó lista. La navegación se puede usar con teclado.');
});

test('reproduce las corridas cortas a velocidad real y las largas en ocho segundos', () => {
  expect(tiempoReproducido(0, 3100, 6000)).toBe(3100);
  expect(tiempoReproducido(0, 4000, 120_000)).toBe(60_000);
  expect(tiempoReproducido(45_000, 1000, 120_000)).toBe(60_000);
  expect(tiempoReproducido(110_000, 1000, 120_000)).toBe(120_000);
  expect(tiempoReproducido(0, -2, 9000)).toBe(0);
  expect(formatoReproduccion(6400)).toBe('6,4 s');
});
