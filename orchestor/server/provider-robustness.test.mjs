import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { AgyStream } from './agy-provider.mjs';
import { transientProviderError } from './live-runner.mjs';
import { harness } from '../tests/live-runner-harness.mjs';

const secret = 'sk-ABCDEFGHIJKLMNOPQRSTUVWX';
const json = value => JSON.stringify(value) + '\n';
const agy = (status, error = '', response = `agent ${secret}`) => json({ event: 'result', result: { status, response, error } });
const claude = (status, message) => json({ type: 'result', is_error: status !== 0, subtype: status ? 'error_during_execution' : 'success', api_error_status: status || undefined, result: message });
const codex = (message, error = false) => json(error ? { type: 'error', message } : { type: 'item.completed', item: { type: 'agent_message', text: message } });

function setup(t, provider, outputs, { budget = 3, ceiling = 3 } = {}) {
  const h = harness(t, {});
  const run = { id: randomUUID(), mode: 'mission', projectId: h.project.id, repoPath: h.project.repoPath, sourceRoot: h.project.repoPath,
    events: [], listeners: new Set(), cliReceipts: [], children: new Set(), status: 'RUNNING', stopRequested: false, invocations: 0,
    budget, phaseInvocationCeiling: ceiling, started_at: new Date().toISOString() };
  let calls = 0;
  h.runner.spawnGroup = async (_run, _command, _args, options) => {
    const next = outputs[Math.min(calls++, outputs.length - 1)];
    options.onChunk?.('stdout', next.stdout);
    return { code: next.code, stdout: next.stdout, output: next.stdout, reason: null, error: null, termination: 'CONFIRMED', signal: null, leaked_descendants: false };
  };
  const invoke = () => h.runner.invoke(run, { provider, role: 'implementer', phase: 'implementation', command: '/fake', args: ['prompt'], promptIndex: 0,
    cwd: run.repoPath, env: {}, executable: { path: '/fake', sha256: 'a'.repeat(64) }, ...(provider === 'antigravity' ? { stream: new AgyStream() } : {}) });
  return { run, invoke, calls: () => calls };
}

test('explicit Antigravity 503 retries once, spends two invocations and keeps the final response redacted', async t => {
  const h = setup(t, 'antigravity', [{ code: 0, stdout: agy('ERROR', 'API error (attempt 1): UNAVAILABLE (code 503)') }, { code: 0, stdout: agy('SUCCESS') }]);
  await h.invoke();
  assert.equal(h.calls(), 2); assert.equal(h.run.invocations, 2);
  assert.deepEqual(h.run.events.filter(e => e.type === 'provider_retry').map(e => e.reason), ['PROVIDER_UNAVAILABLE']);
  assert.equal(h.run.cliReceipts[1].final_message, 'agent [api-key]');
  assert.doesNotMatch(JSON.stringify(h.run.cliReceipts.map(r => r.final_message)), /ABCDEFGHIJKLMNOP/);
});

test('two Antigravity 503 errors stop after one retry; authentication never retries', async t => {
  const h = setup(t, 'antigravity', [{ code: 0, stdout: agy('ERROR', 'UNAVAILABLE (code 503)') }]);
  await assert.rejects(h.invoke(), /antigravity implementation ERROR: UNAVAILABLE \(code 503\)/);
  assert.deepEqual([h.calls(), h.run.events.filter(e => e.type === 'provider_retry').length], [2, 1]);
  const auth = setup(t, 'claude', [{ code: 1, stdout: claude(401, 'OAuth token revoked') }]);
  await assert.rejects(auth.invoke(), /PROVIDER_AUTH_FAILED/);
  assert.deepEqual([auth.calls(), auth.run.invocations, auth.run.events.filter(e => e.type === 'provider_retry').length], [1, 1, 0]);
  const mixed = setup(t, 'claude', [{ code: 1, stdout: claude(401, 'Authentication failed while service UNAVAILABLE (503)') }]);
  await assert.rejects(mixed.invoke(), /PROVIDER_AUTH_FAILED/);
  assert.deepEqual([mixed.calls(), mixed.run.events.filter(e => e.type === 'provider_retry').length], [1, 0]);
});

test('Codex JSONL 429 and Claude result 503 retry; phase and run budgets prevent retry', async t => {
  for (const [provider, output, success] of [
    ['codex', codex('RESOURCE_EXHAUSTED (code 429)', true), codex(secret)],
    ['claude', claude(503, 'API unavailable'), claude(0, secret)],
  ]) {
    const h = setup(t, provider, [{ code: 1, stdout: output }, { code: 0, stdout: success }]);
    await h.invoke();
    assert.deepEqual([h.calls(), h.run.invocations, h.run.events.filter(e => e.type === 'provider_retry').length], [2, 2, 1]);
    assert.equal(h.run.cliReceipts[1].final_message, '[api-key]');
    assert.doesNotMatch(JSON.stringify(h.run.cliReceipts.map(r => r.final_message)), /ABCDEFGHIJKLMNOP/);
  }
  for (const limits of [{ budget: 1, ceiling: 3 }, { budget: 3, ceiling: 1 }]) {
    const h = setup(t, 'codex', [{ code: 1, stdout: codex('RESOURCE_EXHAUSTED (code 429)', true) }], limits);
    await assert.rejects(h.invoke(), /codex implementation exited 1/);
    assert.deepEqual([h.calls(), h.run.invocations, h.run.events.filter(e => e.type === 'provider_retry').length], [1, 1, 0]);
  }
});

test('transient classification uses provider error fields, not agent prose or auth errors', () => {
  assert.equal(transientProviderError('claude', claude(401, 'OAuth token revoked')), null);
  assert.equal(transientProviderError('codex', codex('503 is mentioned in the answer')), null);
  assert.equal(transientProviderError('codex', codex('ECONNRESET', true)), 'PROVIDER_CONNECTION_ERROR');
  assert.equal(transientProviderError('claude', claude(529, 'overloaded')), 'PROVIDER_OVERLOADED');
});

test('all three receipts clip final_message to 1500 characters after redacting secrets', async t => {
  const long = `${secret} ${'x'.repeat(1700)}`;
  for (const [provider, stdout] of [['codex', codex(long)], ['claude', claude(0, long)], ['antigravity', agy('SUCCESS', '', long)]]) {
    const h = setup(t, provider, [{ code: 0, stdout }]);
    await h.invoke();
    assert.equal(h.run.cliReceipts[0].final_message.length, 1500);
    assert.match(h.run.cliReceipts[0].final_message, /^\[api-key\]/);
    assert.doesNotMatch(h.run.cliReceipts[0].final_message, /ABCDEFGHIJKLMNOP/);
  }
  const array = setup(t, 'claude', [{ code: 0, stdout: JSON.stringify([{ type: 'result', result: long }]) }]);
  await array.invoke();
  assert.equal(array.run.cliReceipts[0].final_message.length, 1500);
  assert.match(array.run.cliReceipts[0].final_message, /^\[api-key\]/);
  const last = setup(t, 'codex', [{ code: 0, stdout: codex('first') + codex('last') }]);
  await last.invoke();
  assert.equal(last.run.cliReceipts[0].final_message, 'last');
});
