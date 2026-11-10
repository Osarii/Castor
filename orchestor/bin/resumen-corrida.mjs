#!/usr/bin/env node
// Resume una o varias evidencias de corridas medidas (modo experimento + Fiber -> Castor):
// resultado, reparaciones, tiempo, tokens por recibo (Claude, Codex, Antigravity), costo de Claude y la consulta a Castor.
//   node bin/resumen-corrida.mjs <evidencia.json> [...]          tabla
//   node bin/resumen-corrida.mjs --json <evidencia.json> [...]   una línea JSON por corrida
import { readFileSync } from 'node:fs';

const args = process.argv.slice(2); const asJson = args.includes('--json');
const files = args.filter(arg => !arg.startsWith('--'));
if (!files.length) { console.error('uso: resumen-corrida.mjs [--json] <evidencia.json> [...]'); process.exit(2); }

/** Tokens of one receipt, normalized: fresh input, cached input, output (thinking included where reported). */
export function receiptTokens(receipt) {
  const usage = receipt.usage ?? receipt.agent_outcome?.usage ?? null;
  if (!usage) return null;
  if (receipt.provider === 'claude') return { input: (usage.input_tokens ?? 0) + (usage.cache_creation_input_tokens ?? 0), cached: usage.cache_read_input_tokens ?? 0, output: usage.output_tokens ?? 0, cost_usd: usage.total_cost_usd ?? null };
  if (receipt.provider === 'codex') return { input: (usage.input_tokens ?? 0) - (usage.cached_input_tokens ?? 0), cached: usage.cached_input_tokens ?? 0, output: (usage.output_tokens ?? 0) + (usage.reasoning_output_tokens ?? 0), cost_usd: null };
  return { input: usage.input_tokens ?? 0, cached: usage.cache_read_tokens ?? 0, output: (usage.output_tokens ?? 0) + (usage.thinking_tokens ?? 0), cost_usd: null };
}

export function summarize(evidence) {
  const result = evidence.result ?? {};
  const consultation = result.fiber_castor?.consultations?.[0] ?? null;
  const byProvider = {}; let claudeCost = 0;
  for (const receipt of evidence.cli_receipts ?? []) {
    const tokens = receiptTokens(receipt); const key = receipt.provider;
    byProvider[key] ??= { calls: 0, input: 0, cached: 0, output: 0, missing: 0 }; byProvider[key].calls++;
    if (!tokens) { byProvider[key].missing++; continue; }
    for (const field of ['input', 'cached', 'output']) byProvider[key][field] += tokens[field];
    if (key === 'claude' && typeof tokens.cost_usd === 'number') claudeCost += tokens.cost_usd;
  }
  const repairs = (evidence.cli_receipts ?? []).filter(receipt => /^repair-/.test(receipt.phase ?? '')).map(receipt => `${receipt.agent}:${receipt.phase}`);
  const seconds = (Date.parse(evidence.finished_at) - Date.parse(evidence.started_at)) / 1000;
  return { run_id: evidence.run_id, mutation: result.experiment?.mutation?.name ?? null, castor: result.fiber_castor ? 'con' : 'sin', status: result.mission_status ?? null, reason: result.mission_reason ?? result.error ?? null,
    cycles: result.cycles?.length ?? 0, repairs: repairs.length, repair_calls: repairs, seconds: Math.round(seconds), claude_cost_usd: Math.round(claudeCost * 10000) / 10000, tokens: byProvider,
    castor_reason: consultation?.reason ?? null, castor_added: consultation?.added_to_prompt ?? false, castor_ms: consultation?.latency_ms?.total ?? null, castor_cases: consultation?.accepted?.map(item => `${item.score}`) ?? [] };
}

const rows = files.map(file => summarize(JSON.parse(readFileSync(file, 'utf8'))));
if (asJson) { for (const row of rows) console.log(JSON.stringify(row)); process.exit(0); }
const fmt = n => n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n);
const tok = (row, provider) => { const t = row.tokens[provider]; return t ? `${fmt(t.input)}/${fmt(t.cached)}/${fmt(t.output)}${t.missing ? ` (${t.missing} sin usage)` : ''}` : '-'; };
console.log('| corrida | mutación | Castor | resultado | reparaciones | tiempo | Claude $ | Claude tok (in/cache/out) | Codex tok | Antigravity tok | consulta Castor |');
console.log('|---|---|---|---|---|---|---|---|---|---|---|');
for (const row of rows) console.log(`| ${row.run_id.slice(0, 8)} | ${row.mutation ?? '-'} | ${row.castor} | ${row.status} | ${row.repairs} | ${Math.floor(row.seconds / 60)}m${String(row.seconds % 60).padStart(2, '0')}s | ${row.claude_cost_usd.toFixed(4)} | ${tok(row, 'claude')} | ${tok(row, 'codex')} | ${tok(row, 'antigravity')} | ${row.castor_reason ? `${row.castor_reason}${row.castor_added ? ` (${row.castor_cases.join(', ')})` : ''}, ${row.castor_ms} ms` : '-'} |`);
