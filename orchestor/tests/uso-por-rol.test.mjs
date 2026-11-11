import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner, providerUsage } from '../server/live-runner.mjs';
import { resumirUsoPorRol } from '../server/uso-por-rol.mjs';

test('suma uso Claude y Codex por rol y cuenta ciclos de reparación una vez', () => {
  const claude = providerUsage('claude', JSON.stringify({ type: 'result', usage: { input_tokens: 10, cache_read_input_tokens: 3, cache_creation_input_tokens: 2, output_tokens: 4 }, modelUsage: { sonnet: { inputTokens: 10 } }, total_cost_usd: 0.01 }));
  const codex = providerUsage('codex', [
    { type: 'turn.completed', usage: { input_tokens: 7, cached_input_tokens: 2, output_tokens: 5 } },
    { type: 'turn.completed', usage: { input_tokens: 8, cached_input_tokens: 1, output_tokens: 6 } },
  ].map(JSON.stringify).join('\n'));
  assert.equal(claude.model_usage.sonnet.inputTokens, 10);
  assert.deepEqual(codex, { input_tokens: 15, cached_input_tokens: 3, output_tokens: 11 });
  assert.deepEqual(resumirUsoPorRol([
    { role: 'supervisor', phase: 'planning', usage: claude },
    { role: 'implementer', phase: 'implementation', usage: codex },
    { role: 'implementer', phase: 'repair-1', usage: codex },
    { role: 'implementer', phase: 'repair-1', usage: null },
    { role: 'auditor', phase: 'audit-1', usage: claude },
    { role: 'auditor', phase: 'audit-2' },
    { role: 'implementer', phase: 'repair-2', agent_outcome: { usage: { input_tokens: 2, output_tokens: 1 } } },
  ]), { por_rol: {
    supervisor: { invocaciones: 1, input_tokens: 10, cache_claude_tokens: 5, cache_codex_tokens: null, output_tokens: 4, sin_uso: 0, uso_parcial: 0 },
    implementer: { invocaciones: 4, input_tokens: 32, cache_claude_tokens: null, cache_codex_tokens: 6, output_tokens: 23, sin_uso: 1, uso_parcial: 1 },
    auditor: { invocaciones: 2, input_tokens: 10, cache_claude_tokens: 5, cache_codex_tokens: null, output_tokens: 4, sin_uso: 1, uso_parcial: 0 },
  }, ciclos_reparacion: 2 });
});

test('eventos de proveedor y uso ausente', () => {
  assert.deepEqual(resumirUsoPorRol([
    { type: 'provider_started', role: 'supervisor' },
    { type: 'provider_completed', role: 'supervisor', usage: { input_tokens: 1, output_tokens: 2 } },
    { type: 'provider_failed', role: 'auditor', phase: 'audit-0' },
  ]), { por_rol: {
    supervisor: { invocaciones: 1, input_tokens: 1, cache_claude_tokens: null, cache_codex_tokens: null, output_tokens: 2, sin_uso: 0, uso_parcial: 1 },
    auditor: { invocaciones: 1, input_tokens: null, cache_claude_tokens: null, cache_codex_tokens: null, output_tokens: null, sin_uso: 1, uso_parcial: 0 },
  }, ciclos_reparacion: 0 });
});

test('uso parcial conserva ausencias y separa cachés con distinta semántica', () => {
  assert.deepEqual(resumirUsoPorRol([
    { role: 'implementer', usage: { input_tokens: 10, cached_input_tokens: 4 } },
    { role: 'implementer', usage: { cache_read_input_tokens: 3, output_tokens: 2 } },
    { role: 'implementer', usage: { input_tokens: 0, cached_input_tokens: 0, output_tokens: 0 } },
  ]).por_rol.implementer, {
    invocaciones: 3, input_tokens: 10, cache_claude_tokens: null, cache_codex_tokens: 4,
    output_tokens: 2, sin_uso: 0, uso_parcial: 2,
  });
});

test('la evidencia de misión terminada incluye el resumen', t => {
  const dir = mkdtempSync(join(tmpdir(), 'orchestor-uso-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  LiveRunner.prototype.writeEvidence.call({ evidenceDir: dir }, {
    id: 'mission-test', mode: 'mission', runtime: null, projectId: 'project', sourceRoot: dir,
    repoPath: dir, plan: null, invocations: 1, budget: 3, cliReceipts: [
      { role: 'supervisor', phase: 'planning', usage: { input_tokens: 4, output_tokens: 2 } },
    ], result: {}, started_at: '', finished_at: '', events: [],
  });
  const evidence = JSON.parse(readFileSync(join(dir, 'mission-test.json'), 'utf8'));
  assert.deepEqual(evidence.uso_por_rol, { por_rol: {
    supervisor: { invocaciones: 1, input_tokens: 4, cache_claude_tokens: null, cache_codex_tokens: null, output_tokens: 2, sin_uso: 0, uso_parcial: 1 },
  }, ciclos_reparacion: 0 });
});
