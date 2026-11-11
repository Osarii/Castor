import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner } from '../server/live-runner.mjs';

test('sin tope permite invocar; con tope excedido bloquea antes del proveedor', async t => {
  const dir = mkdtempSync(join(tmpdir(), 'orchestor-max-tokens-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const runner = new LiveRunner(dir);
  const events = [];
  runner.emit = (_run, type, detail) => events.push({ type, detail });
  runner.spawnGroup = async () => ({ code: 0, stdout: '', output: '', termination: 'CONFIRMED' });
  const run = { status: 'RUNNING', budget: null, invocations: 0, cliReceipts: [{ role: 'implementer', usage: { input_tokens: 10, cached_input_tokens: 3, output_tokens: 4 } }], providerTimeoutMs: 1000 };
  const call = () => runner.invoke(run, { provider: 'claude', role: 'auditor', phase: 'audit-0', command: 'fake', args: ['prompt'], promptIndex: 0, cwd: dir, executable: { path: 'fake', sha256: 'abc' } });
  await call();
  assert.equal(run.invocations, 1);
  run.maxTokens = 10;
  await assert.rejects(call(), /MISSION_MAX_TOKENS_EXCEEDED/);
  assert.equal(run.invocations, 1);
  assert.deepEqual(events.at(-1), { type: 'mission_token_limit_exceeded', detail: { used_tokens: 11, max_tokens: 10 } });
});

test('valida el límite configurado', t => {
  const dir = mkdtempSync(join(tmpdir(), 'orchestor-max-tokens-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  assert.throws(() => new LiveRunner(dir, { mission: { max_tokens: 1.5 } }), /MISSION_MAX_TOKENS_INVALID/);
});
