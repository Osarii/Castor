import { expect, test } from 'bun:test';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { INTERVALO_ACTIVIDAD_MS, LIMITE_LLAMADAS_FASE, TrazaFase, puedeConsultarActividad } from './trazaFase';

const ejecutor = 'codex · ejecutor';
const auditor = 'claude · auditor';
const verificador = 'agy · verificador';
const codex = { nombre: 'Codex', rol: 'ejecutor' } as const;
const claude = { nombre: 'Claude', rol: 'auditor' } as const;
const antigravity = { nombre: 'Antigravity', rol: 'verificador' } as const;
const paso = (ts: number | undefined, campos: Partial<PasoActividadRust> = {}): PasoActividadRust => ({
  id: String(ts), ts, titulo: ejecutor, tipo: 'salida', en_curso: true, fallo: false, ...campos,
});
const evento = (ts: number, datos: object, titulo = ejecutor) =>
  paso(ts, { cuerpo: JSON.stringify(datos), titulo });
const fin = (ts: number, titulo = ejecutor, campos: Partial<PasoActividadRust> = {}) =>
  paso(ts, { titulo, tipo: 'fin', en_curso: false, codigo_salida: 0, ...campos });
const inicioTurno = { type: 'turn.started' };
const finTurno = { type: 'turn.completed', usage: { input_tokens: 12, cached_input_tokens: 4, output_tokens: 3 } };

test('una etapa previa aparece como hito y no cuenta como agente ni como uso parcial', () => {
  const fase = new TrazaFase();
  fase.agregar([paso(1000, { tipo: 'etapa', titulo: 'Copia de trabajo preparada', en_curso: false, duracion_ms: 320 })]);
  expect(fase.instantanea(true, 2000)).toMatchObject({
    agentes: [], tokensParciales: false,
    llamadas: [{ resumen: 'Copia de trabajo preparada', duracion: 320, estado: 'Terminó' }],
  });
});

test('una corrida agrupa ejecutor, auditor y verificador en su fase y filtra lecturas, ediciones y comandos', () => {
  const fase = new TrazaFase();
  const otraFase = new TrazaFase();
  fase.agregar([
    evento(1000, inicioTurno),
    evento(1100, { type: 'item.completed', item: { type: 'command_execution', command: 'bun test' } }),
    evento(1200, { type: 'item.completed', item: { type: 'reasoning', text: 'plan' } }),
    paso(1300, { tipo: 'archivo', ruta: 'archivo.ts', cuerpo_tipo: 'diff' }),
    paso(1350, { tipo: 'lectura', ruta: 'README.md', titulo: 'Lectura' }),
    evento(1500, finTurno),
    evento(1501, finTurno),
    evento(1600, inicioTurno),
    evento(2000, finTurno),
    fin(2300),
  ]);
  fase.agregar([
    evento(3000, { type: 'system', subtype: 'init' }, auditor),
    evento(3100, { type: 'assistant', message: { content: [
      { type: 'tool_use', name: 'Read', id: 'lectura' },
      { type: 'tool_use', name: 'Task', id: 'sub', input: { description: 'Revisar cambios' } },
    ] } }, auditor),
    evento(3300, { type: 'user', message: { content: [
      { type: 'tool_result', tool_use_id: 'lectura' },
      { type: 'tool_result', tool_use_id: 'sub' },
    ] } }, auditor),
    evento(3500, { type: 'result', usage: { input_tokens: 8, output_tokens: 2, cache_read_input_tokens: 5 }, duration_ms: 480 }, auditor),
    fin(3600, auditor),
    evento(3700, { event: 'result', result: { status: 'SUCCESS', usage: { input_tokens: 5, output_tokens: 1 } } }, verificador),
    fin(3800, verificador, { duracion_ms: 110 }),
  ]);
  otraFase.agregar([fin(1900, auditor)]);
  const resumen = fase.instantanea(false, 9500);
  expect(resumen).toMatchObject({
    agentes: [codex, claude, antigravity],
    tokens: 51, tokensParciales: false, duracion: 2800, omitidas: 0,
  });
  expect(resumen.llamadas.map(({ agente, tokens, duracion }) => [agente, tokens, duracion])).toEqual([
    [codex, 30, 1300],
    [codex, 15, 500],
    [codex, 15, 400],
    [claude, 15, 480],
    [claude, undefined, 200],
    [antigravity, 6, 110],
  ]);
  expect(resumen.llamadas.map(llamada => llamada.resumen)).toEqual([
    'Ejecución de la fase', 'Turno del modelo', 'Turno del modelo',
    'Auditoría de la fase', 'Delegó una tarea («Revisar cambios»)', 'Verificación de la fase',
  ]);
  expect(resumen.llamadas[1].crudo).toContain('"type":"turn.completed"');
  expect(otraFase.instantanea(false, 9500)).toMatchObject({ agentes: [claude], tokens: undefined, duracion: undefined });
});

test('resume participaciones de archivos, unifica alias y conserva llamadas sin agente', () => {
  const fase = new TrazaFase();
  fase.agregar([
    paso(1000, { titulo: verificador, tipo: 'archivo' }),
    fin(2000, 'antigravity · verificador'),
    fin(2500, 'Registro'),
    fin(3000, 'claude · supervisor'),
    fin(3500, auditor),
  ]);
  const resumen = fase.instantanea(false, 4000);
  expect(resumen.agentes).toEqual([antigravity, { nombre: 'Claude', rol: 'supervisor' }, claude]);
  expect(resumen.llamadas[1].agente).toBeUndefined();
});

test('preserva tokens parciales, cero medido y llamadas sin hora de inicio', () => {
  const fase = new TrazaFase();
  fase.agregar([
    evento(1000, { type: 'turn.completed', usage: { input_tokens: 0, output_tokens: 0 } }),
    evento(1300, inicioTurno),
    evento(1400, { type: 'turn.failed' }),
    fin(1600),
    paso(undefined, { titulo: auditor, cuerpo: 'Procesando' }),
  ]);
  expect(fase.instantanea(true, 2000)).toMatchObject({ tokens: 0, tokensParciales: true, duracion: 1000 });
  const resumen = fase.instantanea(false, 2500);
  expect(resumen.duracion).toBe(600);
  expect(resumen.llamadas[1]).toMatchObject({ tokens: 0, duracion: undefined, estado: 'Terminó' });
  expect(resumen.llamadas[2]).toMatchObject({ tokens: undefined, duracion: 100, estado: 'Falló' });
  expect(resumen.llamadas[3]).toMatchObject({ tokens: undefined, duracion: undefined, estado: 'Sin cierre registrado' });
});

test('procesa 100 000 eventos incrementales con una consulta por segundo y un detalle acotado', () => {
  const fase = new TrazaFase();
  let ultimaConsulta = -Infinity;
  let lotes = 0;
  let eventosProcesados = 0;
  let totalMs = 0;
  let loteMaxMs = 0;
  const ruido = paso(1000, { cuerpo: '{"type":"item.completed","item":{"type":"file_change"}}' });
  for (let ahora = 0; ahora < INTERVALO_ACTIVIDAD_MS * 100; ahora += 20) {
    if (!puedeConsultarActividad(ahora, ultimaConsulta)) continue;
    ultimaConsulta = ahora;
    const ts = ahora + 1000;
    const nuevos = [
      evento(ts, inicioTurno),
      ...Array<PasoActividadRust>(997).fill({ ...ruido, ts }),
      evento(ts + 400, finTurno),
      fin(ts + 500),
    ];
    const comienzo = performance.now();
    fase.agregar(nuevos);
    expect(fase.instantanea(true, ts + 500).llamadas.length).toBeLessThanOrEqual(LIMITE_LLAMADAS_FASE);
    const ms = performance.now() - comienzo;
    totalMs += ms;
    loteMaxMs = Math.max(loteMaxMs, ms);
    lotes++;
    eventosProcesados += nuevos.length;
  }
  expect(puedeConsultarActividad(ultimaConsulta + INTERVALO_ACTIVIDAD_MS - 1, ultimaConsulta)).toBe(false);
  expect(puedeConsultarActividad(ultimaConsulta + INTERVALO_ACTIVIDAD_MS, ultimaConsulta)).toBe(true);
  expect(lotes).toBe(100);
  expect(eventosProcesados).toBe(100_000);
  expect(fase.instantanea(false, 110_000)).toMatchObject({
    agentes: [codex], tokens: 1500, duracion: 99_500, omitidas: 200 - LIMITE_LLAMADAS_FASE,
  });
  console.info(`Traza sintética: ${eventosProcesados} eventos en ${totalMs.toFixed(1)} ms, lote máximo ${loteMaxMs.toFixed(1)} ms.`);
});
