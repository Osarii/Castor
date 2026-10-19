export function toAgentEvents(runEvents) {
  if (!Array.isArray(runEvents)) return [];

  const events = [];
  for (const event of runEvents) {
    if (event === null || typeof event !== 'object' || Array.isArray(event)) continue;

    let type;
    switch (event.type) {
      case 'provider_started': type = 'agent.invoked'; break;
      case 'provider_completed': type = 'agent.completed'; break;
      case 'provider_failed': type = 'agent.failed'; break;
      default: continue;
    }

    const base = typeof event.agent === 'string' && event.agent.length > 0
      ? event.agent
      : typeof event.provider === 'string' && event.provider.length > 0
        ? event.provider
        : null;
    if (base === null) continue;
    if (typeof event.at !== 'string' &&
        !(typeof event.at === 'number' && Number.isFinite(event.at))) continue;

    const agent = typeof event.role === 'string' && event.role.length > 0
      ? `${base}/${event.role}`
      : base;
    const output = {
      type,
      agent,
      at: event.at,
      phase: typeof event.phase === 'string' ? event.phase : null,
    };
    if (type === 'agent.completed') {
      output.summary = Number.isInteger(event.exit_code) ? `exit ${event.exit_code}` : 'completed';
    } else if (type === 'agent.failed') {
      output.error = typeof event.error === 'string' && event.error.length > 0 ? event.error : 'failed';
    }
    events.push(output);
  }
  return events;
}
