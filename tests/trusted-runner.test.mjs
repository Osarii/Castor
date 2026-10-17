import test from 'node:test';
import assert from 'node:assert/strict';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';
import { RUNNER_TRANSPORT, TrustedRunnerDispatcher, schedulerStatusForRunner } from '../src/trusted-runner.mjs';

const baseSha = 'a'.repeat(40);
const task = (id, depends_on = []) => ({ id, owner: `owner-${id}`, write_scope: [`src/${id}/**`], depends_on, acceptance_criteria: ['A deterministic fake runner returns a bounded receipt.'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['node', '--version']] });
const plan = tasks => ({ schema: 'orchestor.plan/v2', objective: 'Exercise the scheduler runner seam with fake transport only.', disposable_only: true, tasks });
const approved = (scheduler, item) => ({ status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: scheduler.snapshot().plan_sha, base_sha: baseSha, task_id: item.id, execution_id: `session-1:${item.id}:1`, write_scope: item.write_scope });
const receipt = (request, overrides = {}) => ({ execution_id: request.execution_id, attempt_id: request.execution_id, session_id: request.session_id, plan_sha: request.plan_sha, base_sha: request.base_sha, task_id: request.task.id, runner_id: 'fake-runner-1', authorized_scopes: request.authorization.write_scope, status: 'COMPLETED', transport: RUNNER_TRANSPORT, verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' }, evidence: 'host-evidence', ...overrides });
const fake = (overrides = {}) => {
  const calls = []; const adapter = {
    async preflight(request) { calls.push(['preflight', request.execution_id]); return overrides.preflight ?? { ok: true }; },
    async execute(request) { calls.push(['execute', request.execution_id]); if (overrides.execute) return overrides.execute(request); return receipt(request); },
    async status(request) { calls.push(['status', request.execution_id]); return overrides.status ? overrides.status(request) : { status: 'COMPLETED' }; },
    async cancel(request) { calls.push(['cancel', request.execution_id]); },
    async cleanup(request) { calls.push(['cleanup', request.execution_id]); if (overrides.cleanup) throw new Error('cleanup'); },
    async classifyRecovery({ execution_id }) { calls.push(['recovery', execution_id]); const task = { id: execution_id.split(':')[1], write_scope: [`src/${execution_id.split(':')[1]}/**`] }; return receipt({ execution_id, session_id: 'session-1', plan_sha: planHashForRecovery, base_sha: baseSha, task, authorization: { write_scope: task.write_scope } }, { status: 'RECOVERY_REQUIRED', verification: { status: 'INCONCLUSIVE', mechanism: 'HOST_VERIFICATION_REQUIRED' } }); }
  }; return { adapter, calls };
};
let planHashForRecovery = '';
const hostVerifier = async ({ receipt }) => receipt.evidence === 'host-evidence' && receipt.verification.status === 'PENDING' ? { status: 'VERIFIED_TRUSTED', mechanism: 'HOST_INDEPENDENT_VERIFIER' } : { status: 'FAILED', mechanism: 'HOST_INDEPENDENT_VERIFIER' };
const dispatcher = (input, f = fake()) => { const runner = new TrustedRunnerDispatcher({ adapter: f.adapter, plan: input, sessionId: 'session-1', baseSha, runnerId: 'fake-runner-1', hostVerifier }); planHashForRecovery = runner.planSha; return { runner, f }; };

test('M1-C.1 fake handoff releases dependencies only after fake trusted verification', async () => {
  const value = plan([task('first'), task('second', ['first'])]); const { runner, f } = dispatcher(value); const scheduler = new DagScheduler({ plan: value, dispatcher: runner, requiresApproval: () => true }); scheduler.approvePlan({ status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha });
  await scheduler.run(); scheduler.approveTask('first', approved(scheduler, value.tasks[0])); await scheduler.run(); scheduler.approveTask('second', approved(scheduler, value.tasks[1])); const done = await scheduler.run();
  assert.equal(done.status, 'WORKFLOW_COMPLETED'); assert.deepEqual(f.calls.filter(([kind]) => kind === 'execute').map(([, id]) => id), ['session-1:first:1', 'session-1:second:1']); assert.ok(f.calls.every(([kind]) => ['preflight', 'execute', 'status', 'cleanup'].includes(kind)));
});

test('M1-C.1 rejects stale authorization and write scopes before fake runner handoff', async () => {
  const value = plan([task('first')]); const { runner, f } = dispatcher(value); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: 'b'.repeat(64), base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: ['src/other/**'] } };
  await assert.rejects(runner.dispatch(input), /AUTHORIZATION_REQUIRED/); assert.equal(f.calls.length, 0);
});

test('M1-C.1 rejects an approval copied to a different execution before adapter calls', async () => {
  const value = plan([task('first')]); const { runner, f } = dispatcher(value); const approval = { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope };
  await assert.rejects(runner.dispatch({ task: value.tasks[0], execution_id: 'session-1:first:2', approval }), /AUTHORIZATION_REQUIRED/);
  assert.equal(f.calls.length, 0);
});

test('M1-C.1 concurrent dispatches for one approved execution share one adapter call', async () => {
  const value = plan([task('first')]); const { runner, f } = dispatcher(value); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } };
  const [first, second] = await Promise.all([runner.dispatch(input), runner.dispatch(input)]);
  assert.equal(first.status, 'COMPLETED'); assert.deepEqual(second, first); assert.equal(f.calls.filter(([kind]) => kind === 'execute').length, 1);
});

test('M1-C.1 fails closed for unavailable, invalid, timed-out, cancelled, cleanup, duplicate, and recovered fake receipts', async () => {
  const value = plan([task('first')]);
  for (const [name, options, expected] of [
    ['unavailable', { preflight: { ok: false } }, 'FAILED'],
    ['invalid', { execute: async () => ({}) }, 'RECOVERY_REQUIRED'],
    ['rejected', { execute: async request => receipt(request, { status: 'FAILED', verification: { status: 'FAILED', mechanism: 'HOST_VERIFICATION_REQUIRED' } }) }, 'FAILED'],
    ['timed out', { execute: async request => receipt(request, { status: 'TIMED_OUT', verification: { status: 'INCONCLUSIVE', mechanism: 'HOST_VERIFICATION_REQUIRED' } }) }, 'TIMED_OUT'],
    ['cancelled', { execute: async request => receipt(request, { status: 'CANCELLED', verification: { status: 'NOT_EXECUTED', mechanism: 'HOST_VERIFICATION_REQUIRED' } }) }, 'CANCELLED'],
    ['cleanup failed', { cleanup: true }, 'RECOVERY_REQUIRED'],
  ]) {
    const { runner } = dispatcher(value, fake(options)); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } };
    assert.equal((await runner.dispatch(input)).status, expected, name);
  }
  const { runner, f } = dispatcher(value); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } };
  await runner.dispatch(input); await runner.dispatch(input); assert.equal(f.calls.filter(([kind]) => kind === 'execute').length, 1); assert.equal((await runner.recover('session-1:first:2')).status, 'RECOVERY_REQUIRED');
  assert.equal(schedulerStatusForRunner('PENDING_ALLOCATION'), 'DISPATCHED'); assert.equal(schedulerStatusForRunner('RUNNING'), 'RUNNING'); assert.equal(schedulerStatusForRunner('VERIFICATION_PENDING'), 'VERIFYING'); assert.equal(schedulerStatusForRunner('TIMED_OUT'), 'ESCALATED'); assert.equal(schedulerStatusForRunner('CANCELLED'), 'BLOCKED'); assert.equal(schedulerStatusForRunner('RECOVERY_REQUIRED'), 'BLOCKED_RECOVERY');
});

test('M1-C.1 forwards cancellation only to an active fake attempt', async () => {
  const value = plan([task('first')]); const f = fake(); let finish;
  f.adapter.execute = request => new Promise(resolve => { finish = () => resolve(receipt(request, { status: 'CANCELLED', verification: { status: 'NOT_EXECUTED', mechanism: 'HOST_VERIFICATION_REQUIRED' } })); });
  f.adapter.cancel = async request => { f.calls.push(['cancel', request.execution_id]); finish(); };
  const { runner } = dispatcher(value, f); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } };
  const running = runner.dispatch(input); await new Promise(resolve => setImmediate(resolve)); assert.deepEqual(await runner.cancel('session-1:first:1'), { execution_id: 'session-1:first:1', status: 'CANCELLED' }); assert.equal((await running).status, 'CANCELLED'); assert.deepEqual(f.calls.filter(([kind]) => kind === 'cancel'), [['cancel', 'session-1:first:1']]);
});

test('M1-C.1b treats a cancellation race with a successful receipt as recovery-required', async () => {
  const value = plan([task('first')]); const f = fake(); let finish;
  f.adapter.execute = request => new Promise(resolve => { finish = () => resolve(receipt(request)); });
  f.adapter.cancel = async request => { f.calls.push(['cancel', request.execution_id]); };
  const { runner } = dispatcher(value, f); const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } };
  const running = runner.dispatch(input); await new Promise(resolve => setImmediate(resolve)); await runner.cancel('session-1:first:1'); finish();
  assert.equal((await running).status, 'RECOVERY_REQUIRED');
});

test('M1-C.1 scheduler preserves cancelled and recovery-required runner outcomes', async () => {
  for (const [outcome, taskStatus] of [['CANCELLED', 'BLOCKED'], ['RECOVERY_REQUIRED', 'BLOCKED_RECOVERY']]) {
    const value = plan([task('first'), task('second', ['first'])]); const scheduler = new DagScheduler({ plan: value, dispatcher: { async dispatch(request) { return { execution_id: request.execution_id, status: outcome, verification: { ok: false, state: 'INCONCLUSIVE' } }; } } });
    scheduler.approvePlan({ status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha }); const done = await scheduler.run();
    assert.equal(done.tasks.first.status, taskStatus); assert.equal(done.tasks.second.status, 'PENDING'); assert.equal(done.status, 'BLOCKED');
  }
});

test('M1-C.1b persists the bounded trusted attempt journal and never replays every interrupted phase', async () => {
  const value = plan([task('first')]); const { runner } = dispatcher(value); const journals = []; const input = { task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope }, journal: record => journals.push(record) };
  await runner.dispatch(input);
  assert.deepEqual(journals.map(record => record.phase), ['AUTHORIZED', 'PREPARING', 'DISPATCHING', 'RUNNING', 'RESULT_RECEIVED', 'VERIFYING', 'COMPLETED']);
  const final = journals.at(-1);
  assert.equal(final.session_id, 'session-1'); assert.equal(final.workflow_id, runner.planSha); assert.equal(final.approved_base_sha, baseSha); assert.equal(final.execution_id, 'session-1:first:1'); assert.deepEqual(final.authorized_write_scopes, value.tasks[0].write_scope); assert.equal(final.cleanup_status, 'CONFIRMED'); assert.equal(final.verification_status, 'VERIFIED_BY_TRUSTED_MECHANISM');
  const checkpointed = new DagScheduler({ plan: value, dispatcher: { async dispatch() { throw new Error('not used'); } } }); checkpointed.state.tasks.first.execution_id = 'session-1:first:1'; checkpointed.journal(value.tasks[0], journals[0]); checkpointed.journal(value.tasks[0], final);
  assert.equal(checkpointed.snapshot().tasks.first.journal.dispatch_timestamp, journals[0].dispatch_timestamp);
  for (const phase of journals.slice(0, -1)) {
    const state = new DagScheduler({ plan: value, dispatcher: { async dispatch() { throw new Error('must not replay'); } } }).snapshot();
    state.status = 'PLAN_APPROVED'; state.tasks.first = { status: 'RUNNING', attempts: 1, execution_id: 'session-1:first:1', approval: null, journal: phase };
    const restored = new DagScheduler({ plan: value, state, dispatcher: { async dispatch() { throw new Error('must not replay'); } } });
    assert.equal((await restored.run()).tasks.first.status, 'BLOCKED_RECOVERY', phase.phase);
  }
});

test('M1-C.1b rejects bound receipt mismatches, unsupported claims, oversized evidence, and conflicting duplicate receipts', async () => {
  const value = plan([task('first')]);
  for (const [name, mutate] of [
    ['wrong execution', receipt => ({ ...receipt, execution_id: 'other:1' })], ['wrong task', receipt => ({ ...receipt, task_id: 'other' })], ['stale plan', receipt => ({ ...receipt, plan_sha: 'b'.repeat(64) })], ['wrong base', receipt => ({ ...receipt, base_sha: 'b'.repeat(40) })], ['wrong runner', receipt => ({ ...receipt, runner_id: 'other-runner' })], ['scope expansion', receipt => ({ ...receipt, authorized_scopes: ['src/other/**'] })], ['forged trusted claim', receipt => ({ ...receipt, verification: { status: 'VERIFIED_TRUSTED', mechanism: 'HOST_INDEPENDENT_VERIFIER' } })], ['unsupported verification claim', receipt => ({ ...receipt, verification: { ...receipt.verification, claim: 'attested' } })], ['oversized evidence', receipt => ({ ...receipt, evidence: 'x'.repeat(4097) })],
  ]) {
    const { runner } = dispatcher(value, fake({ execute: async request => mutate(receipt(request)) }));
    const result = await runner.dispatch({ task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } });
    assert.equal(result.status, 'RECOVERY_REQUIRED', name);
  }
  const f = fake({ status: request => ({ receipt: receipt(request, { status: 'FAILED', verification: { status: 'FAILED', mechanism: 'HOST_VERIFICATION_REQUIRED' } }) }) }); const { runner } = dispatcher(value, f);
  const result = await runner.dispatch({ task: value.tasks[0], execution_id: 'session-1:first:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session-1', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'first', execution_id: 'session-1:first:1', write_scope: value.tasks[0].write_scope } });
  assert.equal(result.status, 'RECOVERY_REQUIRED');
});
