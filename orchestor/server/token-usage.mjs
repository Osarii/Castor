const fields = ['input_tokens', 'output_tokens', 'cache_read_tokens', 'total_tokens'];
const valid = value => Number.isFinite(value) && Number.isInteger(value) && value >= 0;
const empty = () => Object.fromEntries(fields.map(field => [field, 0]));

function usageObject(raw, provider) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const cache = provider === 'claude' ? raw.cache_read_input_tokens : provider === 'codex' ? raw.cached_input_tokens : raw.cache_read_tokens;
  const values = { input_tokens: raw.input_tokens, output_tokens: raw.output_tokens, cache_read_tokens: cache, total_tokens: raw.total_tokens };
  if (!Object.values(values).some(valid)) return null;
  const usage = empty();
  for (const field of fields) if (valid(values[field])) usage[field] = values[field];
  if (!valid(values.total_tokens)) usage.total_tokens = usage.input_tokens + usage.output_tokens;
  return usage;
}

export function normalizeUsage(provider, raw) {
  try {
    let records = raw;
    if (typeof raw === 'string') {
      try { records = JSON.parse(raw); }
      catch { records = raw.split(/\r?\n/).flatMap(line => { try { return [JSON.parse(line)]; } catch { return []; } }); }
    }
    if (!Array.isArray(records)) records = [records];
    if (provider === 'codex') {
      const turns = records.filter(record => record?.type === 'turn.completed');
      if (turns.length) {
        const usages = turns.map(turn => usageObject(turn.usage, provider)).filter(Boolean);
        if (!usages.length) return null;
        return usages.reduce((sum, usage) => Object.fromEntries(fields.map(field => [field, sum[field] + usage[field]])), empty());
      }
    }
    const record = records.filter(value => value?.type === 'result').at(-1) ?? records.at(-1);
    return usageObject(record?.usage ?? record, provider);
  } catch { return null; }
}

export function summarizeTokenUsage(receipts = []) {
  const by_provider = {}, total = empty();
  let unreported_invocations = 0;
  for (const receipt of receipts) {
    const usage = receipt.usage;
    if (!usage) { unreported_invocations++; continue; }
    const provider = by_provider[receipt.provider] ??= empty();
    for (const field of fields) { provider[field] += usage[field]; total[field] += usage[field]; }
  }
  return { by_provider, total, unreported_invocations };
}
