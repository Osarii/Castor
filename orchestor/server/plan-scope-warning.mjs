import { validPhasedPath } from './mission-orchestration.mjs';

/** Existing files named by the user but absent from every implementer scope. */
export function planScopeWarning(objective, files, plan, allowedPrefixes) {
  const known = new Set(files);
  const scoped = new Set(plan.phases.flatMap(phase => phase.assignments.flatMap(assignment => assignment.write_scope)));
  const mentioned = String(objective).match(/(?:[a-zA-Z0-9_-]+\/)+[a-zA-Z0-9_.-]+\.[a-zA-Z0-9]+/g) ?? [];
  const missing = new Set();
  for (const literal of mentioned) {
    const matches = [literal, ...allowedPrefixes.map(prefix => `${prefix}${literal}`)]
      .filter(path => known.has(path) && validPhasedPath(path, allowedPrefixes));
    for (const path of matches) if (!scoped.has(path)) missing.add(path);
  }
  return [...missing].sort();
}
