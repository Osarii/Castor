const fields = ['input_tokens', 'output_tokens', 'cache_read_tokens', 'cache_creation_tokens', 'total_tokens'];
const valid = value => Number.isFinite(value) && Number.isInteger(value) && value >= 0;
const empty = () => Object.fromEntries(fields.map(field => [field, 0]));

function usageObject(raw, provider) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const cache = provider === 'claude' ? raw.cache_read_input_tokens : provider === 'codex' ? raw.cached_input_tokens : raw.cache_read_tokens;
  const creation = provider === 'claude' ? raw.cache_creation_input_tokens : raw.cache_creation_tokens;
  const values = { input_tokens: raw.input_tokens, output_tokens: raw.output_tokens, cache_read_tokens: cache, cache_creation_tokens: creation };
  if (!Object.values(values).some(valid)) return null;
  const usage = empty();
  for (const field of fields) if (valid(values[field])) usage[field] = values[field];
  if (provider === 'codex' && valid(raw.input_tokens) && valid(cache)) usage.input_tokens = Math.max(0, raw.input_tokens - cache);
  usage.total_tokens = usage.input_tokens + usage.output_tokens;
  if (provider === 'codex' && valid(raw.reasoning_output_tokens)) usage.reasoning_output_tokens = raw.reasoning_output_tokens;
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
        return usages.reduce((sum, usage) => {
          for (const field of fields) sum[field] += usage[field];
          if (Object.hasOwn(usage, 'reasoning_output_tokens')) sum.reasoning_output_tokens = (sum.reasoning_output_tokens ?? 0) + usage.reasoning_output_tokens;
          return sum;
        }, empty());
      }
    }
    const record = records.filter(value => value?.type === 'result').at(-1) ?? records.at(-1);
    return usageObject(record?.usage ?? record, provider);
  } catch { return null; }
}

export function codexActivity(stdout) {
  const activity = { turns: 0, commands: 0, file_changes: 0 };
  for (const line of String(stdout ?? '').split(/\r?\n/)) {
    let event; try { event = JSON.parse(line); } catch { continue; }
    if (event?.type === 'turn.completed') activity.turns++;
    if (event?.type === 'item.completed' && event.item?.type === 'command_execution') activity.commands++;
    if (event?.type === 'item.completed' && event.item?.type === 'file_change') activity.file_changes += Array.isArray(event.item.changes) ? event.item.changes.length : 1;
  }
  return activity;
}

export function summarizeTokenUsage(receipts = []) {
  const by_provider = {}, total = empty();
  let unreported_invocations = 0;
  for (const receipt of receipts) {
    const usage = receipt.usage;
    if (!usage) { unreported_invocations++; continue; }
    const provider = by_provider[receipt.provider] ??= empty();
    for (const field of fields) { provider[field] += usage[field]; total[field] += usage[field]; }
    if (valid(usage.reasoning_output_tokens)) {
      provider.reasoning_output_tokens = (provider.reasoning_output_tokens ?? 0) + usage.reasoning_output_tokens;
      total.reasoning_output_tokens = (total.reasoning_output_tokens ?? 0) + usage.reasoning_output_tokens;
    }
  }
  return { by_provider, total, unreported_invocations };
}
