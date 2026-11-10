import test from 'node:test';
import assert from 'node:assert/strict';
import { providerUsage } from './live-runner.mjs';

const claudeResult = {
  type: 'result', subtype: 'success', is_error: false, result: 'ok', total_cost_usd: 0.0421,
  usage: { input_tokens: 12, cache_creation_input_tokens: 3000, cache_read_input_tokens: 15000, output_tokens: 900, service_tier: 'standard', server_tool_use: { web_search_requests: 0 } },
  modelUsage: { 'claude-opus-5-5': { inputTokens: 12, outputTokens: 900, costUSD: 0.0421, note: 'x' } },
};

test('claude --output-format json: usage, cost and per-model usage, numbers only', () => {
  assert.deepEqual(providerUsage('claude', JSON.stringify(claudeResult)), {
    input_tokens: 12, cache_creation_input_tokens: 3000, cache_read_input_tokens: 15000, output_tokens: 900, total_cost_usd: 0.0421,
    model_usage: { 'claude-opus-5-5': { inputTokens: 12, outputTokens: 900, costUSD: 0.0421 } },
  });
});

test('claude stream-json: takes the last result line', () => {
  const out = [{ type: 'system' }, { type: 'assistant', usage: { input_tokens: 1 } }, claudeResult].map(v => JSON.stringify(v)).join('\n');
  assert.equal(providerUsage('claude', out).output_tokens, 900);
});

test('claude json array of messages', () => {
  assert.equal(providerUsage('claude', JSON.stringify([{ type: 'system' }, claudeResult])).cache_read_input_tokens, 15000);
});

test('codex exec --json: sums every turn.completed usage line', () => {
  const out = [
    { type: 'thread.started' },
    { type: 'turn.completed', usage: { input_tokens: 100, cached_input_tokens: 40, output_tokens: 10, reasoning_output_tokens: 2 } },
    { type: 'item.completed', item: { type: 'agent_message', text: 'hi' } },
    { type: 'turn.completed', usage: { input_tokens: 50, cached_input_tokens: 0, output_tokens: 5, reasoning_output_tokens: 0 } },
  ].map(v => JSON.stringify(v)).join('\n') + '\nnot json';
  assert.deepEqual(providerUsage('codex', out), { input_tokens: 150, cached_input_tokens: 40, output_tokens: 15, reasoning_output_tokens: 2 });
});

test('missing or malformed output gives null, never throws', () => {
  for (const [provider, out] of [['claude', ''], ['claude', 'garbage'], ['claude', JSON.stringify({ type: 'result' })], ['claude', JSON.stringify({ type: 'result', usage: 'x' })],
    ['codex', ''], ['codex', '{"type":"turn.completed"}'], ['codex', '{"type":"turn.completed","usage":{"input_tokens":"many"}}'], ['antigravity', JSON.stringify(claudeResult)], ['claude', null]]) {
    assert.equal(providerUsage(provider, out), null, `${provider}: ${out}`);
  }
});
