import test from 'node:test';
import assert from 'node:assert/strict';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';
import { TrustedRunnerDispatcher } from '../src/trusted-runner.mjs';
import { LimaCanaryAdapter, ORCHESTOR_CANARY_V1, canaryRunnerId, verifyCanaryReceipt } from '../infra/lima/canary-adapter.mjs';

const baseSha = 'a'.repeat(40);
const task = (id, depends_on = []) => ({ id, owner: 'offline-runner', write_scope: [`fixtures/${id}/**`], depends_on, acceptance_criteria: ['The fixed offline canary receipt is independently verified.'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['true']] });
const plan = () => ({ schema: 'orchestor.plan/v2', objective: 'Run the deterministic offline Lima canary without a provider.', disposable_only: true, tasks: [task('canary'), task('next', ['canary'])] });

class FakeLimaController {
  constructor({ result = 'COMPLETED', cleanupError = false } = {}) { this.result = result; this.cleanupError = cleanupError; this.instances = new Set(); this.calls = []; }
  getTransportType() { return 'TESTED_WITH_FAKE_LIMA'; }
  async preflight() { return { ok: true }; }
  generateInstanceId(session, taskId, attempt) { return `orchestor-${session}-${taskId}-${attempt}`.toLowerCase(); }
  async allocateInstance(id) { this.instances.add(id); this.calls.push(['allocate', id]); }
  async startInstance(id) { this.calls.push(['start', id]); }
  async confirmGuestReady(id) { this.calls.push(['ready', id]); }
  async deploySupervisor(id) { this.calls.push(['supervisor', id]); }
  async executeCanaryTask(id, taskId, options) { this.calls.push(['execute', id, taskId, options]); return { status: this.result, exit_code: this.result === 'COMPLETED' ? 0 : 1, host_stdout: this.result === 'COMPLETED' ? 'ORCHESTOR_CANARY_V1\n' : '' }; }
  async cancelTask(id) { this.calls.push(['cancel', id]); }
  async cleanup(id) { this.calls.push(['cleanup', id]); if (this.cleanupError) throw new Error('delete failed'); this.instances.delete(id); }
}

function setup(options = {}) {
  const value = plan(); const controller = new FakeLimaController(options); const adapter = new LimaCanaryAdapter({ controller });
  const runner = new TrustedRunnerDispatcher({ adapter, plan: value, sessionId: 'session', baseSha, runnerId: canaryRunnerId, hostVerifier: options.hostVerifier ?? (({ receipt, request }) => verifyCanaryReceipt(receipt, request)) });
  const scheduler = new DagScheduler({ plan: value, dispatcher: runner, requiresApproval: () => true, checkpoint: options.checkpoint });
  scheduler.approvePlan({ status: 'APPROVED', plan_sha: runner.planSha });
  const approve = id => scheduler.approveTask(id, { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: runner.planSha, base_sha: baseSha, task_id: id, execution_id: `session:${id}:1`, write_scope: value.tasks.find(item => item.id === id).write_scope });
  return { value, controller, adapter, runner, scheduler, approve };
}

test('M1-C.2 completes the fixed fake-Lima canary, journals it, then releases the dependent task', async () => {
  const journals = []; const { scheduler, controller, approve } = setup({ checkpoint: state => journals.push(state) });
  await scheduler.run(); approve('canary'); await scheduler.run(); approve('next'); const done = await scheduler.run();
  assert.equal(ORCHESTOR_CANARY_V1.id, 'ORCHESTOR_CANARY_V1'); assert.equal(done.status, 'WORKFLOW_COMPLETED'); assert.equal(done.tasks.canary.status, 'COMPLETED'); assert.equal(done.tasks.next.status, 'COMPLETED');
  assert.equal(controller.calls.filter(([kind]) => kind === 'execute').length, 2); assert.ok(journals.some(state => state.tasks.canary.journal?.cleanup_status === 'CONFIRMED'));
});

test('M1-C.2 restart, duplicate dispatch, cancellation, timeout, and cleanup failure fail closed', async () => {
  const interrupted = setup(); const state = interrupted.scheduler.snapshot(); state.tasks.canary = { status: 'RUNNING', attempts: 1, execution_id: 'canary:1', approval: null, journal: { phase: 'RUNNING' } };
  const restored = new DagScheduler({ plan: interrupted.value, state, dispatcher: interrupted.runner }); assert.equal((await restored.run()).tasks.canary.status, 'BLOCKED_RECOVERY');
  const duplicate = setup(); const input = { task: duplicate.value.tasks[0], execution_id: 'session:canary:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: duplicate.runner.planSha, base_sha: baseSha, task_id: 'canary', execution_id: 'session:canary:1', write_scope: duplicate.value.tasks[0].write_scope } };
  await duplicate.runner.dispatch(input); await duplicate.runner.dispatch(input); assert.equal(duplicate.controller.calls.filter(([kind]) => kind === 'execute').length, 1);
  const timeout = setup({ result: 'TIMED_OUT' }); assert.equal((await timeout.runner.dispatch({ ...input, task: timeout.value.tasks[0], approval: { ...input.approval, plan_sha: timeout.runner.planSha } })).status, 'TIMED_OUT');
  const cleanup = setup({ cleanupError: true }); assert.equal((await cleanup.runner.dispatch({ ...input, task: cleanup.value.tasks[0], approval: { ...input.approval, plan_sha: cleanup.runner.planSha } })).status, 'RECOVERY_REQUIRED');
});

test('M1-C.2 rejects wrong bindings and invalid independent verification without releasing dependents', async () => {
  const wrong = setup({ hostVerifier: async () => ({ status: 'VERIFIED_TRUSTED', mechanism: 'NOT_AN_INDEPENDENT_VERIFIER' }) }); const input = { task: wrong.value.tasks[0], execution_id: 'session:canary:1', approval: { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: wrong.runner.planSha, base_sha: baseSha, task_id: 'canary', execution_id: 'session:canary:1', write_scope: wrong.value.tasks[0].write_scope } };
  assert.equal((await wrong.runner.dispatch(input)).status, 'RECOVERY_REQUIRED');
  const stale = setup(); await assert.rejects(stale.runner.dispatch({ ...input, task: stale.value.tasks[0], approval: { ...input.approval, plan_sha: 'b'.repeat(64) } }), /AUTHORIZATION_REQUIRED/);
  const wrongTask = setup(); await assert.rejects(wrongTask.runner.dispatch({ ...input, task: { ...wrongTask.value.tasks[0], id: 'other-task' }, approval: { ...input.approval, plan_sha: wrongTask.runner.planSha } }), /TASK_BINDING/);
  const wrongAttempt = setup(); const execute = wrongAttempt.adapter.execute.bind(wrongAttempt.adapter); wrongAttempt.adapter.execute = async request => ({ ...(await execute(request)), attempt_id: 'canary:2' });
  assert.equal((await wrongAttempt.runner.dispatch({ ...input, task: wrongAttempt.value.tasks[0], approval: { ...input.approval, plan_sha: wrongAttempt.runner.planSha } })).status, 'RECOVERY_REQUIRED');
  const cancelled = setup(); const running = cancelled.runner.dispatch({ task: cancelled.value.tasks[0], execution_id: 'session:canary:1', approval: { ...input.approval, plan_sha: cancelled.runner.planSha } }); await new Promise(resolve => setImmediate(resolve)); await assert.rejects(cancelled.runner.cancel('wrong:1'), /EXECUTION_NOT_ACTIVE/); await running;
});

test('M1-C.2 requires both a successful fixed fixture and independent verification', async () => {
  const wrongOutput = setup({ result: 'COMPLETED' }); wrongOutput.controller.executeCanaryTask = async () => ({ status: 'COMPLETED', exit_code: 0, host_stdout: 'guest-forged-output\n' });
  const wrongApproval = { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: wrongOutput.runner.planSha, base_sha: baseSha, task_id: 'canary', execution_id: 'session:canary:1', write_scope: wrongOutput.value.tasks[0].write_scope };
  assert.equal((await wrongOutput.runner.dispatch({ task: wrongOutput.value.tasks[0], execution_id: 'session:canary:1', approval: wrongApproval })).status, 'RECOVERY_REQUIRED');
  const failed = setup({ result: 'COMPLETED' }); failed.controller.executeCanaryTask = async () => ({ status: 'COMPLETED', exit_code: 1, host_stdout: 'ORCHESTOR_CANARY_V1\n' });
  const approval = { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: failed.runner.planSha, base_sha: baseSha, task_id: 'canary', execution_id: 'session:canary:1', write_scope: failed.value.tasks[0].write_scope };
  const outcome = await failed.runner.dispatch({ task: failed.value.tasks[0], execution_id: 'session:canary:1', approval }); assert.equal(outcome.status, 'FAILED'); assert.equal(outcome.verification.ok, false);
  assert.throws(() => new LimaCanaryAdapter({ controller: { getTransportType: () => 'LIMA_QEMU_DISPOSABLE' } }), /CONTROLLER_REQUIRED/);
});

test('M1-C.2 never touches unrelated VM identifiers', async () => {
  const { controller, runner, value } = setup(); controller.instances.add('unrelated-user-vm'); const approval = { status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: runner.planSha, base_sha: baseSha, task_id: 'canary', execution_id: 'session:canary:1', write_scope: value.tasks[0].write_scope };
  await runner.dispatch({ task: value.tasks[0], execution_id: 'session:canary:1', approval }); assert.ok(controller.instances.has('unrelated-user-vm'));
});
