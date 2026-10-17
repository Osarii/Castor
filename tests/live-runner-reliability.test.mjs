// Live provider runtime reliability: subprocess lifecycle, cancellation,
// timeouts, output limits, and host-evidence integrity. Real `codex`/`claude`
// binaries are never reached: a deterministic fixture is placed first on PATH.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { alive, finished, harness, sleep, until } from './live-runner-harness.mjs';

const types = run => run.events.map(event => event.type);
const evidence = (h, run) => JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`), 'utf8'));

test('a clean run verifies only from host evidence and records exit-0 receipts', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const run = h.start('codex');
  const final = await finished(run);
  assert.equal(final.status, 'VERIFIED');
  assert.deepEqual(run.cliReceipts.map(r => [r.provider, r.phase, r.exit_code]), [['codex', 'implementation', 0], ['claude', 'audit', 0]]);
  assert.equal(run.result.tests.final.exit_code, 0);
  assert.equal(types(run).at(-1), 'run_finished');
  assert.equal(evidence(h, run).result.verified, true);
});

test('a nonzero provider exit fails the run with the exit code in the receipt', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'exit1' });
  const run = h.start('claude');
  const final = await finished(run);
  assert.equal(final.status, 'FAILED');
  assert.match(run.result.error, /claude implementation exited 1/);
  assert.equal(run.cliReceipts[0].exit_code, 1);
  assert.equal(run.invocations, 1);
});

test('a provider that exits 0 before emitting any events cannot pass the audit', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'silent-exit0' });
  const final = await finished(h.start('codex'));
  assert.equal(final.status, 'FAILED');
  assert.equal(final.result.error, 'AUDIT_JSON_INVALID');
});

test('malformed provider output fails closed', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'malformed' });
  const final = await finished(h.start('claude'));
  assert.equal(final.status, 'FAILED');
  assert.equal(final.result.error, 'AUDIT_JSON_INVALID');
});

test('a JSON line split across output chunks is reassembled', { timeout: 100_000 }, async t => {
  for (const implementer of ['codex', 'claude']) {
    const h = harness(t, { implementation: 'impl-pass', audit: 'audit-partial' });
    assert.equal((await finished(h.start(implementer), 45_000)).status, 'VERIFIED', implementer);
  }
});

test('an AI message saying PASS does not establish success', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-text-pass' });
  const final = await finished(h.start('codex'));
  assert.equal(final.status, 'FAILED');
  assert.notEqual(final.result.verified, true);
});

test('an audit PASS cannot override failing deterministic tests', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-failing-test', audit: 'audit-pass', correction: 'ok' });
  const run = h.start('codex');
  const final = await finished(run, 50_000);
  assert.equal(final.status, 'FAILED');
  assert.equal(final.result.verified, false);
  assert.notEqual(final.result.tests.final.exit_code, 0);
  assert.equal(final.result.corrections.at(-1).outcome, 'LIMIT_REACHED');
  assert.equal(run.invocations, 6);
});

test('test output printed by provider-written tests cannot falsify the test receipt counts', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-spoof-summary', audit: 'audit-pass' });
  const run = h.start('codex');
  await finished(run);
  const report = run.result.tests.final;
  assert.equal(report.exit_code, 0);
  assert.deepEqual([report.total, report.passed, report.failed], [1, 1, 0]);
});

test('a provider that ignores SIGTERM is still stopped at the timeout and the run terminates', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang-ignore-term' }, { providerTimeoutMs: 400, killGraceMs: 300 });
  const run = h.start('codex');
  const final = await finished(run, 10_000);
  assert.equal(final.status, 'FAILED');
  assert.match(run.result.error, /timed out/);
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'provider exit');
});

test('a timed-out provider receipt records when and how it ended', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' }, { providerTimeoutMs: 300 });
  const run = h.start('claude');
  await finished(run, 10_000);
  const [receipt] = run.cliReceipts;
  assert.equal(receipt.outcome, 'TIMEOUT');
  assert.ok(receipt.finished_at);
  assert.equal(receipt.signal, 'SIGTERM');
});

test('cancellation stops the provider process group, including children that ignore SIGTERM', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term' }, { killGraceMs: 300 });
  const run = h.start('codex');
  await until(() => h.log().some(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.equal(h.runner.cancel(run.id), true);
  assert.equal(run.status, 'CANCELLED');
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'all provider processes to exit');
});

test('cancellation SIGKILLs a SIGTERM-ignoring descendant even after the provider pipes close', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term-nopipe' }, { killGraceMs: 300 });
  const run = h.start('codex');
  const { grandchild_pid } = await until(() => h.log().find(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.equal(h.runner.cancel(run.id), true);
  assert.equal(run.result.process_termination, 'PENDING');
  assert.equal(await run.terminated, 'CONFIRMED');
  // Checked before the harness cleanup, which would otherwise SIGKILL it for us.
  assert.equal(alive(grandchild_pid), false);
  assert.equal(h.pids().some(alive), false);
  assert.equal(evidence(h, run).result.process_termination, 'CONFIRMED');
  assert.equal(run.cliReceipts[0].termination, 'CONFIRMED');
});

test('descendants a provider leaves behind after exiting 0 are killed and recorded', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'leaky-audit-pass' }, { killGraceMs: 300 });
  const run = h.start('codex');
  const final = await finished(run, 15_000);
  const { grandchild_pid } = h.log().find(entry => entry.grandchild_pid);
  assert.equal(alive(grandchild_pid), false);
  const audit = run.cliReceipts.find(receipt => receipt.phase === 'audit');
  assert.deepEqual([audit.leaked_descendants, audit.termination], [true, 'CONFIRMED']);
  assert.equal(final.status, 'VERIFIED');
});

test('a process group that cannot be confirmed gone is reported UNCONFIRMED within a bound', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' }, { killGraceMs: 200, terminationConfirmMs: 300 });
  const run = h.start('codex');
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
});

test('a run cancelled during its final deterministic tests is never VERIFIED', { timeout: 40_000 }, async t => {
  const h = harness(t, { implementation: 'impl-slow-pass', audit: 'audit-pass' }, { killGraceMs: 300 }, { ORCH_FAKE_SLOW_MS: '1500' });
  const run = h.start('codex');
  await until(() => run.events.some(event => event.type === 'tests_started' && event.phase === 'final'), 25_000, 'final tests');
  h.runner.cancel(run.id);
  assert.equal(await run.terminated, 'CONFIRMED');
  await sleep(2_500); // long enough for the slow test to have passed had it survived
  assert.equal(run.status, 'CANCELLED');
  assert.notEqual(run.result.verified, true);
  assert.equal(evidence(h, run).events.at(-1).status, 'CANCELLED');
  assert.notEqual(evidence(h, run).result.verified, true);
  assert.equal(h.pids().some(alive), false);
});

test('cancellation is terminal, idempotent, does not restart, and appends nothing after run_finished', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang' });
  const run = h.start('claude');
  await until(() => h.log().length === 1, 10_000, 'provider start');
  assert.equal(h.runner.cancel(run.id), true);
  assert.equal(h.runner.cancel(run.id), false);
  await sleep(1_000);
  assert.equal(run.status, 'CANCELLED');
  assert.equal(run.invocations, 1);
  assert.equal(h.log().length, 1);
  assert.equal(types(run).at(-1), 'run_finished');
  assert.equal(types(run).filter(type => type === 'run_finished').length, 1);
  const saved = evidence(h, run);
  assert.equal(saved.events.at(-1).status, 'CANCELLED');
  assert.equal(saved.events.length, run.events.length);
  assert.deepEqual(run.result, saved.result);
  assert.equal(h.pids().some(alive), false);
});

test('cancelling while deterministic tests run appends nothing after run_finished', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-test-ignore-term', audit: 'audit-pass' }, { killGraceMs: 300 });
  const run = h.start('codex');
  await until(() => types(run).includes('tests_started'), 15_000, 'tests_started');
  await sleep(300);
  assert.equal(h.runner.cancel(run.id), true);
  await sleep(1_500);
  assert.deepEqual(types(run).slice(types(run).indexOf('run_finished')), ['run_finished']);
  assert.equal(run.invocations, 1);
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'stuck test process to exit');
});

test('deterministic tests that ignore SIGTERM cannot hang the run past the test timeout', { timeout: 40_000 }, async t => {
  const h = harness(t, { implementation: 'impl-test-ignore-term', audit: 'audit-pass' }, { testTimeoutMs: 1_000, killGraceMs: 300 });
  const final = await finished(h.start('codex'), 20_000);
  assert.equal(final.status, 'FAILED');
  await until(() => h.pids().length >= 2 && h.pids().every(pid => !alive(pid)), 5_000, 'stuck test processes to exit');
});

test('a provider that exits while a detached descendant holds its stdout still completes', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'detached-holder' }, { killGraceMs: 300 });
  const final = await finished(h.start('codex'), 10_000);
  assert.equal(final.status, 'VERIFIED');
});

test('two concurrent runs are isolated: cancelling one leaves the other to verify', { timeout: 40_000 }, async t => {
  const h = harness(t, { implementation: ['hang', 'impl-pass'], audit: 'audit-pass' });
  const a = h.start('codex');
  await until(() => h.log().length === 1, 10_000, 'run A provider');
  const b = h.start('codex');
  await until(() => h.log().length === 2, 10_000, 'run B provider');
  assert.equal(h.runner.cancel(a.id), true);
  const final = await finished(b, 30_000);
  assert.equal(a.status, 'CANCELLED');
  assert.equal(final.status, 'VERIFIED');
  assert.notEqual(a.repoPath, b.repoPath);
  assert.equal(alive(h.log()[0].pid), false);
});

test('excessive provider output is bounded and the provider is stopped', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'flood' }, { killGraceMs: 300 });
  const run = h.start('claude');
  const final = await finished(run, 15_000);
  assert.equal(final.status, 'FAILED');
  assert.equal(run.result.error, 'PROVIDER_OUTPUT_LIMIT');
  assert.ok(run.events.length < 5_000, `${run.events.length} events`);
  await until(() => h.pids().every(pid => !alive(pid)), 5_000, 'flooding provider exit');
});

test('excessive output from deterministic tests is bounded in memory and events', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-test-flood', audit: 'audit-pass' }, {}, { ORCH_FAKE_FLOOD_KB: '20000' });
  const run = h.start('codex');
  await finished(run, 50_000);
  const testEvents = run.events.filter(event => event.type === 'test_output');
  const textBytes = testEvents.reduce((sum, event) => sum + event.text.length, 0);
  assert.ok(textBytes <= 1_000_000, `${textBytes} bytes of test_output event text retained`);
  assert.ok(run.result.tests.final.output.length <= 6_000);
});

test('a missing provider binary fails explicitly without a hang', { timeout: 30_000 }, async t => {
  const h = harness(t, {});
  const path = process.env.PATH; process.env.PATH = join(h.root, 'empty');
  let final; try { final = await finished(h.start('codex'), 10_000); } finally { process.env.PATH = path; }
  assert.equal(final.status, 'FAILED');
  assert.match(final.result.error, /ENOENT/);
});

test('shutdown stops active providers and records an explicit interrupted terminal state', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'hang-ignore-term' }, { killGraceMs: 300 });
  let persisted = null;
  const run = h.runner.start({ projectId: h.project.id, provider: 'codex', text: 'Add an add(a, b) function with tests.', owner: 'o', sessionId: 's', onFinish: event => { persisted = event; } });
  await until(() => h.log().length === 1, 10_000, 'provider start');
  assert.deepEqual(await h.runner.shutdown(), { process_termination: 'CONFIRMED' });
  assert.equal(run.status, 'FAILED');
  assert.equal(run.result.error, 'RUN_INTERRUPTED_BY_SHUTDOWN');
  assert.equal(persisted?.status, 'FAILED');
  assert.equal(existsSync(join(h.root, 'evidence', `${run.id}.json`)), true);
  assert.equal(evidence(h, run).result.process_termination, 'CONFIRMED');
  assert.equal(h.pids().some(alive), false);
});

test('shutdown does not resolve while a pipe-less SIGTERM-ignoring descendant is alive', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'grandchild-ignore-term-nopipe' }, { killGraceMs: 300 });
  const run = h.start('codex');
  await until(() => h.log().some(entry => entry.grandchild_pid), 10_000, 'grandchild');
  assert.deepEqual(await h.runner.shutdown(), { process_termination: 'CONFIRMED' });
  assert.equal(run.status, 'FAILED');
  assert.equal(h.pids().some(alive), false);
});
