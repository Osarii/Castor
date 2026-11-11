/** Summarize provider receipts (or provider completion events) from one mission. */
export function resumirUsoPorRol(recibosOEventos) {
  const por_rol = {};
  const reparaciones = new Set();
  for (const item of recibosOEventos) {
    if (item.type && item.type !== 'provider_completed' && item.type !== 'provider_failed') continue;
    if (!item.role) continue;
    const role = item.role;
    // Claude cache is additional to input_tokens; Codex cached_input_tokens is already included in input_tokens.
    const summary = por_rol[role] ??= { invocaciones: 0, input_tokens: null, cache_claude_tokens: null, cache_codex_tokens: null, output_tokens: null, sin_uso: 0, uso_parcial: 0 };
    summary.invocaciones++;
    const usage = item.usage ?? item.agent_outcome?.usage ?? null;
    if (usage === null) { summary.sin_uso++; } else {
      const metrics = ['input_tokens', 'output_tokens'];
      const cache = 'cached_input_tokens' in usage ? ['cached_input_tokens'] : ['cache_read_input_tokens', 'cache_creation_input_tokens'];
      if ([...metrics, ...cache].some(key => typeof usage[key] !== 'number')) summary.uso_parcial++;
      for (const key of metrics) if (typeof usage[key] === 'number') summary[key] = (summary[key] ?? 0) + usage[key];
      if (cache.every(key => typeof usage[key] === 'number')) {
        const key = cache.length === 1 ? 'cache_codex_tokens' : 'cache_claude_tokens';
        summary[key] = (summary[key] ?? 0) + cache.reduce((sum, field) => sum + usage[field], 0);
      }
    }
    if (typeof item.phase === 'string' && /^repair-\d+$/.test(item.phase)) reparaciones.add(item.phase);
  }
  return { por_rol, ciclos_reparacion: reparaciones.size };
}
