import { validatePlan } from './contracts.mjs';
const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };

export function validateDag(plan) {
  const checked = validatePlan(plan);
  const remaining = new Map(checked.tasks.map(task => [task.id, task]));
  const complete = new Set(); const waves = [];
  while (remaining.size) {
    const wave = [...remaining.values()].filter(task => task.depends_on.every(id => complete.has(id)));
    if (!wave.length) fail('DEPENDENCY_CYCLE');
    waves.push(wave.map(task => task.id));
    for (const task of wave) { remaining.delete(task.id); complete.add(task.id); }
  }
  return waves;
}

export function nextReady(plan, taskStates) {
  const checked = validatePlan(plan); validateDag(checked);
  const pending = checked.tasks.filter(task => taskStates[task.id] === 'PENDING');
  return pending.find(task => task.depends_on.every(id => taskStates[id] === 'APPLIED')) ?? null;
}
