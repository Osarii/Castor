import test from 'node:test';
import assert from 'node:assert/strict';
import { codexActivity, normalizeUsage, summarizeTokenUsage } from './token-usage.mjs';
import { AgyStream } from './agy-provider.mjs';
import { harness } from '../tests/live-runner-harness.mjs';

test('normalizes Claude result JSON and its cache field', () => {
  const stdout = JSON.stringify({ type: 'result', result: 'done', usage: {
    input_tokens: 12, output_tokens: 5, cache_read_input_tokens: 7, cache_creation_input_tokens: 9,
  } });
  assert.deepEqual(normalizeUsage('claude', stdout), { input_tokens: 12, output_tokens: 5, cache_read_tokens: 7, cache_creation_tokens: 9, total_tokens: 17 });
});

test('normalizes Claude JSON and stream-json cache creation without changing total_tokens', () => {
  const usage = { input_tokens: 10, output_tokens: 3, cache_read_input_tokens: 20, cache_creation_input_tokens: 7 };
  for (const stdout of [JSON.stringify({ type: 'result', usage }), `${JSON.stringify({ type: 'system', subtype: 'init' })}\n${JSON.stringify({ type: 'result', result: 'done', usage })}`]) {
    assert.deepEqual(normalizeUsage('claude', stdout), { input_tokens: 10, output_tokens: 3, cache_read_tokens: 20, cache_creation_tokens: 7, total_tokens: 13 });
  }
});

test('sums every Codex turn.completed from JSONL', () => {
  const stdout = [
    { type: 'item.completed', item: { text: 'done' } },
    { type: 'turn.completed', usage: { input_tokens: 5, cached_input_tokens: 2, output_tokens: 3 } },
    { type: 'turn.completed', usage: { input_tokens: 7, cached_input_tokens: 4, output_tokens: 1 } },
  ].map(JSON.stringify).join('\n');
  assert.deepEqual(normalizeUsage('codex', stdout), { input_tokens: 6, output_tokens: 4, cache_read_tokens: 6, cache_creation_tokens: 0, total_tokens: 10 });
});

test('FS3 Codex turns separate new input from cache and preserve reasoning as informational', () => {
  const turns = [
    [84769, 65536, 1074, 33, 19233], [73106, 55936, 2603, 131, 17170], [137749, 116096, 661, 172, 21653],
  ];
  for (const [input, cached, output, reasoning, fresh] of turns) {
    const jsonl = JSON.stringify({ type: 'turn.completed', usage: { input_tokens: input, cached_input_tokens: cached, output_tokens: output, reasoning_output_tokens: reasoning } });
    assert.deepEqual(normalizeUsage('codex', jsonl), { input_tokens: fresh, output_tokens: output, cache_read_tokens: cached, cache_creation_tokens: 0, total_tokens: fresh + output, reasoning_output_tokens: reasoning });
  }
  assert.deepEqual(normalizeUsage('codex', { input_tokens: 3, cached_input_tokens: 8, output_tokens: 2 }),
    { input_tokens: 0, output_tokens: 2, cache_read_tokens: 8, cache_creation_tokens: 0, total_tokens: 2 });
  assert.deepEqual(normalizeUsage('codex', { input_tokens: 3, output_tokens: 2 }),
    { input_tokens: 3, output_tokens: 2, cache_read_tokens: 0, cache_creation_tokens: 0, total_tokens: 5 });
});

test('FS3 receipt totals are comparable across providers', () => {
  const raw = [
    ['claude', 2, 1619, 8161], ['claude', 8, 5390, 26579],
    ['codex', 84769, 1074, 65536, 33], ['antigravity', 27109, 4136, 59665],
    ['claude', 8, 1122, 34765], ['claude', 6, 6678, 27313],
    ['codex', 73106, 2603, 55936, 131], ['antigravity', 21996, 2031, 17133],
    ['claude', 10, 2576, 52629], ['codex', 137749, 661, 116096, 172],
    ['claude', 8, 1594, 36721],
  ];
  const receipts = raw.map(([provider, input, output, cache, reasoning]) => ({ provider,
    usage: normalizeUsage(provider, { input_tokens: input, output_tokens: output,
      ...(provider === 'codex' ? { cached_input_tokens: cache, reasoning_output_tokens: reasoning } : provider === 'claude' ? { cache_read_input_tokens: cache } : { cache_read_tokens: cache }) }) }));
  assert.deepEqual(summarizeTokenUsage(receipts), {
    by_provider: {
      claude: { input_tokens: 42, output_tokens: 18979, cache_read_tokens: 186168, cache_creation_tokens: 0, total_tokens: 19021 },
      codex: { input_tokens: 58056, output_tokens: 4338, cache_read_tokens: 237568, cache_creation_tokens: 0, total_tokens: 62394, reasoning_output_tokens: 336 },
      antigravity: { input_tokens: 49105, output_tokens: 6167, cache_read_tokens: 76798, cache_creation_tokens: 0, total_tokens: 55272 },
    },
    total: { input_tokens: 107203, output_tokens: 29484, cache_read_tokens: 500534, cache_creation_tokens: 0, total_tokens: 136687, reasoning_output_tokens: 336 },
    unreported_invocations: 0,
  });
});

test('Codex activity counts event types without retaining command content', () => {
  const stdout = [
    { type: 'item.completed', item: { type: 'command_execution', command: 'SECRET_COMMAND_TEXT' } },
    { type: 'item.completed', item: { type: 'file_change', changes: [{ path: 'a' }, { path: 'b' }] } },
    { type: 'turn.completed' }, { type: 'turn.completed' },
  ].map(JSON.stringify).join('\n');
  assert.deepEqual(codexActivity(stdout), { turns: 2, commands: 1, file_changes: 2 });
  assert.doesNotMatch(JSON.stringify(codexActivity(stdout)), /SECRET_COMMAND_TEXT|"path"/);
});

test('Codex invocation receipt stores numeric activity without command text', async t => {
  const h = harness(t, {});
  const stdout = [
    { type: 'item.completed', item: { type: 'command_execution', command: 'SECRET_COMMAND_TEXT' } },
    { type: 'item.completed', item: { type: 'file_change', changes: [{ path: 'src/a.js' }] } },
    { type: 'turn.completed', usage: { input_tokens: 20, cached_input_tokens: 12, output_tokens: 3 } },
  ].map(JSON.stringify).join('\n');
  h.runner.spawnGroup = async () => ({ stdout, output: stdout, code: 0, signal: null, termination: 'CONFIRMED', leaked_descendants: false });
  const run = { status: 'RUNNING', budget: null, invocations: 0, cliReceipts: [], events: [], listeners: new Set(), runtime: null };
  await h.runner.invoke(run, { provider: 'codex', role: 'implementer', phase: 'implementation', command: '/fake', args: ['prompt'], promptIndex: 0,
    cwd: h.project.repoPath, env: {}, executable: { path: '/fake', sha256: 'a'.repeat(64) } });
  assert.deepEqual(run.cliReceipts[0].activity, { turns: 1, commands: 1, file_changes: 1 });
  assert.deepEqual(run.cliReceipts[0].usage, { input_tokens: 8, output_tokens: 3, cache_read_tokens: 12, cache_creation_tokens: 0, total_tokens: 11 });
  assert.doesNotMatch(JSON.stringify(run.cliReceipts[0]), /SECRET_COMMAND_TEXT/);
  h.runner.spawnGroup = async () => ({ stdout, output: `${stdout}\nError: Operation not permitted`, code: 1, signal: null, termination: 'CONFIRMED', leaked_descendants: false });
  await assert.rejects(h.runner.invoke(run, { provider: 'codex', role: 'implementer', phase: 'repair-1', command: '/fake', args: ['prompt'], promptIndex: 0,
    cwd: h.project.repoPath, env: {}, executable: { path: '/fake', sha256: 'a'.repeat(64) } }), /exited 1/);
  assert.match(run.cliReceipts[1].output_tail, /Operation not permitted/);
  assert.doesNotMatch(JSON.stringify(run.cliReceipts[1]), /SECRET_COMMAND_TEXT/);
});

test('Claude invocation stores cache creation, separate billable input and normalized final state', async t => {
  const h = harness(t, {});
  const stdout = JSON.stringify({ type: 'result', subtype: 'success', result: 'done', usage: {
    input_tokens: 12, output_tokens: 5, cache_read_input_tokens: 7, cache_creation_input_tokens: 9,
  } });
  h.runner.spawnGroup = async () => ({ stdout, output: stdout, code: 0, signal: null, termination: 'CONFIRMED', leaked_descendants: false });
  const run = { status: 'RUNNING', budget: null, invocations: 0, cliReceipts: [], events: [], listeners: new Set(), runtime: null };
  await h.runner.invoke(run, { provider: 'claude', role: 'auditor', phase: 'audit-0', command: '/fake', args: ['prompt'], promptIndex: 0,
    cwd: h.project.repoPath, env: {}, executable: { path: '/fake', sha256: 'a'.repeat(64) } });
  const expected = { input_tokens: 12, output_tokens: 5, cache_read_tokens: 7, cache_creation_tokens: 9, total_tokens: 17 };
  assert.deepEqual(run.cliReceipts[0].usage, expected);
  assert.equal(run.cliReceipts[0].billable_input_tokens, 21);
  const state = run.events.find(event => event.type === 'provider_state' && event.final);
  assert.deepEqual(state.usage, expected);
  assert.equal(state.billable_input_tokens, 21);
});

test('Codex repair receipt records the effective model and effort only for repair', async t => {
  const h = harness(t, {});
  h.runner.cli.codex = { model: 'gpt-6-luna', effort: 'minimal', repairModel: 'gpt-6.1-sol', repairEffort: 'low' };
  h.runner.spawnGroup = async () => ({ stdout: '', output: '', code: 0, signal: null, termination: 'CONFIRMED', leaked_descendants: false });
  const run = { status: 'RUNNING', budget: null, invocations: 0, cliReceipts: [], events: [], listeners: new Set(), runtime: null };
  for (const phase of ['implementation', 'repair-1']) await h.runner.invoke(run, { provider: 'codex', role: 'implementer', phase,
    command: '/fake', args: ['prompt'], promptIndex: 0, cwd: h.project.repoPath, env: {}, executable: { path: '/fake', sha256: 'a'.repeat(64) } });
  assert.deepEqual(run.cliReceipts.map(({ model, effort }) => ({ model, effort })), [
    { model: 'gpt-6-luna', effort: 'minimal' }, { model: 'gpt-6.1-sol', effort: 'low' },
  ]);
});

test('normalizes real Antigravity usage without thinking tokens', () => {
  assert.deepEqual(normalizeUsage('antigravity', { input_tokens: 27665, output_tokens: 4990, thinking_tokens: 0,
    cache_read_tokens: 59618, total_tokens: 32655 }),
  { input_tokens: 27665, output_tokens: 4990, cache_read_tokens: 59618, cache_creation_tokens: 0, total_tokens: 32655 });
});

test('ignores invalid numbers and preserves unknown usage as null', () => {
  assert.deepEqual(normalizeUsage('claude', { input_tokens: -2, output_tokens: 3, cache_read_input_tokens: '8', total_tokens: NaN }),
    { input_tokens: 0, output_tokens: 3, cache_read_tokens: 0, cache_creation_tokens: 0, total_tokens: 3 });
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
  const expected = { input_tokens: 27665, output_tokens: 4990, cache_read_tokens: 59618, cache_creation_tokens: 0, total_tokens: 32655 };
  assert.deepEqual(run.cliReceipts[0].usage, expected);
  assert.deepEqual(run.cliReceipts[0].agent_outcome.usage, expected);
  assert.deepEqual(run.events.filter(event => event.type === 'provider_state' && event.usage).map(event => event.usage), [expected, expected]);
});
