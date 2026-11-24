import { expect, test } from 'bun:test';
import { duracionCorrida, evidenciaDeFase } from './faseModelo';
import type { Evidencia } from '$lib/modulos/lienzo/orquestacion';
import type { TareaObjetivo } from '$lib/servicios/objetivos';

const corrida = { run_id: 'm1', receipts: [{ agent: 'codex', role: 'implementer', executable: 'codex', exit_code: 0, termination: 'exit', start_ms: 100, end_ms: 350 }] } as Evidencia;
test('asocia únicamente misiones registradas en la fase', () => {
  expect(evidenciaDeFase({ mision: 'm1', historial_misiones: ['m1'] } as TareaObjetivo, [corrida, { ...corrida, run_id: 'otra' }])).toEqual([corrida]);
  expect(evidenciaDeFase({ historial_misiones: [] } as unknown as TareaObjetivo, [corrida])).toEqual([]);
});
test('calcula duración solo con tiempos reales', () => {
  expect(duracionCorrida(corrida)).toBe(250);
  expect(duracionCorrida({ ...corrida, receipts: [] })).toBeNull();
});
