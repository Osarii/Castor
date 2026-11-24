import { expect, mock, test } from 'bun:test';

const invocaciones: Array<[string, Record<string, unknown>]> = [];
mock.module('@tauri-apps/api/core', () => ({
  invoke: async (command: string, args: Record<string, unknown>) => {
    invocaciones.push([command, args]);
    return { evidence: { run_id: args.runId, file_diffs: [] }, captures: [], before: null, after: null };
  },
}));

const { leerFase, adjuntarCapturaFase } = await import('./objetivos');

test('lee y adjunta una captura de fase con el contrato Tauri', async () => {
  invocaciones.length = 0;
  const vista = await leerFase('run-1', 'proyecto-1');
  expect(vista.evidence.run_id).toBe('run-1');
  await adjuntarCapturaFase('run-1', 'proyecto-1', 'captura-1', 'antes');
  expect(invocaciones).toEqual([
    ['fase_evidencia', { runId: 'run-1', projectId: 'proyecto-1' }],
    ['fase_evidencia', { runId: 'run-1', projectId: 'proyecto-1', captureId: 'captura-1', momento: 'antes' }],
  ]);
});
