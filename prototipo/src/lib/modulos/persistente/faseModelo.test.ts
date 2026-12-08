import { expect, test } from 'bun:test';
import { duracionCorrida, duracionLegible, evidenciaDeFase, esConflictoIntegracion, puedeCancelarFase, puedeIntegrarFase, puedeReejecutarFase } from './faseModelo';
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
test('habilita acciones de fase solo en los estados permitidos', () => {
  expect(puedeIntegrarFase({ estado: 'verificada', rama_fase: 'castor/fase/a' } as TareaObjetivo)).toBe(true);
  expect(puedeIntegrarFase({ estado: 'verificada', rama_fase: 'castor/fase/a', integrada_en: 'abc' } as TareaObjetivo)).toBe(false);
  expect(puedeIntegrarFase({ estado: 'verificada' } as TareaObjetivo)).toBe(false);
  expect(puedeCancelarFase({ estado: 'en_curso' } as TareaObjetivo)).toBe(true);
  expect(puedeCancelarFase({ estado: 'verificada' } as TareaObjetivo)).toBe(false);
});
test('identifica errores de conflicto de integración', () => {
  expect(esConflictoIntegracion(new Error('CONFLICTO_INTEGRACION: la base cambió'))).toBe(true);
  expect(esConflictoIntegracion(new Error('fallo de conexión'))).toBe(false);
});
test('solo ofrece reejecutar tras un conflicto de integración', () => {
  const fase = { estado: 'verificada', rama_fase: 'castor/fase/a', motivo: 'CONFLICTO_INTEGRACION: conflicto en src/a.rs' } as TareaObjetivo;
  expect(puedeReejecutarFase(fase)).toBe(true);
  expect(puedeReejecutarFase({ ...fase, motivo: 'Misión verificada' })).toBe(false);
  expect(puedeReejecutarFase({ ...fase, integrada_en: 'abc' })).toBe(false);
});

test('duracionLegible usa minutos y horas en vez de segundos crudos', () => {
  expect(duracionLegible(4_400)).toBe('4 s');
  expect(duracionLegible(1_767_400)).toBe('29 min 27 s');
  expect(duracionLegible(120_000)).toBe('2 min');
  expect(duracionLegible(3_900_000)).toBe('1 h 5 min');
});
