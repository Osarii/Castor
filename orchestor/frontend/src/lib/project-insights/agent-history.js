const EVENT_STATES = Object.freeze({
  'agent.invoked': 'running',
  'agent.completed': 'completed',
  'agent.failed': 'failed',
});

function eventTime(at) {
  if (typeof at === 'number' && Number.isFinite(at)) return at;
  if (typeof at === 'string') return Date.parse(at);
  return NaN;
}

export function agentHistory(events, agent) {
  if (!Array.isArray(events)) return [];

  return events
    .map((event, index) => ({ event, index }))
    .filter(({ event }) => event !== null
      && typeof event === 'object'
      && event.agent === agent
      && Object.hasOwn(EVENT_STATES, event.type))
    .map(({ event, index }) => ({ event, index, time: eventTime(event.at) }))
    .filter(({ time }) => !Number.isNaN(time))
    .sort((a, b) => a.time - b.time || a.index - b.index)
    .map(({ event }) => ({
      at: event.at,
      phase: typeof event.phase === 'string' ? event.phase : null,
      state: EVENT_STATES[event.type],
      summary: typeof event.summary === 'string'
        ? event.summary
        : event.type === 'agent.failed' && typeof event.error === 'string'
          ? event.error
          : '',
    }));
}

export function summarizeAgent(events, agent) {
  const history = agentHistory(events, agent);
  const summary = { invocations: 0, completed: 0, failed: 0, last_state: null };

  for (const entry of history) {
    if (entry.state === 'running') summary.invocations += 1;
    else if (entry.state === 'completed') summary.completed += 1;
    else if (entry.state === 'failed') summary.failed += 1;
    summary.last_state = entry.state;
  }

  return summary;
}
