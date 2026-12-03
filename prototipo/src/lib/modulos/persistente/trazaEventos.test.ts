import { expect, test } from 'bun:test';
import { etiquetaComando, leerEventos } from './trazaEventos';

test('reconoce la actualización de registros antiguos con el campo step_update', () => {
  expect(leerEventos('{"step_update":{"step_type":"agent_response","step_index":1,"text_delta":"uno"}}', '1'))
    .toMatchObject([{ clave: 'agy::1', label: 'Respondió', delta: 'uno' }]);
  expect(leerEventos('{"event":"result","result":{"response":"ok"}}', '2')).toEqual([]);
  expect(leerEventos('Conectando…', '3')).toBeNull();
});

test('humaniza herramientas MCP, búsquedas web y comandos de pruebas', () => {
  const mcp = { type: 'item.completed', item: { id: 'item_0', type: 'mcp_tool_call', tool: 'buscar', server: 'docs' } };
  const web = { type: 'item.completed', item: { id: 'item_1', type: 'web_search', query: 'Svelte' } };
  expect(leerEventos(JSON.stringify(mcp), '1')).toMatchObject([{ kind: 'tool', label: 'Usó buscar', detail: 'docs' }]);
  expect(leerEventos(JSON.stringify(web), '2')).toMatchObject([{ kind: 'tool', label: 'Buscó en la web', detail: 'Svelte' }]);
  for (const comando of ['bun test src', 'cargo test --lib', 'pytest -q', 'bunx vitest run'])
    expect(etiquetaComando(comando)).toBe('Ejecutó pruebas');
  expect(etiquetaComando('cat src/tests/prueba.ts')).toBe('Ejecutó comando');
});

test('antigravity: herramientas con nombre y parámetros, y avisos sin contenido', () => {
  const paso = (extra: object) => JSON.stringify({ event: 'step_update', step_update: { conversation_id: 'c', step_index: 2, state: 'ACTIVE', ...extra } });
  expect(leerEventos(paso({ step_type: 'tool', tool_name: 'run_command', tool_info: { name: 'run_command', parameters: { CommandLine: 'bun test' } } }), '1'))
    .toMatchObject([{ kind: 'tool', label: 'Ejecutó pruebas', detail: 'bun test', estado: 'running' }]);
  expect(leerEventos(paso({ step_type: 'tool', state: 'DONE', tool_name: 'read_file', tool_info: { parameters: { Path: '/a/b/c/d/e.ts' } }, duration_seconds: 1.5 }), '1'))
    .toMatchObject([{ kind: 'io', label: 'Leyó archivo', detail: '…/c/d/e.ts', estado: 'ok', duracion: 1500 }]);
  expect(leerEventos(paso({ step_type: 'tool', state: 'ERROR', tool_name: 'write_file', tool_info: { parameters: { Path: 'a.txt' } } }), '1'))
    .toMatchObject([{ label: 'Escribió archivo', estado: 'error' }]);
  expect(leerEventos(paso({ step_type: 'user_input', state: 'DONE' }), '1')).toEqual([]);
  const vacia = { type: 'item.started', item: { id: 'i', type: 'web_search', query: '', action: { type: 'other' } } };
  expect(leerEventos(JSON.stringify(vacia), '1')).toEqual([]);
});
