import test from 'node:test';
import assert from 'node:assert/strict';
import { FakeLimaTransport } from '../infra/lima/runner-transport.mjs';
import { LimaRunnerController } from '../infra/lima/runner-controller.mjs';
import { LimaCanaryAdapter, canaryRunnerId, verifyCanaryReceipt } from '../infra/lima/canary-adapter.mjs';
import { TrustedRunnerDispatcher } from '../src/trusted-runner.mjs';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';
import { validateCanaryCommand } from '../infra/lima/runner-contract.mjs';

const baseSha = 'a'.repeat(40);
const task = { id: 'canary', owner: 'offline-runner', write_scope: ['fixtures/canary/**'], depends_on: [], acceptance_criteria: ['fixed canary'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['true']] };
const plan = { schema: 'orchestor.plan/v2', objective: 'offline Lima canary', disposable_only: true, tasks: [task] };
const approval = (runner, execution_id = 'session:canary:1') => ({ status: 'APPROVED', operator_authorized: true, session_id: 'session', plan_sha: runner.planSha, base_sha: baseSha, task_id: task.id, execution_id, write_scope: task.write_scope });

function runner(options = {}, runnerPlan = plan) {
  const transport = new FakeLimaTransport(options);
  const controller = new LimaRunnerController({ transport, ownershipPath: join(mkdtempSync(join(tmpdir(), 'orchestor-owner-')), 'ledger.json') });
  const adapter = new LimaCanaryAdapter({ controller });
  const dispatcher = new TrustedRunnerDispatcher({ adapter, plan: runnerPlan, sessionId: 'session', baseSha, runnerId: canaryRunnerId, hostVerifier: verifyCanaryReceipt });
  return { transport, dispatcher };
}

test('M1-C.3-R2 drives the real controller through FakeLimaTransport and verifies copied host bytes', async () => {
  const { transport, dispatcher } = runner();
  const result = await dispatcher.dispatch({ task, execution_id: 'session:canary:1', approval: approval(dispatcher) });
  assert.equal(result.status, 'COMPLETED', JSON.stringify(result));
  assert.equal(result.verification.ok, true);
  assert.ok(transport.getInvocations().some(call => call.argv[0] === 'create'));
  assert.ok(transport.getInvocations().some(call => call.argv[0] === 'delete'));
  assert.equal(transport.getInvocations().some(call => call.argv.includes('codex') || call.argv.includes('claude')), false);
});

test('M1-C.3-R2 rejects forged guest stdout and invalid captured output', async () => {
  const { dispatcher } = runner({ taskStdout: 'forged output\n', guestReceiptStdout: 'ORCHESTOR_CANARY_V1\n' });
  const result = await dispatcher.dispatch({ task, execution_id: 'session:canary:1', approval: approval(dispatcher) });
  assert.equal(result.status, 'RECOVERY_REQUIRED');
  assert.equal(result.verification.ok, false);
});

test('M1-C.3-R3 collision is quarantined and never issues stop or delete', async () => {
  const transport = new FakeLimaTransport(); const id = 'orchestor-session-canary-1-collision';
  transport.instances.set(id, { status: 'Running', files: new Map() });
  const controller = new LimaRunnerController({ transport, ownershipPath: join(mkdtempSync(join(tmpdir(), 'orchestor-owner-')), 'ledger.json') });
  await assert.rejects(controller.allocateInstance(id, { sessionId: 'session', planSha: 'a'.repeat(64), taskId: 'canary', attemptId: 'session:canary:1' }), /INSTANCE_ALREADY_EXISTS/);
  await assert.rejects(controller.cleanup(id, 'canary:1'), /CLEANUP_UNCONFIRMED/);
  assert.equal(transport.instances.has(id), true);
  assert.equal(transport.getInvocations().some(call => ['stop', 'delete'].includes(call.argv[0])), false);
});

test('M1-C.3-R3 persists confirmed ownership and refuses modified fixture or injected canary argv', async () => {
  const transport = new FakeLimaTransport(); const dir = mkdtempSync(join(tmpdir(), 'orchestor-owner-')); const ledger = join(dir, 'ledger.json');
  const controller = new LimaRunnerController({ transport, ownershipPath: ledger }); const id = 'orchestor-session-canary-1-durable';
  await controller.allocateInstance(id, { sessionId: 'session', planSha: 'a'.repeat(64), taskId: 'canary', attemptId: 'session:canary:1' });
  controller.ownershipRegistry.close();
  const restored = new LimaRunnerController({ transport, ownershipPath: ledger });
  assert.equal(restored.ownershipRegistry.getRecord(id).created, true);
  const fixture = join(dir, 'modified.js'); writeFileSync(fixture, 'process.stdout.write("bad\\n")');
  const altered = new LimaRunnerController({ transport, ownershipPath: join(dir, 'altered.json'), canaryFixturePath: fixture });
  await assert.rejects(altered.deployCanaryFixture(id), /CANARY_FIXTURE_HASH_MISMATCH/);
  for (const argv of [['node', '-e', 'id'], ['node', '--eval', 'id'], ['bash', '-c', 'id'], ['git', '-c', 'core.pager=id', 'log'], ['/tmp/x', '/tmp/orchestor-canary-v1.js'], ['/usr/bin/node', '/tmp/orchestor-canary-v1.js', 'extra']]) assert.throws(() => validateCanaryCommand(argv), /COMMAND_POLICY_VIOLATION/);
});

test('M1-C.3-R3 terminal journal persistence failure blocks recovery without a second dispatch', async () => {
  const dependent = { ...task, id: 'next', depends_on: ['canary'], write_scope: ['fixtures/next/**'] }; const workflowPlan = { ...plan, tasks: [task, dependent] };
  const { dispatcher } = runner({}, workflowPlan);
  let failed = false; const scheduler = new DagScheduler({ plan: workflowPlan, dispatcher, retries: 1, requiresApproval: () => true, checkpoint: state => { if (!failed && state.tasks.canary?.journal?.phase === 'COMPLETED') { failed = true; throw new Error('ORCH_M0D_JOURNAL_PERSIST'); } } });
  scheduler.approvePlan({ status: 'APPROVED', plan_sha: dispatcher.planSha });
  await scheduler.run(); scheduler.approveTask('canary', approval(dispatcher));
  const state = await scheduler.run();
  assert.equal(state.tasks.canary.status, 'BLOCKED_RECOVERY', JSON.stringify(state.events)); assert.equal(state.tasks.next.status, 'PENDING'); assert.equal(state.tasks.canary.attempts, 1);
});
