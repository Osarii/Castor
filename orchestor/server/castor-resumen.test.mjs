import test from 'node:test';
import assert from 'node:assert/strict';
import { resumir } from '../bin/castor-resumen.mjs';

test('resume llamadas por agente', () => {
  const l = [
    { agente: 'codex', herramienta: 'buscar_error', consulta: 'a', resultados: 3, fingerprints: ['f1', 'f2', 'f3'], latencia_ms: 100 },
    { agente: 'codex', herramienta: 'buscar_error', consulta: 'b', resultados: 0, latencia_ms: 50 },
    { agente: 'codex', herramienta: 'buscar_error', consulta: 'c', resultados: 0, latencia_ms: 5, error: 'no responde' },
    { agente: 'antigravity', herramienta: 'registrar_error', consulta: 'x', resultados: 0, latencia_ms: 1 },
    { agente: 'antigravity', herramienta: 'registrar_error', consulta: 'y', resultados: 0, latencia_ms: 1, error: 'faltan campos' },
  ].map(e => JSON.stringify(e));
  const r = resumir([...l, 'basura', '']);
  assert.deepEqual(r.total, { busquedas: 3, con_resultado: 1, fallidas: 1, registrados: 1, pct_con_resultado: 33 });
  assert.equal(r.por_agente.codex.latencia_p50_ms, 50);
  assert.equal(r.por_agente.codex.consultas[0].primero, 'f1');
  assert.equal(r.por_agente.antigravity.registrados, 1);
  assert.equal(r.lineas_invalidas, 1);
  assert.equal(resumir([]).total.pct_con_resultado, null);
});
