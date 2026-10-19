const AGENT_EVENT_TYPES = Object.freeze({
  provider_started: 'agent.invoked',
  provider_completed: 'agent.completed',
  provider_failed: 'agent.failed',
});

const nonEmpty = value => typeof value === 'string' && value.length > 0;

/**
 * Maps ORCHESTOR Mission Control run events (provider_started, provider_completed, provider_failed) to
 * agent-history events. The agent is '<agent>/<role>' so one provider in two roles (Claude Supervisor and
 * Claude Auditor) stays two agents; it is '<agent>' when the event has no role. Other event types, events
 * without an agent or a time, and malformed events are ignored; order is preserved.
 */
export function toAgentEvents(runEvents) {
  if (!Array.isArray(runEvents)) return [];

  const agentEvents = [];
  for (const event of runEvents) {
    if (event === null || typeof event !== 'object' || !Object.hasOwn(AGENT_EVENT_TYPES, event.type)) continue;
    const name = nonEmpty(event.agent) ? event.agent : nonEmpty(event.provider) ? event.provider : null;
    if (!name || (typeof event.at !== 'string' && typeof event.at !== 'number')) continue;

    const agentEvent = {
      type: AGENT_EVENT_TYPES[event.type],
      agent: nonEmpty(event.role) ? `${name}/${event.role}` : name,
      at: event.at,
      phase: typeof event.phase === 'string' ? event.phase : null,
    };
    if (event.type === 'provider_completed') agentEvent.summary = Number.isInteger(event.exit_code) ? `exit ${event.exit_code}` : 'completed';
    if (event.type === 'provider_failed') agentEvent.error = typeof event.error === 'string' ? event.error : 'failed';
    agentEvents.push(agentEvent);
  }
  return agentEvents;
}
