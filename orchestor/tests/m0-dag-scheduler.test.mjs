import test from 'node:test';
import assert from 'node:assert/strict';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';

const task = (id, depends_on = []) => ({ id, owner: `owner-${id}`, write_scope: [`src/${id}/**`], depends_on, acceptance_criteria: ['The task completes through the fake dispatcher.'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1_000, context_bytes: 1_024, output_bytes: 1_024 } }, verification_commands: [['node', '--version']] });
const plan = tasks => ({ schema: 'orchestor.plan/v2', objective: 'Schedule an approved deterministic disposable workflow.', disposable_only: true, tasks });
const approved = scheduler => ({ status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha });
const fake = outcomes => ({ calls: [], async dispatch(request) { this.calls.push(request); return outcomes?.[request.task.id] ?? { execution_id: request.execution_id, status: 'COMPLETED', verification: { ok: true } }; } });
const start = (tasks, options = {}) => { const dispatcher = options.dispatcher ?? fake(); const scheduler = new DagScheduler({ plan: plan(tasks), dispatcher, ...options }); scheduler.approvePlan(approved(scheduler)); return { scheduler, dispatcher }; };

test('sequential DAG completes automatically after plan approval', async () => {
  const { scheduler, dispatcher } = start([task('first'), task('second', ['first']), task('third', ['second'])]); const done = await scheduler.run();
  assert.deepEqual(dispatcher.calls.map(call => call.task.id), ['first', 'second', 'third']); assert.equal(done.status, 'WORKFLOW_COMPLETED'); assert.ok(done.events.some(event => event.kind === 'WORKFLOW_COMPLETED'));
});
test('independent tasks use plan order deterministically', async () => {
  const { scheduler, dispatcher } = start([task('bravo'), task('alpha'), task('charlie')]); await scheduler.run(); assert.deepEqual(dispatcher.calls.map(call => call.task.id), ['bravo', 'alpha', 'charlie']);
});
test('an unsatisfied dependency is never dispatched', async () => {
  const { scheduler, dispatcher } = start([task('first'), task('second', ['first'])], { requiresApproval: task => task.id === 'first' }); const state = await scheduler.run();
  assert.equal(state.tasks.first.status, 'AWAITING_APPROVAL'); assert.equal(state.tasks.second.status, 'PENDING'); assert.equal(dispatcher.calls.length, 0);
});
test('dependency cycles are rejected before a dispatcher can run', () => {
  const dispatcher = fake(); assert.throws(() => new DagScheduler({ plan: plan([task('first', ['second']), task('second', ['first'])]), dispatcher }), /DEPENDENCY_CYCLE/); assert.equal(dispatcher.calls.length, 0);
});
test('failed verification blocks the workflow without a second dispatch', async () => {
  const dispatcher = fake({ first: { status: 'COMPLETED', verification: { ok: false, reason: 'test_failed' } } }); const { scheduler } = start([task('first'), task('second', ['first'])], { dispatcher }); const state = await scheduler.run();
  assert.equal(state.status, 'BLOCKED'); assert.equal(state.tasks.first.status, 'BLOCKED'); assert.equal(dispatcher.calls.length, 1); assert.ok(state.events.some(event => event.kind === 'VERIFICATION_FAILED'));
});
test('stale authorization stops before dispatch', async () => {
  const { scheduler, dispatcher } = start([task('first')], { requiresApproval: () => true }); await scheduler.run();
  assert.throws(() => scheduler.approveTask('first', { status: 'APPROVED', plan_sha: 'stale', task_id: 'first' }), /STALE_APPROVAL/); assert.equal(dispatcher.calls.length, 0);
});
test('a completed task is never dispatched twice', async () => {
  const { scheduler, dispatcher } = start([task('first')]); await scheduler.run(); await scheduler.run(); assert.equal(dispatcher.calls.length, 1);
});
test('interrupted execution restores as blocked recovery and is never retried', async () => {
  const first = start([task('first')]); const state = first.scheduler.snapshot(); state.tasks.first = { status: 'RUNNING', attempts: 1, execution_id: 'first:1', approval: null };
  const dispatcher = fake(); const restored = new DagScheduler({ plan: plan([task('first')]), dispatcher, state }); const done = await restored.run(); assert.equal(done.tasks.first.status, 'BLOCKED_RECOVERY'); assert.equal(dispatcher.calls.length, 0);
});
test('restart recovery preserves completed work and continues the next safe task', async () => {
  const { scheduler } = start([task('first'), task('second', ['first'])]); const state = scheduler.snapshot(); state.tasks.first = { status: 'COMPLETED', attempts: 1, execution_id: 'first:1', approval: null };
  const dispatcher = fake(); const restored = new DagScheduler({ plan: plan([task('first'), task('second', ['first'])]), dispatcher, state }); await restored.run(); assert.deepEqual(dispatcher.calls.map(call => call.task.id), ['second']);
});
test('tasks needing human approval pause, then dispatch the approved execution identity', async () => {
  const { scheduler, dispatcher } = start([task('first'), task('second', ['first'])], { requiresApproval: task => task.id === 'first' }); await scheduler.run(); const approval = { status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha, task_id: 'first', execution_id: 'session-1:first:1' }; scheduler.approveTask('first', approval); const done = await scheduler.run();
  assert.equal(done.status, 'WORKFLOW_COMPLETED'); assert.deepEqual(dispatcher.calls.map(call => call.task.id), ['first', 'second']);
  assert.equal(dispatcher.calls[0].execution_id, approval.execution_id);
});

test('an approval cannot name a different task or attempt execution', async () => {
  const { scheduler, dispatcher } = start([task('first')], { requiresApproval: () => true }); await scheduler.run();
  for (const execution_id of ['session-1:other:1', 'session-1:first:2']) assert.throws(() => scheduler.approveTask('first', { status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha, task_id: 'first', execution_id }), /STALE_APPROVAL/);
  assert.equal(dispatcher.calls.length, 0);
});
test('retry is bounded and disabled by default', async () => {
  const dispatcher = fake({ first: { status: 'FAILED' } }); const { scheduler } = start([task('first')], { dispatcher, retries: 1 }); const state = await scheduler.run();
  assert.equal(dispatcher.calls.length, 2); assert.equal(state.tasks.first.status, 'ESCALATED');
});
test('the scheduler invokes only its injected fake dispatcher', async () => {
  const { scheduler, dispatcher } = start([task('first')]); await scheduler.run(); assert.equal(dispatcher.calls.length, 1); assert.equal(dispatcher.calls[0].task.provider.model, 'fake-only');
});
