// Live provider runtime reliability: single-mode refusal, subprocess lifecycle, cancellation, timeouts and output
// limits. Real `codex`/`claude` binaries are never reached: a deterministic fixture is placed first on PATH.
//
// Single mode runs its acceptance through the engine's fixed direct-Node contract in the test sandbox, and is refused
// before any provider when the project does not declare it. Process-lifecycle guarantees are exercised directly on
// the provider primitive (command/cancel/shutdown) over a registered run.
import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { alive, finished, harness, sleep, until } from './live-runner-harness.mjs';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';

const types = run => run.events.map(event => event.type);
const evidence = (h, run) => JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`), 'utf8'));
const marker = (dir, name) => `node -e "require('fs').writeFileSync('${join(dir, name)}','ran')"`;

/** A run registered with the runner (so cancel/shutdown/evidence apply) whose provider calls go through command(). */
function providerRun(h) {
  const cwd = join(h.root, `work-${randomUUID()}`); mkdirSync(cwd);
  const run = { id: randomUUID(), mode: 'provider-lifecycle', projectId: h.project.id, provider: 'codex', repoPath: cwd, sourceRoot: cwd, plan: null, events: [], listeners: new Set(), cliReceipts: [],
    status: 'RUNNING', abort: null, children: new Set(), stopRequested: false, invocations: 0, budget: null, runtime: null, started_at: new Date().toISOString() };
  h.runner.runs.set(run.id, run);
  // The fixture picks its phase from the prompt: "Implement..." or "Independently audit...".
  const call = (provider, phase = 'implementation') => {
    const prompt = phase === 'audit' ? 'Independently audit the work.' : 'Implement the task.';
    const args = provider === 'codex' ? ['exec', '--json', '--cd', cwd, prompt] : ['-p', prompt, '--output-format', 'json'];
    return h.runner.command(run, provider, args, phase);
  };
  return { run, call, cwd };
}

/** Commits a package.json into the harness project so it becomes the run's base. */
function commitPackageJson(h, value) {
  const repo = h.runner.projects.get(h.project.id).repoPath, git = createSafeGit(repositoryIdentity({ repo }));
  writeFileSync(join(repo, 'package.json'), JSON.stringify(value));
  git.run(['add', '--', 'package.json']); git.run(['commit', '-q', '-m', 'fixture package.json'], { config: { 'user.name': 'fixture', 'user.email': 'fixture@invalid' } });
}

test('single mode runs its acceptance as direct `node --test` in the test sandbox: VERIFIED, and npm lifecycle hooks never run', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const markers = join(h.root, 'markers'); mkdirSync(markers);
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { pretest: marker(markers, 'pretest'), test: 'node --test', posttest: marker(markers, 'posttest') } });
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.deepEqual(run.cliReceipts.map(r => [r.provider, r.phase, r.exit_code]), [['codex', 'implementation', 0], ['claude', 'audit', 0]]);
  const started = run.events.filter(event => event.type === 'tests_started');
  assert.ok(started.length && started.every(event => event.command === `${realpathSync(process.execPath)} --test` && event.sandbox === 'deny-default'));
  assert.equal(run.result.tests.final.exit_code, 0); assert.equal(run.result.tests.final.sandbox.kind, 'deny-default');
  assert.deepEqual(readdirSync(markers), [], 'no npm lifecycle script ran');
});

test('single mode is refused at start(), before any provider, when the project does not declare `node --test`', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const markers = join(h.root, 'markers'); mkdirSync(markers);
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { pretest: marker(markers, 'pretest'), test: marker(markers, 'test'), posttest: marker(markers, 'posttest') } });
  for (const provider of ['codex', 'claude']) {
    let refusal; try { h.start(provider); } catch (error) { refusal = error; }
    assert.equal(refusal?.message, 'SINGLE_MODE_TEST_CONTRACT_MISMATCH', provider);
    assert.deepEqual([refusal.detail.contract, refusal.detail.required_script], ['npm test (node --test)', 'node --test']);
  }
  await sleep(500); // nothing was started that could still write
  assert.deepEqual(h.log(), [], 'no provider process started');
  assert.equal(h.runner.runs.size, 0); assert.equal(h.runner.providerInvocations, 0);
  assert.deepEqual(readdirSync(markers), [], 'no test or lifecycle script ran');
  const worktrees = h.runner.projects.get(h.project.id).worktreeRoot;
  assert.deepEqual(existsSync(worktrees) ? readdirSync(worktrees) : [], [], 'no worktree was provisioned');
});

test('a nonzero provider exit fails with the exit code in the receipt', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'exit1' });
  const { run, call } = providerRun(h);
  await assert.rejects(call('claude'), /claude implementation exited 1/);
  assert.equal(run.cliReceipts[0].exit_code, 1); assert.equal(run.invocations, 1);
});

test('a provider that ignores SIGTERM is still stopped at the timeout', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang-ignore-term' }, { providerTimeoutMs: 400, killGraceMs: 300 });
  const { run, call } = providerRun(h);
  await assert.rejects(call('codex'), /timed out/);
  // Under load the provider may be killed before it logs its pid; the receipt proves the whole group is gone either way.
  assert.deepEqual([run.cliReceipts[0].outcome, run.cliReceipts[0].termination], ['TIMEOUT', 'CONFIRMED']);
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'provider exit');
});

test('a timed-out provider receipt records when and how it ended', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' }, { providerTimeoutMs: 300 });
  const { run, call } = providerRun(h);
  await assert.rejects(call('claude'), /timed out/);
  const [receipt] = run.cliReceipts;
  assert.equal(receipt.outcome, 'TIMEOUT'); assert.ok(receipt.finished_at); assert.equal(receipt.signal, 'SIGTERM');
});

test('cancellation stops the provider process group, including children that ignore SIGTERM', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  const pending = call('codex').catch(error => error);
  await until(() => h.log().some(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.equal(h.runner.cancel(run.id), true); assert.equal(run.status, 'CANCELLED');
  await pending;
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'all provider processes to exit');
});

test('cancellation SIGKILLs a SIGTERM-ignoring descendant even after the provider pipes close', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term-nopipe' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  const pending = call('codex').catch(error => error);
  const { grandchild_pid } = await until(() => h.log().find(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.equal(h.runner.cancel(run.id), true);
  assert.equal(run.result.process_termination, 'PENDING');
  assert.equal(await run.terminated, 'CONFIRMED');
  await pending;
  // Checked before the harness cleanup, which would otherwise SIGKILL it for us.
  assert.equal(alive(grandchild_pid), false); assert.equal(h.pids().some(alive), false);
  assert.equal(evidence(h, run).result.process_termination, 'CONFIRMED');
  assert.equal(run.cliReceipts[0].termination, 'CONFIRMED');
});

test('descendants a provider leaves behind after exiting 0 are killed and recorded', { timeout: 30_000 }, async t => {
  const h = harness(t, { audit: 'leaky-audit-pass' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  await call('claude', 'audit');
  const { grandchild_pid } = h.log().find(entry => entry.grandchild_pid);
  assert.equal(alive(grandchild_pid), false);
  assert.deepEqual([run.cliReceipts[0].leaked_descendants, run.cliReceipts[0].termination], [true, 'CONFIRMED']);
});

test('a process group that cannot be confirmed gone is reported UNCONFIRMED within a bound', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' }, { killGraceMs: 200, terminationConfirmMs: 300 });
  const { run, call } = providerRun(h);
  const pending = call('codex').catch(error => error);
  const { pid } = await until(() => h.log()[0], 10_000, 'provider start');
  // Simulate a group member that survives SIGKILL (e.g. stuck in the kernel).
  const kill = process.kill;
  process.kill = (target, sig) => (target === -pid && sig === 0 ? true : kill.call(process, target, sig));
  t.after(() => { process.kill = kill; });
  const began = Date.now();
  h.runner.cancel(run.id);
  assert.equal(await run.terminated, 'UNCONFIRMED');
  assert.ok(Date.now() - began < 3_000, `${Date.now() - began}ms`);
  assert.equal(run.status, 'CANCELLED');
  assert.equal(evidence(h, run).result.process_termination, 'UNCONFIRMED');
  assert.equal(run.cliReceipts[0].termination, 'UNCONFIRMED');
  process.kill = kill; await pending;
});

test('cancellation is terminal, idempotent, does not restart, and appends nothing after run_finished', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' });
  const { run, call } = providerRun(h);
  const pending = call('claude').catch(error => error);
  await until(() => h.log().length === 1, 10_000, 'provider start');
  assert.equal(h.runner.cancel(run.id), true); assert.equal(h.runner.cancel(run.id), false);
  await pending; await sleep(1_000);
  assert.equal(run.status, 'CANCELLED'); assert.equal(run.invocations, 1); assert.equal(h.log().length, 1);
  assert.equal(types(run).at(-1), 'run_finished'); assert.equal(types(run).filter(type => type === 'run_finished').length, 1);
  await assert.rejects(call('claude'), /CANCELLED/, 'a cancelled run starts no further provider');
  assert.equal(h.log().length, 1);
  const saved = evidence(h, run);
  assert.equal(saved.events.at(-1).status, 'CANCELLED'); assert.equal(saved.events.length, run.events.length);
  assert.equal(h.pids().some(alive), false);
});

test('a provider that exits while a detached descendant holds its stdout still completes', { timeout: 30_000 }, async t => {
  const h = harness(t, { audit: 'detached-holder' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  await call('claude', 'audit');
  assert.equal(run.cliReceipts[0].exit_code, 0);
});

test('two concurrent runs are isolated: cancelling one leaves the other to complete', { timeout: 40_000 }, async t => {
  const h = harness(t, { implementation: ['hang', 'ok'] });
  const a = providerRun(h), b = providerRun(h);
  const pendingA = a.call('codex').catch(error => error);
  await until(() => h.log().length === 1, 10_000, 'run A provider');
  const pendingB = b.call('codex');
  await until(() => h.log().length === 2, 10_000, 'run B provider');
  assert.equal(h.runner.cancel(a.run.id), true);
  await pendingB; await pendingA;
  assert.equal(a.run.status, 'CANCELLED'); assert.equal(b.run.status, 'RUNNING');
  assert.equal(b.run.cliReceipts[0].exit_code, 0); assert.notEqual(a.cwd, b.cwd);
  assert.equal(alive(h.log()[0].pid), false);
});

test('excessive provider output is bounded and the provider is stopped', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'flood' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  await assert.rejects(call('claude'), /PROVIDER_OUTPUT_LIMIT/);
  assert.ok(run.events.length < 5_000, `${run.events.length} events`);
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'flooding provider exit');
});

test('a missing provider binary fails explicitly without a hang', { timeout: 30_000 }, async t => {
  const h = harness(t, {});
  const { call } = providerRun(h);
  const path = process.env.PATH; process.env.PATH = join(h.root, 'empty');
  try { await assert.rejects(call('codex'), /ENOENT/); } finally { process.env.PATH = path; }
});

test('shutdown stops active providers and records an explicit interrupted terminal state', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang-ignore-term' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  let persisted = null; run.onFinish = event => { persisted = event; };
  const pending = call('codex').catch(error => error);
  await until(() => h.log().length === 1, 10_000, 'provider start');
  assert.deepEqual(await h.runner.shutdown(), { process_termination: 'CONFIRMED' });
  await pending;
  assert.equal(run.status, 'FAILED'); assert.equal(run.result.error, 'RUN_INTERRUPTED_BY_SHUTDOWN');
  assert.equal(persisted?.status, 'FAILED');
  assert.equal(evidence(h, run).result.process_termination, 'CONFIRMED');
  assert.equal(h.pids().some(alive), false);
});

test('shutdown does not resolve while a pipe-less SIGTERM-ignoring descendant is alive', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term-nopipe' }, { killGraceMs: 300 });
  const { run, call } = providerRun(h);
  const pending = call('codex').catch(error => error);
  await until(() => h.log().some(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.deepEqual(await h.runner.shutdown(), { process_termination: 'CONFIRMED' });
  await pending;
  assert.equal(run.status, 'FAILED'); assert.equal(h.pids().some(alive), false);
});
