import { summarizeAgent } from './agent-history.js';

export function renderRunMarkdown(events, agents) {
  if (!Array.isArray(agents) || agents.length === 0) {
    return '';
  }

  const rows = agents.map((agent) => {
    const s = summarizeAgent(events, agent);
    return `| ${agent} | ${s.invocations} | ${s.completed} | ${s.failed} | ${s.last_state ?? 'none'} |`;
  });

  return [
    '| agent | invoked | completed | failed | last |',
    '| --- | --- | --- | --- | --- |',
    ...rows,
  ].join('\n');
}
