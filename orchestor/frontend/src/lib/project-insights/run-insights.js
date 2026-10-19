import { phaseDurations } from './run-phases.js';
import { renderRunMarkdown } from './run-markdown.js';

export function runInsights(events) {
  if (!Array.isArray(events) || events.length === 0) {
    return { agents: [], durations: [], markdown: '' };
  }

  const agentSet = new Set();
  for (const event of events) {
    if (
      event !== null &&
      typeof event === 'object' &&
      typeof event.type === 'string' &&
      event.type.startsWith('agent.') &&
      typeof event.agent === 'string' &&
      event.agent.length > 0
    ) {
      agentSet.add(event.agent);
    }
  }

  const agents = [...agentSet];
  const durations = phaseDurations(events);
  const markdown = renderRunMarkdown(events, agents);

  return { agents, durations, markdown };
}
