import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { FakeLimaTransport } from '../infra/lima/runner-transport.mjs';
import { LimaRunnerController } from '../infra/lima/runner-controller.mjs';
import { LimaCanaryAdapter, canaryRunnerId, verifyCanaryReceipt, ORCHESTOR_CANARY_V1 } from '../infra/lima/canary-adapter.mjs';
import { TrustedRunnerDispatcher } from '../src/trusted-runner.mjs';
import { OWNERSHIP_STATES } from '../infra/lima/runner-contract.mjs';

function createTestSetup(options = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'orchestor-p567-'));
  const ledger = join(dir, 'ownership.json');
  const transport = new FakeLimaTransport(options);
  const controller = new LimaRunnerController({ transport, ownershipPath: ledger });
  return { dir, ledger, transport, controller };
}

// -------------------------------------------------------------
// P7: NEVER DELETE A VM WITHOUT VERIFIED IDENTITY AND OWNERSHIP
// -------------------------------------------------------------

test('P7-REPRO-1: deleteInstance refuses unowned instance and does not execute delete', async () => {
  const { transport, controller } = createTestSetup();
  const unownedId = 'orchestor-unowned-vm-1';
  transport.instances.set(unownedId, { status: 'Stopped', files: new Map() });

  await assert.rejects(
    () => controller.deleteInstance(unownedId, 'canary:1'),
    /OWNERSHIP_NOT_PROVEN|OWNERSHIP_UNREGISTERED/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'delete'), false);
});

test('P7-REPRO-2: deleteInstance refuses quarantined instance and never executes delete', async () => {
  const { transport, controller } = createTestSetup();
  const quarantinedId = 'orchestor-quarantined-vm-1';
  transport.instances.set(quarantinedId, { status: 'Stopped', files: new Map() });
  controller.ownershipRegistry.quarantine(quarantinedId, 'COLLISION_TEST');

  await assert.rejects(
    () => controller.deleteInstance(quarantinedId, 'canary:1'),
    /OWNERSHIP_QUARANTINED/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'delete'), false);
});

test('P7-REPRO-3: deleteInstance refuses attempt ID mismatch', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-nonce1';
  await controller.allocateInstance(instanceId, {
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
  });

  await assert.rejects(
    () => controller.deleteInstance(instanceId, 'task:2'),
    /OWNERSHIP_ATTEMPT_MISMATCH/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'delete'), false);
});

test('P7-REPRO-4: deleteInstance refuses deletion if creation was not confirmed (created !== true)', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-unconfirmed';
  controller.ownershipRegistry.registerAttempt({
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
    instanceId,
  });
  // record exists with created: false
  transport.instances.set(instanceId, { status: 'Stopped', files: new Map() });

  await assert.rejects(
    () => controller.deleteInstance(instanceId, 'session:task:1'),
    /OWNERSHIP_CREATION_UNVERIFIED/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'delete'), false);
});

test('P7-REPRO-5: stopInstance refuses unowned or quarantined instance without sending limactl stop', async () => {
  const { transport, controller } = createTestSetup();
  const unownedId = 'orchestor-unowned-running';
  transport.instances.set(unownedId, { status: 'Running', files: new Map() });

  await assert.rejects(
    () => controller.stopInstance(unownedId, 30000, 'canary:1'),
    /OWNERSHIP_NOT_PROVEN|OWNERSHIP_UNREGISTERED/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'stop'), false);
});

test('P7-REPRO-6: updateState refuses transitions out of QUARANTINED', async () => {
  const { controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-quarantine-lock';
  controller.ownershipRegistry.registerAttempt({
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
    instanceId,
  });
  controller.ownershipRegistry.quarantine(instanceId, 'MANUAL_QUARANTINE_TEST');

  assert.throws(
    () => controller.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.RUNNING),
    /OWNERSHIP_QUARANTINE_LOCKED/
  );
});

test('P7-REPRO-7: reconcileHostInstances quarantines unowned orphan VM and refuses deletion', async () => {
  const { transport, controller } = createTestSetup();
  const orphanId = 'orchestor-orphan-untracked';
  transport.instances.set(orphanId, { status: 'Stopped', files: new Map() });

  const reconciliation = await controller.reconcileInstances();
  assert.equal(reconciliation.unownedCount, 1);
  assert.deepEqual(reconciliation.unownedInstances, [orphanId]);

  // Record must now be in quarantined map
  assert.ok(controller.ownershipRegistry.isQuarantined(orphanId));

  // Refuse deletion
  await assert.rejects(
    () => controller.deleteInstance(orphanId, 'any:1'),
    /OWNERSHIP_QUARANTINED/
  );
  assert.equal(transport.getInvocations().some(c => c.argv[0] === 'delete'), false);
});

// -------------------------------------------------------------
// P5: NEVER REPORT AMBIGUOUS VM CREATION AS CONFIRMED CLEANUP
// -------------------------------------------------------------

test('P5-REPRO-1: partial create failure quarantines instance and cleanup fails closed', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-partial';
  const originalExecFile = transport.execFile.bind(transport);
  transport.execFile = async (executable, argv, options) => {
    if (argv[0] === 'create') {
      transport.instances.set(instanceId, { status: 'Stopped', files: new Map() });
      return { exitCode: 1, stdout: '', stderr: 'mocked partial create failure', durationMs: 10, timedOut: false, aborted: false };
    }
    return originalExecFile(executable, argv, options);
  };

  await assert.rejects(
    () => controller.allocateInstance(instanceId, { sessionId: 'session', planSha: 'a'.repeat(64), taskId: 'task', attemptId: 'session:task:1' }),
    /INSTANCE_CREATION_FAILED/
  );

  // Now cleanup must fail closed with CLEANUP_UNCONFIRMED, and instance must be quarantined
  await assert.rejects(
    () => controller.cleanup(instanceId, 'session:task:1'),
    /CLEANUP_UNCONFIRMED/
  );

  const record = controller.ownershipRegistry.getRecord(instanceId);
  assert.equal(record.lifecycleState, OWNERSHIP_STATES.QUARANTINED);
});

test('P5-REPRO-2: failed create without host instance never reports confirmed cleanup through adapter', async () => {
  const { transport, controller } = createTestSetup();
  const adapter = new LimaCanaryAdapter({ controller });
  const task = { id: 'canary', owner: 'runner', write_scope: ['fixtures/**'], depends_on: [], acceptance_criteria: ['canary'], provider: { name: 'codex', model: 'mock', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['true']] };
  const plan = { schema: 'orchestor.plan/v2', objective: 'canary workflow test', disposable_only: true, tasks: [task] };
  const dispatcher = new TrustedRunnerDispatcher({
    adapter,
    plan,
    sessionId: 'session',
    baseSha: 'a'.repeat(40),
    runnerId: canaryRunnerId,
    hostVerifier: verifyCanaryReceipt,
  });

  // Force allocateInstance to fail cleanly without leaving a host instance
  controller.allocateInstance = async () => {
    throw new Error('ALLOCATE_FAILED');
  };

  const approval = {
    status: 'APPROVED',
    operator_authorized: true,
    session_id: 'session',
    plan_sha: dispatcher.planSha,
    base_sha: 'a'.repeat(40),
    task_id: 'canary',
    execution_id: 'session:canary:1',
    write_scope: task.write_scope,
  };

  const journalEntries = [];
  const result = await dispatcher.dispatch({
    task,
    execution_id: 'session:canary:1',
    approval,
    journal: record => journalEntries.push(record),
  });

  assert.equal(result.status, 'RECOVERY_REQUIRED');
  // Check the terminal journal entry: cleanup_status MUST NOT be CONFIRMED!
  const terminalJournal = journalEntries.find(j => j.phase === 'COMPLETED');
  assert.ok(terminalJournal, 'COMPLETED journal entry must exist');
  assert.equal(terminalJournal.cleanup_status, 'FAILED');
  assert.notEqual(terminalJournal.cleanup_status, 'CONFIRMED', 'Must not report CONFIRMED cleanup for uncreated/failed VM');
});

test('P5-REPRO-3: failed startInstance marks RECOVERY_REQUIRED and cleans up allocated instance', async () => {
  const { transport, controller } = createTestSetup();
  const adapter = new LimaCanaryAdapter({ controller });
  const task = { id: 'canary', owner: 'runner', write_scope: ['fixtures/**'], depends_on: [], acceptance_criteria: ['canary'], provider: { name: 'codex', model: 'mock', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['true']] };
  const plan = { schema: 'orchestor.plan/v2', objective: 'canary workflow test', disposable_only: true, tasks: [task] };
  const dispatcher = new TrustedRunnerDispatcher({
    adapter,
    plan,
    sessionId: 'session',
    baseSha: 'a'.repeat(40),
    runnerId: canaryRunnerId,
    hostVerifier: verifyCanaryReceipt,
  });

  // Make startInstance fail
  controller.startInstance = async () => {
    throw new Error('MOCKED_START_FAILURE');
  };

  const approval = {
    status: 'APPROVED',
    operator_authorized: true,
    session_id: 'session',
    plan_sha: dispatcher.planSha,
    base_sha: 'a'.repeat(40),
    task_id: 'canary',
    execution_id: 'session:canary:1',
    write_scope: task.write_scope,
  };

  const journalEntries = [];
  const result = await dispatcher.dispatch({
    task,
    execution_id: 'session:canary:1',
    approval,
    journal: record => journalEntries.push(record),
  });

  // Uncertainty in start produces RECOVERY_REQUIRED
  assert.equal(result.status, 'RECOVERY_REQUIRED');
  const terminalJournal = journalEntries.find(j => j.phase === 'COMPLETED');
  assert.ok(terminalJournal);
  assert.equal(terminalJournal.terminal_outcome, 'RECOVERY_REQUIRED');
});

test('P5-REPRO-4: host restart with running/allocating instances reconciles to QUARANTINED without silent adoption', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-running';
  controller.ownershipRegistry.registerAttempt({
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
    instanceId,
  });
  controller.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.RUNNING);
  transport.instances.set(instanceId, { status: 'Running', files: new Map() });

  const reconciliation = await controller.reconcileInstances();
  assert.equal(reconciliation.interruptedCount, 1);
  assert.equal(reconciliation.interruptedAttempts[0].instanceId, instanceId);

  // Instance is now quarantined
  assert.ok(controller.ownershipRegistry.isQuarantined(instanceId));
  const record = controller.ownershipRegistry.getRecord(instanceId);
  assert.equal(record.lifecycleState, OWNERSHIP_STATES.QUARANTINED);
});

test('P5-REPRO-5: conflicting inventory (missing from inventory while in-flight) reconciles to QUARANTINED', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-missing';
  controller.ownershipRegistry.registerAttempt({
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
    instanceId,
  });
  controller.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.ALLOCATING);
  // Do NOT add to transport.instances - simulates VM missing from host list

  const reconciliation = await controller.reconcileInstances();
  assert.equal(reconciliation.interruptedCount, 1);
  assert.equal(reconciliation.interruptedAttempts[0].instanceId, instanceId);
  assert.ok(controller.ownershipRegistry.isQuarantined(instanceId));
});

test('P5-REPRO-6: cleanup failure (delete -f fails) quarantines instance and raises CLEANUP_FAILED', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-cleanfail';
  await controller.allocateInstance(instanceId, {
    sessionId: 'session',
    planSha: 'a'.repeat(64),
    taskId: 'task',
    attemptId: 'session:task:1',
  });

  // Force limactl delete -f to fail
  const originalExecFile = transport.execFile.bind(transport);
  transport.execFile = async (executable, argv, options) => {
    if (argv[0] === 'delete') {
      return { exitCode: 1, stdout: '', stderr: 'mocked delete failure', durationMs: 10, timedOut: false, aborted: false };
    }
    return originalExecFile(executable, argv, options);
  };

  await assert.rejects(
    () => controller.cleanup(instanceId, 'session:task:1'),
    /CLEANUP_FAILED/
  );

  // Check that instance is quarantined
  assert.ok(controller.ownershipRegistry.isQuarantined(instanceId));
  const record = controller.ownershipRegistry.getRecord(instanceId);
  assert.equal(record.lifecycleState, OWNERSHIP_STATES.QUARANTINED);
});

// -------------------------------------------------------------
// P6: NEVER TRUST FORGED GUEST RESULTS
// -------------------------------------------------------------

test('P6-REPRO-1: verifyCanaryReceipt rejects wrong execution_id in evidence', async () => {
  const request = {
    session_id: 'session',
    plan_sha: 'a'.repeat(64),
    base_sha: 'b'.repeat(40),
    task: { id: 'canary', write_scope: ['fixtures/**'] },
    execution_id: 'canary:1',
  };
  const receipt = {
    execution_id: 'canary:1',
    status: 'COMPLETED',
    runner_id: canaryRunnerId(request),
    verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' },
    evidence: JSON.stringify({
      schema: 'orchestor.canary-evidence/v1',
      fixture_id: ORCHESTOR_CANARY_V1.id,
      session_id: request.session_id,
      plan_sha: request.plan_sha,
      base_sha: request.base_sha,
      task_id: 'canary',
      attempt_id: 'canary:999', // FORGED wrong execution/attempt ID
      runner_id: canaryRunnerId(request),
      instance_id: 'orchestor-mock-instance',
      exit_code: 0,
      output: ORCHESTOR_CANARY_V1.output,
      output_digest: ORCHESTOR_CANARY_V1.digest,
    }),
  };

  const verdict = await verifyCanaryReceipt(receipt, request);
  assert.equal(verdict.status, 'FAILED');
});

test('P6-REPRO-2: verifyCanaryReceipt rejects wrong task_id in evidence', async () => {
  const request = {
    session_id: 'session',
    plan_sha: 'a'.repeat(64),
    base_sha: 'b'.repeat(40),
    task: { id: 'canary', write_scope: ['fixtures/**'] },
    execution_id: 'canary:1',
  };
  const receipt = {
    execution_id: 'canary:1',
    status: 'COMPLETED',
    runner_id: canaryRunnerId(request),
    verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' },
    evidence: JSON.stringify({
      schema: 'orchestor.canary-evidence/v1',
      fixture_id: ORCHESTOR_CANARY_V1.id,
      session_id: request.session_id,
      plan_sha: request.plan_sha,
      base_sha: request.base_sha,
      task_id: 'different-task', // FORGED wrong task
      attempt_id: 'canary:1',
      runner_id: canaryRunnerId(request),
      instance_id: 'orchestor-mock-instance',
      exit_code: 0,
      output: ORCHESTOR_CANARY_V1.output,
      output_digest: ORCHESTOR_CANARY_V1.digest,
    }),
  };

  const verdict = await verifyCanaryReceipt(receipt, request);
  assert.equal(verdict.status, 'FAILED');
});

test('P6-REPRO-3: verifyCanaryReceipt rejects candidate claiming VERIFIED_TRUSTED directly', async () => {
  const request = {
    session_id: 'session',
    plan_sha: 'a'.repeat(64),
    base_sha: 'b'.repeat(40),
    task: { id: 'canary', write_scope: ['fixtures/**'] },
    execution_id: 'canary:1',
  };
  const receipt = {
    execution_id: 'canary:1',
    status: 'COMPLETED',
    runner_id: canaryRunnerId(request),
    verification: { status: 'VERIFIED_TRUSTED', mechanism: 'GUEST_ASSERTION' }, // FORGED claim
    evidence: JSON.stringify({
      schema: 'orchestor.canary-evidence/v1',
      fixture_id: ORCHESTOR_CANARY_V1.id,
      session_id: request.session_id,
      plan_sha: request.plan_sha,
      base_sha: request.base_sha,
      task_id: 'canary',
      attempt_id: 'canary:1',
      runner_id: canaryRunnerId(request),
      instance_id: 'orchestor-mock-instance',
      exit_code: 0,
      output: ORCHESTOR_CANARY_V1.output,
      output_digest: ORCHESTOR_CANARY_V1.digest,
    }),
  };

  const verdict = await verifyCanaryReceipt(receipt, request);
  assert.equal(verdict.status, 'FAILED');
});

test('P6-REPRO-4: verifyCanaryReceipt rejects incorrect output digest / tampered output', async () => {
  const request = {
    session_id: 'session',
    plan_sha: 'a'.repeat(64),
    base_sha: 'b'.repeat(40),
    task: { id: 'canary', write_scope: ['fixtures/**'] },
    execution_id: 'canary:1',
  };
  const receipt = {
    execution_id: 'canary:1',
    status: 'COMPLETED',
    runner_id: canaryRunnerId(request),
    verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' },
    evidence: JSON.stringify({
      schema: 'orchestor.canary-evidence/v1',
      fixture_id: ORCHESTOR_CANARY_V1.id,
      session_id: request.session_id,
      plan_sha: request.plan_sha,
      base_sha: request.base_sha,
      task_id: 'canary',
      attempt_id: 'canary:1',
      runner_id: canaryRunnerId(request),
      instance_id: 'orchestor-mock-instance',
      exit_code: 0,
      output: 'TAMPERED_OUTPUT\n', // TAMPERED content
      output_digest: ORCHESTOR_CANARY_V1.digest,
    }),
  };

  const verdict = await verifyCanaryReceipt(receipt, request);
  assert.equal(verdict.status, 'FAILED');
});

test('P6-REPRO-5: verifyCanaryReceipt rejects contradictory status (COMPLETED candidate but exit_code != 0)', async () => {
  const request = {
    session_id: 'session',
    plan_sha: 'a'.repeat(64),
    base_sha: 'b'.repeat(40),
    task: { id: 'canary', write_scope: ['fixtures/**'] },
    execution_id: 'canary:1',
  };
  const receipt = {
    execution_id: 'canary:1',
    status: 'COMPLETED',
    runner_id: canaryRunnerId(request),
    verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' },
    evidence: JSON.stringify({
      schema: 'orchestor.canary-evidence/v1',
      fixture_id: ORCHESTOR_CANARY_V1.id,
      session_id: request.session_id,
      plan_sha: request.plan_sha,
      base_sha: request.base_sha,
      task_id: 'canary',
      attempt_id: 'canary:1',
      runner_id: canaryRunnerId(request),
      instance_id: 'orchestor-mock-instance',
      exit_code: 1, // CONTRADICTORY: non-zero exit code in completed canary
      output: ORCHESTOR_CANARY_V1.output,
      output_digest: ORCHESTOR_CANARY_V1.digest,
    }),
  };

  const verdict = await verifyCanaryReceipt(receipt, request);
  assert.equal(verdict.status, 'FAILED');
});

test('P6-REPRO-6: dispatcher rejects oversized evidence (> 4096 bytes) as INVALID_RECEIPT', async () => {
  const { controller } = createTestSetup();
  const adapter = new LimaCanaryAdapter({ controller });
  const task = { id: 'canary', owner: 'runner', write_scope: ['fixtures/**'], depends_on: [], acceptance_criteria: ['canary'], provider: { name: 'codex', model: 'mock', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['true']] };
  const plan = { schema: 'orchestor.plan/v2', objective: 'canary workflow test', disposable_only: true, tasks: [task] };
  const dispatcher = new TrustedRunnerDispatcher({
    adapter,
    plan,
    sessionId: 'session',
    baseSha: 'a'.repeat(40),
    runnerId: canaryRunnerId,
    hostVerifier: verifyCanaryReceipt,
  });

  const oversizedEvidence = 'X'.repeat(4097);
  const forgedReceipt = {
    execution_id: 'session:canary:1',
    attempt_id: 'session:canary:1',
    session_id: 'session',
    plan_sha: dispatcher.planSha,
    base_sha: 'a'.repeat(40),
    task_id: 'canary',
    runner_id: canaryRunnerId({ session_id: 'session', execution_id: 'session:canary:1' }),
    authorized_scopes: task.write_scope,
    status: 'COMPLETED',
    verification: { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' },
    transport: 'TESTED_WITH_FAKE_LIMA',
    evidence: oversizedEvidence,
  };

  adapter.execute = async () => forgedReceipt;

  const approval = {
    status: 'APPROVED',
    operator_authorized: true,
    session_id: 'session',
    plan_sha: dispatcher.planSha,
    base_sha: 'a'.repeat(40),
    task_id: 'canary',
    execution_id: 'session:canary:1',
    write_scope: task.write_scope,
  };

  const result = await dispatcher.dispatch({
    task,
    execution_id: 'session:canary:1',
    approval,
  });

  assert.equal(result.status, 'RECOVERY_REQUIRED');
  assert.equal(result.verification.reason, 'ORCH_M1C1_INVALID_RECEIPT');
});

test('P6-REPRO-7: captureCanaryOutput rejects symlinks and oversized guest files', async () => {
  const { transport, controller } = createTestSetup();
  const instanceId = 'orchestor-session-task-1-canary';
  const taskId = 'canary';

  // Case 1: Symlink in target path
  transport.execFile = async (executable, argv, options) => {
    if (argv[0] === 'copy') {
      const target = argv[2];
      symlinkSync('/dev/null', target);
      return { exitCode: 0, stdout: '', stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }
    return { exitCode: 0, stdout: '', stderr: '', durationMs: 5, timedOut: false, aborted: false };
  };

  await assert.rejects(
    () => controller.captureCanaryOutput(instanceId, taskId),
    /CANARY_OUTPUT_UNTRUSTED/
  );

  // Case 2: Oversized output file (> maxStdoutBytes)
  transport.execFile = async (executable, argv, options) => {
    if (argv[0] === 'copy') {
      const target = argv[2];
      writeFileSync(target, 'A'.repeat(200));
      return { exitCode: 0, stdout: '', stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }
    return { exitCode: 0, stdout: '', stderr: '', durationMs: 5, timedOut: false, aborted: false };
  };

  await assert.rejects(
    () => controller.captureCanaryOutput(instanceId, taskId, { maxStdoutBytes: 100 }),
    /CANARY_OUTPUT_UNTRUSTED/
  );
});

