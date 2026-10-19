import { runTimeline } from './run-timeline.js';

export function phaseDurations(events) {
  if (!Array.isArray(events)) return [];

  const runningTimes = new Map();
  const durations = [];

  for (const { at, agent, phase, state } of runTimeline(events)) {
    const time = typeof at === 'number' ? at : Date.parse(at);

    if (state === 'running') {
      if (!runningTimes.has(agent)) runningTimes.set(agent, new Map());
      runningTimes.get(agent).set(phase, time);
    } else if (state === 'completed' || state === 'failed') {
      const phases = runningTimes.get(agent);
      if (!phases?.has(phase)) continue;

      durations.push({ agent, phase, state, ms: time - phases.get(phase) });
    }
  }

  return durations;
}
