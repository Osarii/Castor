import test from 'node:test';
import assert from 'node:assert/strict';
import { PLAN_SCHEMA, validatePlan } from '../src/contracts.mjs';
import { OBJECTIVE_MAX_LENGTH, OBJECTIVE_MIN_LENGTH, objectiveRejection, planAcceptsObjective } from './objective-rule.mjs';

test('F13 one objective rule matches the anchored plan contract at both boundaries', () => {
  assert.deepEqual([OBJECTIVE_MIN_LENGTH, OBJECTIVE_MAX_LENGTH], [12, 1200]);
  for (const value of ['x'.repeat(11), 'x'.repeat(12), 'x'.repeat(1200), 'x'.repeat(1201), ' x'.repeat(11), `x\nyyyyyyyyyy`, null]) {
    let accepted = false;
    try { validatePlan({ schema: PLAN_SCHEMA, objective: value, disposable_only: true, tasks: [] }); }
    catch (error) { accepted = error.message === 'ORCH_M05B1_TASK_COUNT'; }
    assert.equal(planAcceptsObjective(value), accepted);
    assert.equal(objectiveRejection(value) === null, accepted);
  }
  assert.equal(objectiveRejection('x'.repeat(1201)).code, 'OBJECTIVE_TOO_LONG');
  assert.equal(objectiveRejection('x'.repeat(11)).code, 'OBJECTIVE_INVALID');
});
