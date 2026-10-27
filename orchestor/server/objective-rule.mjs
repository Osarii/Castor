import { PLAN_SCHEMA, validatePlan } from '../src/contracts.mjs';

export const OBJECTIVE_MIN_LENGTH = 12;
export const OBJECTIVE_MAX_LENGTH = 1200;

export function planAcceptsObjective(value) {
  try { validatePlan({ schema: PLAN_SCHEMA, objective: value, disposable_only: true, tasks: [] }); }
  catch (error) { return error.message === 'ORCH_M05B1_TASK_COUNT'; }
  return false;
}

export function objectiveRejection(value) {
  if (planAcceptsObjective(value)) return null;
  const length = typeof value === 'string' ? value.length : null;
  return { code: length > OBJECTIVE_MAX_LENGTH ? 'OBJECTIVE_TOO_LONG' : 'OBJECTIVE_INVALID', detail: { length, max: OBJECTIVE_MAX_LENGTH, min: OBJECTIVE_MIN_LENGTH } };
}
