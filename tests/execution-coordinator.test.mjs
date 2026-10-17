import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fixture } from './helpers.mjs';
import { ExecutionCoordinator } from '../src/execution-coordinator.mjs';

const verified = () => ({ status: 'VERIFIED' });
const authorization = (state, task) => ({ token: 'I_AUTHORIZE_ORCHESTOR_EXECUTION', plan_sha: state.plan_sha, base_sha: state.base_sha, task_id: task.id, provider: task.provider.name, model: task.provider.model, budget: task.provider.budget });
test('M0 fake execution is SHA-bound, single-use, audited, and awaits integration approval', async t => {
  const f = fixture(t); const file = join(f.root, 'state', 'm0.json');
  const runner = async ({ worktree }) => { mkdirSync(join(worktree, 'src/first'), { recursive: true }); writeFileSync(join(worktree, 'src/first', 'result.txt'), 'fake provider\n'); return { ok: true, declared: { provider: 'fake-codex' } }; };
  const c = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: verified, runner }); const prepared = c.prepare({ plan: f.plan, taskId: 'first-task' });
  assert.equal(prepared.status, 'AWAITING_APPROVAL'); assert.throws(() => c.approve({}), /AUTHORIZATION_REQUIRED/); c.approve(authorization(c.state, f.plan.tasks[0]));
  const done = await c.start(); assert.equal(done.status, 'AWAITING_INTEGRATION_APPROVAL'); assert.deepEqual(done.events.map(event => event.status), ['AWAITING_APPROVAL', 'APPROVED', 'WORKTREE_READY', 'RUNNING', 'AUDITING', 'AWAITING_INTEGRATION_APPROVAL']); await assert.rejects(c.start(), /NOT_READY/);
});
test('M0 refuses unavailable isolation and marks an ambiguous restart for recovery', async t => {
  const f = fixture(t); const file = join(f.root, 'state', 'm0.json'); const c = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: () => ({ status: 'UNAVAILABLE' }), runner: async () => ({ ok: true }) }); c.prepare({ plan: f.plan, taskId: 'first-task' }); c.approve(authorization(c.state, f.plan.tasks[0]));
  await assert.rejects(c.start(), /ISOLATION_UNAVAILABLE/); c.state.status = 'RUNNING'; c.save(); const recovered = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); assert.equal(recovered.state.status, 'BLOCKED_RECOVERY');
});
test('M0 cancellation is persisted and labelled simulated without a provider invocation', async t => {
  const f = fixture(t); const file = join(f.root, 'state', 'm0.json');
  const runner = ({ signal }) => new Promise(resolve => signal.addEventListener('abort', () => resolve({ ok: false, outcome: 'CANCELLED' }), { once: true }));
  const c = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: verified, runner, simulated: true });
  c.prepare({ plan: f.plan, taskId: 'first-task' }); c.approve(authorization(c.state, f.plan.tasks[0]));
  const started = c.start(); await new Promise(resolve => setImmediate(resolve)); c.cancel(); const done = await started;
  assert.equal(done.status, 'CANCELLED'); assert.ok(done.events.every(event => event.payload.simulation === 'SIMULATED'));
});
test('M0 rejects an invalid repository identity before granting execution authority', t => {
  const f = fixture(t); let calls = 0; const c = new ExecutionCoordinator({ file: join(f.root, 'state', 'm0.json'), repo: join(f.root, 'missing-repo'), disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: verified, runner: async () => { calls += 1; return { ok: true }; } });
  assert.throws(() => c.prepare({ plan: f.plan, taskId: 'first-task' }), /DISPOSABLE_BOUNDARY/); assert.equal(calls, 0);
});
test('M0 rejects unsafe Git metadata and an unsafe repository state before dispatch', async t => {
  const f = fixture(t); const file = join(f.root, 'state', 'm0.json'); let calls = 0; const c = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: verified, runner: async () => { calls += 1; return { ok: true }; } });
  c.prepare({ plan: f.plan, taskId: 'first-task' }); c.approve(authorization(c.state, f.plan.tasks[0])); unlinkSync(join(f.repo, '.git', 'config')); symlinkSync('/etc/hosts', join(f.repo, '.git', 'config'));
  await assert.rejects(c.start(), /DISPOSABLE_BOUNDARY/); assert.equal(calls, 0);

  const clean = fixture(t); const blocked = new ExecutionCoordinator({ file: join(clean.root, 'state', 'm0.json'), repo: clean.repo, disposableRoot: clean.root, worktreeRoot: clean.worktreeRoot, isolation: verified, runner: async () => { calls += 1; return { ok: true }; } });
  blocked.prepare({ plan: clean.plan, taskId: 'first-task' }); blocked.approve(authorization(blocked.state, clean.plan.tasks[0])); writeFileSync(join(clean.repo, 'README.md'), 'dirty\n');
  await assert.rejects(blocked.start(), /DISPOSABLE_BOUNDARY/); assert.equal(calls, 0);
});
test('M0 audits ignored and out-of-scope files before running verification', async t => {
  const f = fixture(t); const file = join(f.root, 'state', 'm0.json');
  writeFileSync(join(f.repo, '.gitignore'), 'node_modules/\n'); execFileSync('git', ['-C', f.repo, 'add', '.gitignore']); execFileSync('git', ['-C', f.repo, 'commit', '-qm', 'ignore generated files']);
  const runner = async ({ worktree }) => { mkdirSync(join(worktree, 'src', 'first'), { recursive: true }); mkdirSync(join(worktree, 'node_modules', '.bin'), { recursive: true }); writeFileSync(join(worktree, 'src', 'first', 'result.txt'), 'ok\n'); writeFileSync(join(worktree, 'node_modules', '.bin', 'planted'), 'no\n'); return { ok: true }; };
  const c = new ExecutionCoordinator({ file, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot, isolation: verified, runner }); c.prepare({ plan: f.plan, taskId: 'first-task' }); c.approve(authorization(c.state, f.plan.tasks[0]));
  const done = await c.start(); const audit = done.events.at(-1).payload;
  assert.equal(done.status, 'FAILED'); assert.deepEqual(audit.checks, []); assert.ok(audit.files.includes('node_modules/.bin/planted')); assert.ok(audit.scope.violations.some(value => value.code === 'OUT_OF_SCOPE' && value.path === 'node_modules/.bin/planted')); assert.equal(audit.scope.changes.find(value => value.path === 'node_modules/.bin/planted').ignored, true);
});
