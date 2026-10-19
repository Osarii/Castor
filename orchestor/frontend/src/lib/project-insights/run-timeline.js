import { agentHistory } from './agent-history.js';

export function runTimeline(events) {
  if (!Array.isArray(events)) return [];

  const agents = new Set();
  for (const event of events) {
    if (event !== null && typeof event === 'object' && typeof event.agent === 'string') {
      agents.add(event.agent);
    }
  }

  const entries = [];
  for (const agent of agents) {
    agentHistory(events, agent).forEach((entry, sequence) => {
      entries.push({
        entry: {
          at: entry.at,
          agent,
          phase: entry.phase,
          state: entry.state,
          summary: entry.summary,
        },
        sequence,
      });
    });
  }

  entries.sort((a, b) => {
    const aTime = typeof a.entry.at === 'number' ? a.entry.at : Date.parse(a.entry.at);
    const bTime = typeof b.entry.at === 'number' ? b.entry.at : Date.parse(b.entry.at);
    const agentOrder = a.entry.agent < b.entry.agent ? -1 : a.entry.agent > b.entry.agent ? 1 : 0;
    return aTime - bTime || agentOrder || a.sequence - b.sequence;
  });

  return entries.map(({ entry }) => entry);
}
