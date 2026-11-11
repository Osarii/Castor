/** Summarize provider receipts (or provider completion events) from one mission. */
export function resumirUsoPorRol(recibosOEventos) {
  const por_rol = {};
  const reparaciones = new Set();
  for (const item of recibosOEventos) {
    if (item.type && item.type !== 'provider_completed' && item.type !== 'provider_failed') continue;
    if (!item.role) continue;
    const role = item.role;
    const summary = por_rol[role] ??= { invocaciones: 0, input_tokens: 0, cache_tokens: 0, output_tokens: 0, sin_uso: 0 };
    summary.invocaciones++;
    const usage = item.usage ?? item.agent_outcome?.usage ?? null;
    if (usage === null) { summary.sin_uso++; } else {
      summary.input_tokens += usage.input_tokens ?? 0;
      summary.cache_tokens += (usage.cache_read_input_tokens ?? 0) + (usage.cache_creation_input_tokens ?? 0) + (usage.cached_input_tokens ?? 0);
      summary.output_tokens += usage.output_tokens ?? 0;
    }
    if (typeof item.phase === 'string' && /^repair-\d+$/.test(item.phase)) reparaciones.add(item.phase);
  }
  return { por_rol, ciclos_reparacion: reparaciones.size };
}
