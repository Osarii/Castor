import { expect, test } from 'bun:test';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { AcumuladorTraza, resumenTraza } from './trazaModelo';
import { agruparTrazaHumana } from './trazaHumanaModelo';

function salida(i: number, cuerpo: object | string, titulo = 'antigravity · supervisor'): PasoActividadRust {
  return { id: String(i), ts: 1_760_000_000_000 + i * 10, tipo: 'salida', titulo, fallo: false, en_curso: true,
    cuerpo: typeof cuerpo === 'string' ? cuerpo : JSON.stringify(cuerpo) };
}

function fin(i: number, titulo: string, codigo_salida = 0): PasoActividadRust {
  return { ...salida(i, '', titulo), tipo: 'fin', en_curso: false, codigo_salida };
}

test('la traza de fase muestra el recorte de salida como un paso propio', () => {
  const titulo = 'codex · implementer';
  const traza = new AcumuladorTraza();
  traza.agregar([{
    ...salida(1, '', titulo), tipo: 'recorte_salida', en_curso: false,
    comando: 'bun test', subtitulo: 'Codex omitió 151424 bytes al capturar la salida.',
  }, fin(2, titulo)]);
  const hitos = agruparTrazaHumana(traza.instantanea(), false);
  expect(hitos).toHaveLength(2);
  expect(hitos[1]).toMatchObject({
    parentId: hitos[0].id, label: 'Se recortó la salida de «bun test»',
    resumen: 'Codex omitió 151424 bytes al capturar la salida.', status: 'ok',
  });
});

test('171 actualizaciones de Antigravity producen tres pasos y una invocación', () => {
  const pasos = Array.from({ length: 171 }, (_, i) => salida(i, {
    event: 'step_update', step_update: { conversation_id: 'c-1', step_index: Math.floor(i / 57),
      step_type: ['planning', 'file_read', 'agent_response'][Math.floor(i / 57)], text_delta: i === 114 ? 'Revisé ' : i === 115 ? 'el archivo.' : '' },
  }));
  pasos.push(salida(171, { event: 'result', result: 'ok' }), fin(172, pasos[0].titulo));
  const incremental = new AcumuladorTraza();
  for (let i = 0; i < pasos.length; i += 13) {
    incremental.agregar(pasos.slice(i, i + 13));
    incremental.instantanea();
  }
  const traza = new AcumuladorTraza();
  traza.agregar(pasos);
  const spans = traza.instantanea();
  expect(incremental.instantanea()).toEqual(spans);
  expect(spans.map(s => [s.label, s.kind, s.status])).toEqual([
    ['Invocación del agente', 'agent', 'ok'], ['Planificó', 'model', 'ok'],
    ['Leyó archivo', 'io', 'ok'], ['Respondió', 'model', 'ok'],
  ]);
  expect(spans[3]).toMatchObject({ parentId: spans[0].id, detail: 'Revisé el archivo.', start: 1140, end: 1140 });
  expect(spans.every(s => s.agente?.nombre === 'Antigravity' && s.agente.rol === 'supervisor')).toBe(true);
  expect(resumenTraza(spans)).toBe('1 lectura');
});

test('Codex conserva fallos, atribuye reintentos y acumula el uso', () => {
  const titulo = 'codex · ejecutor';
  const comando = '/bin/zsh -lc "bun test src"';
  const item = (i: number, type: string, id: string, exit_code?: number) =>
    salida(i, { type, item: { id, type: 'command_execution', command: comando, exit_code } }, titulo);
  const traza = new AcumuladorTraza();
  traza.agregar([salida(0, { type: 'thread.started' }, titulo), salida(1, { type: 'turn.started' }, titulo)]);
  expect(traza.instantanea()).toEqual([]);
  traza.agregar([item(2, 'item.started', 'item_0'), item(3, 'item.updated', 'item_0'), item(4, 'item.completed', 'item_0', 1)]);
  const antes = traza.instantanea();
  expect(antes[1]).toMatchObject({ label: 'Ejecutó pruebas', status: 'error', start: 20, end: 40, detail: 'código 1 · bun test src' });
  traza.agregar([item(5, 'item.started', 'item_1'), item(6, 'item.completed', 'item_1', 0),
    salida(7, { type: 'item.completed', item: { type: 'file_change', id: 'item_2', changes: [{ path: 'src/app.ts' }] } }, titulo),
    salida(8, { type: 'turn.completed', usage: { input_tokens: 1240, output_tokens: 65 } }, titulo), fin(9, titulo),
    salida(10, { type: 'turn.failed', error: { message: 'Sin conexión' } }, titulo), fin(11, titulo),
  ]);
  const spans = traza.instantanea();
  expect(spans[1]).toBe(antes[1]);
  expect(spans[2]).toMatchObject({ attempt: 2, label: 'Ejecutó pruebas', status: 'ok' });
  expect(spans[3]).toMatchObject({ label: 'Editó 1 archivo', detail: 'src/app.ts' });
  expect(spans[3].resumen).toBe('Editó «src/app.ts»');
  expect(spans[0]).toMatchObject({ status: 'ok', tokens: 1305, start: 0, end: 90 });
  expect(spans.at(-1)).toMatchObject({ status: 'error', detail: 'Sin conexión', start: 100, end: 110 });
  expect(traza.instantanea()).toBe(spans);
});

test('Claude enlaza resultados y eventos de Task y usa la duración informada', () => {
  const titulo = 'claude · auditor';
  const mensaje = (i: number, type: string, content: object[], parent_tool_use_id?: string) =>
    salida(i, { type, parent_tool_use_id, message: { id: `msg_${i}`, content } }, titulo);
  const traza = new AcumuladorTraza();
  traza.agregar([
    salida(0, { type: 'system', subtype: 'init' }, titulo),
    mensaje(1, 'assistant', [{ type: 'tool_use', id: 'task', name: 'Task', input: { description: 'Revisar cambios' } }]),
    mensaje(2, 'assistant', [{ type: 'thinking', thinking: 'Necesito leer la entrada' },
      { type: 'tool_use', id: 'read', name: 'Read', input: { file_path: 'src/app.ts' } }], 'task'),
    mensaje(3, 'user', [{ type: 'tool_result', tool_use_id: 'read', is_error: true, content: 'No se encontró el archivo' }], 'task'),
    mensaje(4, 'user', [{ type: 'tool_result', tool_use_id: 'task', content: [{ type: 'text', text: 'Revisión lista' }] }]),
    mensaje(5, 'assistant', [{ type: 'text', text: 'Revisé los cambios.' }]),
    salida(6, { type: 'result', duration_ms: 65, usage: { input_tokens: 10, output_tokens: 20 } }, titulo), fin(7, titulo),
  ]);
  const [inv, tarea, pensando, read, respuesta] = traza.instantanea();
  expect(inv).toMatchObject({ tokens: 30, end: 65, status: 'ok' });
  expect(tarea).toMatchObject({ kind: 'agent', parentId: inv.id, status: 'ok', detail: 'Revisión lista' });
  expect(pensando).toMatchObject({ label: 'Razonó', parentId: tarea.id });
  expect(read).toMatchObject({ status: 'error', parentId: tarea.id, start: 20, end: 30, detail: 'No se encontró el archivo' });
  expect(read.resumen).toBe('Leyó «src/app.ts»');
  expect(respuesta).toMatchObject({ label: 'Respondió', parentId: inv.id, agente: { nombre: 'Claude', rol: 'auditor' } });
  expect(read.agente).toEqual(respuesta.agente);
});

test('mezcla títulos, agrupa rachas y diffs, y usa tiempos sintéticos para registros viejos', () => {
  const titulo = 'antigravity · supervisor', otro = 'claude · redactor';
  const diff = (i: number, cuerpo: string): PasoActividadRust =>
    ({ ...salida(i, cuerpo, titulo), tipo: 'archivo', cuerpo_tipo: 'diff', ruta: 'src/a.ts' });
  const traza = new AcumuladorTraza();
  traza.agregar([salida(0, 'Primera línea'), salida(1, 'x'.repeat(3000)), salida(2, 'Otro agente', otro),
    diff(3, '+++ b/src/a.ts\n--- a/src/a.ts\n+uno\n-dos'), diff(4, '+uno\n+dos'), fin(5, titulo, 9)]
    .map(p => ({ ...p, ts: undefined })));
  const [supervisor, racha, redactor, mensaje, parche] = traza.instantanea();
  expect(supervisor).toMatchObject({ status: 'error', start: 0, end: 5, detail: 'código 9' });
  expect(racha).toMatchObject({ label: 'Mensaje del agente (2 líneas)', detail: 'Primera línea', start: 0, end: 0 });
  expect(racha.crudo?.length).toBe(2000);
  expect(redactor).toMatchObject({ status: 'running', start: 2, end: 5 });
  expect(mensaje.parentId).toBe(redactor.id);
  expect(racha.agente).toEqual({ nombre: 'Antigravity', rol: 'supervisor' });
  expect(mensaje.agente).toEqual({ nombre: 'Claude', rol: 'redactor' });
  expect(parche).toMatchObject({ parentId: supervisor.id, label: 'Editó src/a.ts', detail: '+2 −0' });
  expect(parche.resumen).toBe('Editó «src/a.ts» (+2 −0)');
  expect(parche.attempt).toBeUndefined();
});

test('un mensaje sin agente conserva sus filas sin etiqueta', () => {
  const traza = new AcumuladorTraza();
  traza.agregar([salida(1, 'En espera', 'Registro')]);
  expect(traza.instantanea().map(span => span.agente)).toEqual([undefined, undefined]);
});

test('completa el resumen con la salida nueva y conserva el comando para el detalle técnico', () => {
  const titulo = 'codex · ejecutor';
  const traza = new AcumuladorTraza();
  const comando = '/bin/zsh -lc "rtk bun test src"';
  const item = { type: 'command_execution', id: 'pruebas' };
  traza.agregar([salida(1, { type: 'item.started', item: { ...item, command: comando } }, titulo)]);
  expect(traza.instantanea()[1]).toMatchObject({ resumen: 'Corrió las pruebas', comando });
  const salidaPruebas = '24 pass\n0 fail\n' + 'x\n'.repeat(50);
  traza.agregar([salida(2, { type: 'item.completed',
    item: { ...item, aggregated_output: salidaPruebas, exit_code: 0, duration_ms: 8 } }, titulo)]);
  const accion = traza.instantanea()[1];
  expect(accion).toMatchObject({ resumen: 'Corrió las pruebas (24 pasaron, 0 fallaron)', comando, end: 8 });
  expect(accion.salida?.split('\n')).toHaveLength(40);
  expect(accion.crudo).toContain('"type":"item.completed"');
});

test('un diff intercalado no cierra el paso que todavía recibe texto', () => {
  const paso = (i: number, text_delta: string) => salida(i, {
    event: 'step_update', step_update: { conversation_id: 'c-1', step_index: 1, step_type: 'agent_response', text_delta },
  });
  const traza = new AcumuladorTraza();
  traza.agregar([paso(0, 'Revisé '), { ...salida(1, '+cambio'), tipo: 'archivo', ruta: 'src/a.ts' }, paso(2, 'el cambio.')]);
  expect(traza.instantanea()[1]).toMatchObject({ status: 'running', start: 0, end: 0, detail: 'Revisé el cambio.' });
  traza.agregar([fin(3, paso(0, '').titulo)]);
  expect(traza.instantanea()[1]).toMatchObject({ status: 'ok', start: 0, end: 0 });
});
