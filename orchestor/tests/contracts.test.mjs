import test from 'node:test';
import assert from 'node:assert/strict';
import { planHash, validatePlan } from '../src/contracts.mjs';
import { validateDag } from '../src/dag.mjs';
import { fixture } from './helpers.mjs';

test('canonical hashes ignore object key order', t => { const { plan } = fixture(t); const reordered = { tasks: plan.tasks, disposable_only: true, objective: plan.objective, schema: plan.schema }; assert.equal(planHash(validatePlan(plan)), planHash(validatePlan(reordered))); });
test('rejects dependency cycles and missing references', t => { const { plan } = fixture(t); plan.tasks[0].depends_on = ['second-task']; assert.throws(() => validateDag(plan), /DEPENDENCY_CYCLE/); plan.tasks[0].depends_on = ['gone']; assert.throws(() => validatePlan(plan), /MISSING_DEPENDENCY/); });
test('rejects ownership overlap and protected or unsafe paths', t => { const { plan } = fixture(t); plan.tasks[1].write_scope = ['src/first/file.js']; assert.throws(() => validatePlan(plan), /OWNERSHIP_OVERLAP/); plan.tasks[1].write_scope = ['.git/config']; assert.throws(() => validatePlan(plan), /PROTECTED_PATH/); plan.tasks[1].write_scope = ['src/../secret']; assert.throws(() => validatePlan(plan), /UNSAFE_PATH/); });
test('rejects identical ownership scopes regardless of case', t => { const { plan } = fixture(t); plan.tasks[1].write_scope = ['SRC/FIRST/**']; assert.throws(() => validatePlan(plan), /OWNERSHIP_OVERLAP/); });
test('rejects nested ownership scopes regardless of case', t => { const { plan } = fixture(t); plan.tasks[1].write_scope = ['SRC/FIRST/nested/**']; assert.throws(() => validatePlan(plan), /OWNERSHIP_OVERLAP/); });
test('rejects protected policy files without case-sensitive bypasses', t => { const { plan } = fixture(t); plan.tasks[1].write_scope = ['AGENTS.md']; assert.throws(() => validatePlan(plan), /PROTECTED_PATH/); plan.tasks[1].write_scope = ['Docs/RuLeS/**']; assert.throws(() => validatePlan(plan), /PROTECTED_PATH/); });
