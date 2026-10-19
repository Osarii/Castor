import { phaseDurations } from './run-phases.js';
import { renderRunMarkdown } from './run-markdown.js';

const AGENT_EVENT_TYPES = new Set(['agent.invoked', 'agent.completed', 'agent.failed']);

/**
 * Run insights from agent-history events: the agents in order of first appearance, the duration of every
 * closed agent turn (phaseDurations) and the per-agent Markdown summary (renderRunMarkdown).
 */
export function runInsights(events) {
  const list = Array.isArray(events) ? events : [];

  const agents = [];
  for (const event of list) {
    if (event === null || typeof event !== 'object' || !AGENT_EVENT_TYPES.has(event.type)) continue;
    if (typeof event.agent === 'string' && !agents.includes(event.agent)) agents.push(event.agent);
  }

  return { agents, durations: phaseDurations(list), markdown: renderRunMarkdown(list, agents) };
}
