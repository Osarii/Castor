import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createPlan, approve, next, inspect } from '../src/executor.mjs';
import { StateStore } from '../src/state-store.mjs';
import { receiptHash } from '../src/contracts.mjs';
import { validateProposal } from '../src/providers.mjs';
import { auditProposal, integrateProposal, invokeAuthorized } from '../src/provider-bridge.mjs';
import { pinnedWorktreeIdentity } from '../src/git-worktrees.mjs';
import { createSafeGit } from '../src/safe-git.mjs';
import { fixture } from './helpers.mjs';

const sha = value => createHash('sha256').update(value).digest('hex');
function ready(t) { const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' }); const scheduled = next({ stateFile: f.stateFile }); return { f, created, scheduled, task: f.plan.tasks[0] }; }
function proposal(created, task, attemptId, content, base = created.base_sha) { return { schema: 'orchestor.proposal/v1', plan_sha: created.plan_hash, task_id: task.id, attempt_id: attemptId, provider: task.provider.name, model: task.provider.model, base_sha: base, files: [{ path: 'src/first/result.txt', sha256: sha(content) }], execution_receipt: { synthetic: true } }; }
function saveProposed(store, created, task, attemptId, value) { store.authorizeProvider(task.id, attemptId, {}); store.saveProposal(task.id, attemptId, value); }
function saveApprovedAudit(store, created, task, attemptId, value, base = created.base_sha) { store.saveAudit(task.id, attemptId, { schema: 'orchestor.audit/v1', task_id: task.id, attempt_id: attemptId, plan_sha: created.plan_hash, base_sha: base, status: 'APPROVED', checks: [] }); return approveProposal(store, created, task, attemptId, value, base); }
function approveProposal(store, created, task, attemptId, value, base = created.base_sha) { return store.approveTask(task.id, attemptId, { token: 'I_APPROVE_ORCHESTOR_PROPOSAL', plan_sha: created.plan_hash, task_id: task.id, attempt_id: attemptId, proposal_sha: receiptHash(value), audit_sha: receiptHash({ schema: 'orchestor.audit/v1', task_id: task.id, attempt_id: attemptId, plan_sha: created.plan_hash, base_sha: base, status: 'APPROVED', checks: [] }), base_sha: base }); }

test('audit never grants approval; unavailable isolation does not execute verification', async t => {
  const { f, created, scheduled, task } = ready(t); const outside = join(f.root, 'outside'); const content = 'safe\n'; mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); writeFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), content); task.verification_commands = [[process.execPath, '-e', `require('node:fs').writeFileSync(${JSON.stringify(outside)}, 'bad')`]];
  const value = proposal(created, task, 'attempt-one', content); const store = new StateStore(f.stateFile); saveProposed(store, created, task, 'attempt-one', value); const audit = await auditProposal({ store, taskId: task.id, attemptId: 'attempt-one' }); assert.equal(audit.status, 'REJECTED'); assert.equal(inspect(f.stateFile).tasks[task.id].status, 'AWAITING_INFERENCE_APPROVAL'); assert.equal(readFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), 'utf8'), content); assert.throws(() => integrateProposal({ store, taskId: task.id, attemptId: 'attempt-one' }), /INTEGRATION_REQUIRED/); store.close(); assert.equal(Boolean(await import('node:fs').then(fs => fs.existsSync(outside))), false);
});

test('human proposal receipt binds proposal, audit, and current HEAD', t => {
  const { f, created, scheduled, task } = ready(t); const content = 'approved\n'; mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); writeFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), content); const value = proposal(created, task, 'attempt-two', content); const store = new StateStore(f.stateFile); saveProposed(store, created, task, 'attempt-two', value); store.saveAudit(task.id, 'attempt-two', { schema: 'orchestor.audit/v1', task_id: task.id, attempt_id: 'attempt-two', plan_sha: created.plan_hash, base_sha: created.base_sha, status: 'APPROVED', checks: [] });
  assert.throws(() => store.approveTask(task.id, 'attempt-two', { token: 'I_APPROVE_ORCHESTOR_PROPOSAL', plan_sha: created.plan_hash, task_id: task.id, attempt_id: 'attempt-two', proposal_sha: '0'.repeat(64), audit_sha: '0'.repeat(64), base_sha: created.base_sha }), /INVALID_TASK_APPROVAL/);
  approveProposal(store, created, task, 'attempt-two', value); assert.equal(inspect(f.stateFile).tasks[task.id].status, 'APPROVED'); store.close();
});

test('integration commits locally and the dependent task provisions from the new HEAD', t => {
  const { f, created, scheduled, task } = ready(t); const content = 'committed\n'; mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); writeFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), content); const value = proposal(created, task, 'attempt-three', content); const store = new StateStore(f.stateFile); saveProposed(store, created, task, 'attempt-three', value); saveApprovedAudit(store, created, task, 'attempt-three', value); const receipt = integrateProposal({ store, taskId: task.id, attemptId: 'attempt-three' }); assert.match(receipt.payload.commit_sha, /^[0-9a-f]{40}$/); store.close(); const state = inspect(f.stateFile); assert.equal(state.tasks[task.id].status, 'APPLIED'); assert.equal(state.current_sha, receipt.payload.commit_sha); assert.equal(readFileSync(join(f.repo, 'src/first/result.txt'), 'utf8'), content); assert.equal(next({ stateFile: f.stateFile }).task_id, 'second-task');
});

test('continuing task inference binds authorization to the current integration SHA', async t => {
  const { f, created, scheduled, task } = ready(t); const content = 'continued\n'; mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); writeFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), content); const value = proposal(created, task, 'attempt-six', content); const store = new StateStore(f.stateFile); saveProposed(store, created, task, 'attempt-six', value); saveApprovedAudit(store, created, task, 'attempt-six', value); integrateProposal({ store, taskId: task.id, attemptId: 'attempt-six' });
  const second = f.plan.tasks[1]; next({ stateFile: f.stateFile }); const state = inspect(f.stateFile); assert.notEqual(state.current_sha, created.base_sha);
  const authorization = { token: 'I_AUTHORIZE_ORCHESTOR_INFERENCE', plan_hash: created.plan_hash, base_sha: state.current_sha, provider: second.provider.name, model: second.provider.model, budget: second.provider.budget };
  await assert.rejects(invokeAuthorized({ store, taskId: second.id, attemptId: 'attempt-seven', executable: process.execPath, prompt: '{}', authorization }), /ORCH_M05B2_ISOLATION_UNAVAILABLE/);
  await assert.rejects(invokeAuthorized({ store, taskId: second.id, attemptId: 'attempt-seven', executable: process.execPath, prompt: '{}', authorization: { ...authorization, base_sha: created.base_sha } }), /ORCH_M05B2_INFERENCE_AUTHORIZATION_REQUIRED/); store.close();
});

test('proposal validation rejects symlink files and production rejects forged isolation', async t => {
  const { f, created, scheduled, task } = ready(t); const outside = join(f.root, 'outside.txt'); writeFileSync(outside, 'outside\n'); mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); symlinkSync(outside, join(scheduled.worktree.path, 'src/first/result.txt')); const value = proposal(created, task, 'attempt-four', 'outside\n'); const store = new StateStore(f.stateFile); const git = createSafeGit(pinnedWorktreeIdentity(store, task.id)); assert.throws(() => validateProposal({ proposalText: JSON.stringify(value), planSha: created.plan_hash, task, attemptId: 'attempt-four', baseSha: created.base_sha, git }), /PROPOSAL_SYMLINK/);
  await assert.rejects(invokeAuthorized({ store, taskId: task.id, attemptId: 'attempt-four', executable: process.execPath, prompt: '{}', authorization: { token: 'I_AUTHORIZE_ORCHESTOR_INFERENCE', plan_hash: created.plan_hash, base_sha: created.base_sha, provider: task.provider.name, model: task.provider.model, budget: task.provider.budget }, isolation: { status: 'VERIFIED', wrap: argv => argv } }), /ISOLATION_UNAVAILABLE/); store.close();
});

test('interrupted integration remains blocked after restart and a stale HEAD cannot integrate', async t => {
  const { f, created, scheduled, task } = ready(t); const content = 'recover\n'; mkdirSync(join(scheduled.worktree.path, 'src/first'), { recursive: true }); writeFileSync(join(scheduled.worktree.path, 'src/first/result.txt'), content); const value = proposal(created, task, 'attempt-five', content); let store = new StateStore(f.stateFile); saveProposed(store, created, task, 'attempt-five', value); saveApprovedAudit(store, created, task, 'attempt-five', value); execFileSync('git', ['-C', f.repo, 'commit', '--allow-empty', '-qm', 'outside advance']); assert.throws(() => integrateProposal({ store, taskId: task.id, attemptId: 'attempt-five' }), /INTEGRATION_REQUIRED/); store.close();
  store = new StateStore(f.stateFile); store.db.prepare('UPDATE run SET current_sha=?').run(created.base_sha); store.beginIntegration(task.id, 'attempt-five'); store.close(); assert.deepEqual((await import('../src/executor.mjs')).verify(f.stateFile).recovered, [task.id]); assert.equal(inspect(f.stateFile).tasks[task.id].status, 'BLOCKED_RECOVERY');
});
