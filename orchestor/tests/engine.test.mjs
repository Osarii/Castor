import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';
import { createPlan, approve, inspect, next, verify } from '../src/executor.mjs';
import { headSha } from '../src/git-worktrees.mjs';
import { StateStore } from '../src/state-store.mjs';
import { runCommand } from '../src/broker.mjs';
import { nextReady } from '../src/dag.mjs';
import { fixture } from './helpers.mjs';

test('persists approval and provisions a disposable worktree without changing parent files', t => {
  const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot });
  assert.throws(() => approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: 'a'.repeat(40), token: 'I_APPROVE_ORCHESTOR_PLAN' }), /INVALID_APPROVAL/);
  approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' });
  const result = next({ stateFile: f.stateFile }); assert.equal(result.status, 'AWAITING_INFERENCE_APPROVAL'); assert.equal(result.provider_invocations, 0);
  assert.equal(execFileSync('git', ['-C', f.repo, 'status', '--porcelain'], { encoding: 'utf8' }), '');
  assert.equal(inspect(f.stateFile).tasks['first-task'].status, 'AWAITING_INFERENCE_APPROVAL'); assert.equal(next({ stateFile: f.stateFile }).provider_invocations, 0);
});
test('rejects a stale approval when the approved base changes', t => {
  const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot });
  execFileSync('git', ['-C', f.repo, 'commit', '--allow-empty', '-qm', 'advance']);
  assert.throws(() => approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' }), /STALE_APPROVAL/);
});
test('restart recovery blocks an interrupted provisioning operation instead of retrying it', t => {
  const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' });
  const store = new StateStore(f.stateFile); store.beginProvision('first-task'); store.close();
  assert.deepEqual(verify(f.stateFile).recovered, ['first-task']); assert.equal(inspect(f.stateFile).tasks['first-task'].status, 'BLOCKED_RECOVERY');
});
test('command broker times out a local process and keeps cwd inside its boundary', async t => {
  const f = fixture(t); const result = await runCommand([process.execPath, '-e', 'setTimeout(() => {}, 500)'], { cwd: f.root, allowedRoot: f.root, timeoutMs: 25 }); assert.equal(result.outcome, 'TIMED_OUT');
  await assert.rejects(runCommand(['echo', 'no'], { cwd: '/', allowedRoot: f.root, timeoutMs: 25 }), /CWD_ESCAPE/);
});
test('rejects a symlinked disposable repository before a worktree mutation', t => {
  const f = fixture(t); const external = fixture(t); const alias = join(f.root, 'repo-alias'); symlinkSync(external.repo, alias); const before = readFileSync(join(external.repo, '.git', 'HEAD'), 'utf8');
  assert.throws(() => createPlan({ file: f.planFile, stateFile: f.stateFile, repo: alias, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }), /DISPOSABLE_BOUNDARY/);
  assert.equal(readFileSync(join(external.repo, '.git', 'HEAD'), 'utf8'), before); assert.equal(execFileSync('git', ['-C', external.repo, 'branch', '--list', 'task/*'], { encoding: 'utf8' }), '');
});
test('broker excludes ambient environment, contains output, and rejects symlinked cwd', async t => {
  const f = fixture(t); const canary = 'ORCH_TEST_CANARY'; const previous = process.env[canary]; process.env[canary] = 'secret'; t.after(() => { if (previous === undefined) delete process.env[canary]; else process.env[canary] = previous; });
  const env = await runCommand([process.execPath, '-e', `process.stdout.write(process.env.${canary} || 'absent')`], { cwd: f.root, allowedRoot: f.root, timeoutMs: 5000 }); assert.equal(env.stdout, 'absent');
  const output = await runCommand([process.execPath, '-e', "process.stdout.write('x'.repeat(250000))"], { cwd: f.root, allowedRoot: f.root, timeoutMs: 5000 }); assert.equal(output.outcome, 'OUTPUT_LIMIT'); assert.equal(output.stderr, ''); assert.ok(output.stdout_bytes > 64 * 1024);
  const alias = join(f.root, 'cwd-alias'); symlinkSync('/', alias); await assert.rejects(runCommand(['echo', 'no'], { cwd: alias, allowedRoot: f.root, timeoutMs: 25 }), /CWD_ESCAPE/);
});
test('verify blocks a modified receipt and transitions require provisioning', t => {
  const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); const store = new StateStore(f.stateFile); assert.throws(() => store.awaitInference('first-task', { path: 'x', branch: 'task/x' }), /TASK_NOT_PROVISIONING/); store.db.prepare("UPDATE receipts SET hash=? WHERE seq=1").run('0'.repeat(64)); store.close();
  assert.deepEqual(verify(f.stateFile), { status: 'BLOCKED', reason: 'ORCH_M05B1_RECEIPT_CORRUPT', provider_invocations: 0 }); assert.equal(created.receipt.kind, 'PROPOSAL_RECEIVED');
});
test('receipt corruption blocks approval and provisioning without side effects', t => {
  const approval = fixture(t); const proposed = createPlan({ file: approval.planFile, stateFile: approval.stateFile, repo: approval.repo, disposableRoot: approval.root, worktreeRoot: approval.worktreeRoot }); let store = new StateStore(approval.stateFile); store.db.prepare("UPDATE receipts SET hash=? WHERE seq=1").run('0'.repeat(64)); store.close();
  assert.throws(() => approve({ stateFile: approval.stateFile, planHash: proposed.plan_hash, baseSha: proposed.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' }), /RECEIPT_CORRUPT/); store = new StateStore(approval.stateFile); assert.equal(store.snapshot().approved_at, null); store.close();
  const execution = fixture(t); const created = createPlan({ file: execution.planFile, stateFile: execution.stateFile, repo: execution.repo, disposableRoot: execution.root, worktreeRoot: execution.worktreeRoot }); approve({ stateFile: execution.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' }); store = new StateStore(execution.stateFile); store.db.prepare("UPDATE receipts SET hash=? WHERE seq=1").run('0'.repeat(64)); store.close();
  assert.throws(() => next({ stateFile: execution.stateFile }), /RECEIPT_CORRUPT/); assert.equal(existsSync(join(execution.worktreeRoot, 'first-task')), false); store = new StateStore(execution.stateFile); assert.equal(store.snapshot().tasks['first-task'].status, 'PENDING'); store.close();
});
test('state files stay inside the disposable root and reject symlinked paths before creation', t => {
  const f = fixture(t); const outside = join(f.root, '..', `${basename(f.root)}-outside`, 'engine.db');
  assert.throws(() => createPlan({ file: f.planFile, stateFile: outside, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }), /DISPOSABLE_BOUNDARY/); assert.equal(existsSync(outside), false);
  const alias = join(f.root, 'state-alias'); symlinkSync(f.root, alias, 'dir'); const throughAlias = join(alias, 'engine.db');
  assert.throws(() => createPlan({ file: f.planFile, stateFile: throughAlias, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }), /DISPOSABLE_BOUNDARY/); assert.equal(existsSync(throughAlias), false);
  createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); const fileAlias = join(f.root, 'state-file-alias'); symlinkSync(f.stateFile, fileAlias);
  assert.throws(() => inspect(fileAlias), /DISPOSABLE_BOUNDARY/);
});
test('rejects worktree roots nested in the primary repository before Git mutation', t => {
  const f = fixture(t); assert.throws(() => createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.repo }), /DISPOSABLE_BOUNDARY/);
  assert.equal(execFileSync('git', ['-C', f.repo, 'status', '--porcelain'], { encoding: 'utf8' }), ''); assert.equal(existsSync(join(f.repo, 'first-task')), false);
});
test('dependent readiness requires APPLIED while independent tasks continue', t => {
  const { plan } = fixture(t); plan.tasks.push({ id: 'third-task', owner: 'worker-c', write_scope: ['src/third/**'], depends_on: [], acceptance_criteria: ['The independent task continues when another path is blocked.'], provider: { name: 'codex', model: 'offline-test-model', budget: { timeout_ms: 1000, context_bytes: 4096, output_bytes: 16384 } }, verification_commands: [[process.execPath, '--version']] });
  assert.equal(nextReady(plan, { 'first-task': 'APPROVED', 'second-task': 'PENDING', 'third-task': 'PENDING' }).id, 'third-task'); assert.equal(nextReady(plan, { 'first-task': 'APPROVED', 'second-task': 'PENDING', 'third-task': 'BLOCKED_RECOVERY' }), null); assert.equal(nextReady(plan, { 'first-task': 'APPLIED', 'second-task': 'PENDING', 'third-task': 'BLOCKED_RECOVERY' }).id, 'second-task');
});
