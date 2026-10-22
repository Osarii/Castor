import test from 'node:test';
import assert from 'node:assert/strict';
import { normalizeUsage } from './token-usage.mjs';
import { AgyStream } from './agy-provider.mjs';
import { harness } from '../tests/live-runner-harness.mjs';

test('normalizes Claude result JSON and its cache field', () => {
  const stdout = JSON.stringify({ type: 'result', result: 'done', usage: {
    input_tokens: 12, output_tokens: 5, cache_read_input_tokens: 7, cache_creation_input_tokens: 9,
  } });
  assert.deepEqual(normalizeUsage('claude', stdout), { input_tokens: 12, output_tokens: 5, cache_read_tokens: 7, total_tokens: 17 });
});

test('sums every Codex turn.completed from JSONL', () => {
  const stdout = [
    { type: 'item.completed', item: { text: 'done' } },
    { type: 'turn.completed', usage: { input_tokens: 5, cached_input_tokens: 2, output_tokens: 3 } },
    { type: 'turn.completed', usage: { input_tokens: 7, cached_input_tokens: 4, output_tokens: 1 } },
  ].map(JSON.stringify).join('\n');
  assert.deepEqual(normalizeUsage('codex', stdout), { input_tokens: 12, output_tokens: 4, cache_read_tokens: 6, total_tokens: 16 });
});

test('normalizes real Antigravity usage without thinking tokens', () => {
  assert.deepEqual(normalizeUsage('antigravity', { input_tokens: 27665, output_tokens: 4990, thinking_tokens: 0,
    cache_read_tokens: 59618, total_tokens: 32655 }),
  { input_tokens: 27665, output_tokens: 4990, cache_read_tokens: 59618, total_tokens: 32655 });
});

test('ignores invalid numbers and preserves unknown usage as null', () => {
  assert.deepEqual(normalizeUsage('claude', { input_tokens: -2, output_tokens: 3, cache_read_input_tokens: '8', total_tokens: NaN }),
    { input_tokens: 0, output_tokens: 3, cache_read_tokens: 0, total_tokens: 3 });
  assert.equal(normalizeUsage('codex', '{"type":"turn.completed","usage":'), null);
  assert.equal(normalizeUsage('claude', '{"type":"result","result":"done"}'), null);
  assert.equal(normalizeUsage('codex', { input_tokens: '4', output_tokens: -1 }), null);
});

test('Antigravity stream and receipt publish only the normalized usage keys', async t => {
  const h = harness(t, {});
  const raw = JSON.stringify({ event: 'result', result: { status: 'SUCCESS', response: 'done', usage: {
    input_tokens: 27665, output_tokens: 4990, thinking_tokens: 0, cache_read_tokens: 59618, total_tokens: 32655,
  } } }) + '\n';
  h.runner.spawnGroup = async (_run, _command, _args, options) => {
    options.onChunk('stdout', raw);
    return { stdout: raw, output: raw, code: 0, signal: null, termination: 'CONFIRMED', leaked_descendants: false };
  };
  const run = { status: 'RUNNING', budget: null, invocations: 0, cliReceipts: [], events: [], listeners: new Set(), runtime: null };
  await h.runner.invoke(run, { provider: 'antigravity', role: 'implementer', agent: 'antigravity', phase: 'implementation',
    command: '/fake', args: ['prompt'], promptIndex: 0, cwd: h.project.repoPath, env: {},
    executable: { path: '/fake', sha256: 'a'.repeat(64) }, stream: new AgyStream() });
  const expected = { input_tokens: 27665, output_tokens: 4990, cache_read_tokens: 59618, total_tokens: 32655 };
  assert.deepEqual(run.cliReceipts[0].usage, expected);
  assert.deepEqual(run.cliReceipts[0].agent_outcome.usage, expected);
  assert.deepEqual(run.events.filter(event => event.type === 'provider_state' && event.usage).map(event => event.usage), [expected, expected]);
});
