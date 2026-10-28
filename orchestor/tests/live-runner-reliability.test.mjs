// Live provider runtime reliability: single-mode refusal, subprocess lifecycle, cancellation, timeouts and output
// limits. Real `codex`/`claude` binaries are never reached: a deterministic fixture is placed first on PATH.
//
// Single mode runs its acceptance through the engine's fixed direct-Node contract in the test sandbox, and is refused
// before any provider when the project does not declare it. Process-lifecycle guarantees are exercised directly on
// the provider primitive (command/cancel/shutdown) over a registered run.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { alive, finished, harness, sleep, until } from './live-runner-harness.mjs';
import { LiveRunner, buildImplementerProfile } from '../server/live-runner.mjs';
import { singleAuditSchema } from '../server/mission-orchestration.mjs';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';

const types = run => run.events.map(event => event.type);
const evidence = (h, run) => JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`), 'utf8'));
const marker = (dir, name) => `node -e "require('fs').writeFileSync('${join(dir, name)}','ran')"`;
const sandboxed = { skip: !existsSync('/usr/bin/sandbox-exec') };

test('Codex network profile grants only HTTPS, DNS and the named macOS control socket', () => {
  const profile = buildImplementerProfile({ agent: 'codex', worktree: '/tmp/project/worktrees/slot', siblingRoot: '/tmp/project/worktrees', tmpDir: '/tmp/slot-tmp', cacheDir: '/tmp/slot-cache', home: '/tmp/home', writableState: ['/tmp/codex-home'], denyRead: ['/tmp/home/.codex'], network: 'https-dns' });
  assert.match(profile, /\(allow network-outbound \(control-name "com\.apple\.netsrc"\)\)/);
  assert.doesNotMatch(profile, /\(allow network\*\)|\(allow network-outbound\)$/m);
  assert.match(profile, /\(deny file-read\* \(subpath "\/tmp\/home\/\.codex"\)\)/);
  assert.match(profile, /\(deny file-read\* \(subpath "\/tmp\/project\/worktrees"\)\)/);
  assert.match(profile, /\(deny file-write\* \(subpath "\/"\)\)/);
});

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

test('single mode records Codex and Claude usage in final states and result', { ...sandboxed, timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass', usage: {
    codex: { implementation: [{ input_tokens: 5, cached_input_tokens: 2, output_tokens: 3 },
      { input_tokens: 7, cached_input_tokens: 4, output_tokens: 1 }] },
    claude: { audit: { input_tokens: 4, output_tokens: 2, cache_read_input_tokens: 3 } },
  } });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  assert.equal((await finished(run, 45_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1200));
  const states = run.events.filter(event => event.type === 'provider_state' && event.final);
  assert.deepEqual(states.map(event => event.usage), run.cliReceipts.map(receipt => receipt.usage));
  assert.equal(states.length, 2);
  assert.deepEqual(run.result.token_usage.total, { input_tokens: 10, output_tokens: 6, cache_read_tokens: 9, cache_creation_tokens: 0, total_tokens: 16 });
  assert.equal(run.result.token_usage.unreported_invocations, 0);
});

test('single mode runs its acceptance as direct `node --test` in the test sandbox: VERIFIED, and npm lifecycle hooks never run', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const markers = join(h.root, 'markers'); mkdirSync(markers);
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { pretest: marker(markers, 'pretest'), test: 'node --test', posttest: marker(markers, 'posttest') } });
  const spawnCalls = []; const spawnGroup = h.runner.spawnGroup.bind(h.runner);
  h.runner.spawnGroup = (run, command, args, options) => { spawnCalls.push({ command, args, env: options.env }); return spawnGroup(run, command, args, options); };
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.deepEqual(run.cliReceipts.map(r => [r.provider, r.phase, r.exit_code]), [['codex', 'implementation', 0], ['claude', 'audit', 0]]);
  const auditorSandbox = run.events.find(event => event.type === 'sandbox_applied' && event.agent === 'claude' && event.role === 'auditor');
  assert.ok(auditorSandbox); assert.match(auditorSandbox.profile_sha256, /^[a-f0-9]{64}$/);
  assert.equal(run.cliReceipts[1].sandbox_profile_sha256, auditorSandbox.profile_sha256);
  const doctorCall = spawnCalls.find(call => call.args.includes('doctor'));
  assert.equal(doctorCall.command, h.runner.implementerSandbox.exec);
  assert.deepEqual(doctorCall.args.slice(-2), ['doctor', '--json']);
  assert.equal(doctorCall.env.SSL_CERT_FILE, '/etc/ssl/cert.pem');
  assert.equal(spawnCalls.find(call => call.args.includes('danger-full-access')).env.SSL_CERT_FILE, '/etc/ssl/cert.pem');
  const auditorCall = spawnCalls.find(call => call.args.includes('--json-schema'));
  assert.equal(auditorCall.command, h.runner.implementerSandbox.exec);
  assert.equal(auditorCall.args[0], '-p'); assert.equal(createHash('sha256').update(auditorCall.args[1]).digest('hex'), auditorSandbox.profile_sha256);
  assert.deepEqual(JSON.parse(auditorCall.args[auditorCall.args.indexOf('--json-schema') + 1]), singleAuditSchema());
  assert.match(auditorCall.args[1], /^\(version 1\)\n\(allow default\)\n\(deny file-write\*/);
  const started = run.events.filter(event => event.type === 'tests_started');
  assert.ok(started.length && started.every(event => event.command === `${realpathSync(process.execPath)} --test` && event.sandbox === 'deny-default'));
  assert.equal(run.result.tests.final.exit_code, 0); assert.equal(run.result.tests.final.sandbox.kind, 'deny-default');
  assert.deepEqual(readdirSync(markers), [], 'no npm lifecycle script ran');
});

test('Codex startup denial fails before provider_started and does not spend an invocation', { ...sandboxed, timeout: 60_000 }, async t => {
  const h = harness(t, { codex_startup: 'deny', implementation: 'impl-pass', audit: 'audit-pass' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'FAILED');
  assert.equal(run.invocations, 0);
  assert.equal(run.cliReceipts.length, 0);
  assert.ok(!run.events.some(event => event.type === 'provider_started'));
  assert.equal(run.result?.error, 'IMPLEMENTER_CONTAINMENT_UNPROVEN');
  assert.equal(run.result?.error_detail?.reason, 'CODEX_STARTUP_DENIED');
  assert.match(run.result?.error_detail?.output_tail ?? '', /Operation not permitted/);
});

test('Codex doctor retries reachability warnings twice and records sanitized attempts', { ...sandboxed, timeout: 90_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass', codex_doctor: [
    { provider: 'warning', summary: 'sk-ABCDEFGHIJKLMNOPQRSTUVWX' },
    { provider: 'warning' },
    { provider: 'ok', websocket: 'ok' },
  ] });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  assert.equal((await finished(run, 80_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1000));
  const probes = run.events.filter(event => event.type === 'codex_doctor_probe');
  assert.equal(probes.length, 3);
  assert.deepEqual(probes.map(event => event.provider_reachability.status), ['warning', 'warning', 'ok']);
  assert.equal(run.invocations, 2, 'doctor probes do not use provider budget');
  assert.doesNotMatch(JSON.stringify(probes), /ABCDEFGHIJKLMNOP/);
});

for (const status of [401, 403]) test(`Codex doctor accepts websocket HTTP ${status} on first attempt`, { ...sandboxed, timeout: 90_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass', codex_doctor: [
    { provider: 'ok', websocket: 'warning', websocket_details: { 'handshake transport error': `http ${status} Unauthorized` } },
    { provider: 'error', websocket: 'error' },
  ] });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  assert.equal((await finished(run, 80_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1000));
  assert.equal(run.events.filter(event => event.type === 'codex_doctor_probe').length, 1);
  assert.equal(run.events.filter(event => event.type === 'provider_retry' && event.phase === 'CODEX_DOCTOR').length, 0);
  assert.equal(run.invocations, 2, 'doctor probe does not use provider budget');
});

test('Codex doctor retries persistent UnknownIssuer warning then rejects before inference', { ...sandboxed, timeout: 90_000 }, async t => {
  const h = harness(t, { codex_doctor: Array.from({ length: 3 }, () => ({
    provider: 'ok', websocket: 'warning', websocket_details: { 'handshake transport error': 'network error: invalid peer certificate: UnknownIssuer' },
  })) });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.error_detail.reason, 'PROVIDER_NETWORK_DENIED');
  assert.equal(run.events.filter(event => event.type === 'codex_doctor_probe').length, 3);
  assert.equal(run.invocations, 0);
});

test('Codex doctor refuses three warnings and rejects error immediately before inference', { ...sandboxed, timeout: 90_000 }, async t => {
  for (const [states, expected] of [[['warning', 'warning', 'warning'], 3], [['error', 'ok'], 1]]) {
    const h = harness(t, { implementation: 'impl-pass', codex_doctor: states.map(provider => ({ provider })) });
    commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
    const run = h.start('codex');
    assert.equal((await finished(run, 80_000)).status, 'FAILED');
    assert.equal(run.result.error_detail.reason, 'PROVIDER_NETWORK_DENIED');
    assert.equal(run.result.error_detail.attempts.length, expected);
    assert.equal(run.events.filter(event => event.type === 'codex_doctor_probe').length, expected);
    assert.equal(run.invocations, 0);
  }
});

for (const probe of ['HEAD', 'CODEX_DOCTOR']) test(`Codex ${probe} network denial fails before provider_started`, { ...sandboxed, timeout: 60_000 }, async t => {
  const h = harness(t, { codex_network: probe === 'CODEX_DOCTOR' ? 'deny' : undefined, implementation: 'impl-pass', audit: 'audit-pass' });
  if (probe === 'HEAD') h.runner.implementerSandbox.networkProbe = async () => ({ code: 1, stdout: '', output: 'network-outbound denied', termination: 'CONFIRMED' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'FAILED');
  assert.equal(run.invocations, 0);
  assert.equal(h.runner.providerInvocations, 0);
  assert.equal(run.cliReceipts.length, 0);
  assert.ok(!run.events.some(event => event.type === 'provider_started'));
  assert.equal(run.result?.error, 'IMPLEMENTER_CONTAINMENT_UNPROVEN');
  assert.equal(run.result?.error_detail?.reason, 'PROVIDER_NETWORK_DENIED');
  assert.equal(run.result?.error_detail?.probe, probe);
});

test('single FAIL audit reaches correction and a later PASS', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: ['audit-fail', 'audit-pass'], correction: 'ok' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.ok(run.events.some(event => event.type === 'audit_completed' && event.verdict === 'FAIL'));
  assert.ok(run.cliReceipts.some(receipt => receipt.phase === 'correction'), 'FAIL must invoke a correction');
  assert.equal(run.cliReceipts.filter(receipt => receipt.phase === 'audit').length, 2);
  assert.notEqual(run.result?.error, 'AUDIT_JSON_INVALID');
});

test('single run removes the cache registered by its real implementer path', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex');
  const final = await finished(run, 45_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.ok(run.events.some(event => event.type === 'sandbox_applied' && event.agent === 'codex'));
  assert.equal(existsSync(join(h.runner.dataDir, 'implementer-cache', `${run.id}-codex`)), false);
});

test('single Claude auditor fails closed when sandbox-exec is unavailable', async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const { run, cwd } = providerRun(h);
  h.runner.implementerSandbox.exec = join(h.root, 'missing-sandbox-exec');
  await assert.rejects(h.runner.claudeReadOnly(run, { role: 'auditor', phase: 'audit', cwd, prompt: 'Audit.', schema: singleAuditSchema() }), error => {
    assert.equal(error.message, 'IMPLEMENTER_CONTAINMENT_UNPROVEN');
    assert.equal(error.detail.reason, 'sandbox-exec unavailable');
    return true;
  });
  assert.equal(run.invocations, 0); assert.equal(h.runner.providerInvocations, 0); assert.deepEqual(h.log(), []);
  assert.deepEqual(run.cliReceipts, []); assert.deepEqual(run.events.filter(event => event.type === 'provider_started'), []);
});

test('implementer cache is removed for every terminal status', t => {
  const h = harness(t, {});
  for (const status of ['VERIFIED', 'FAILED', 'CANCELLED']) {
    const { run } = providerRun(h);
    const agent = 'codex'; const cache = join(h.runner.dataDir, 'implementer-cache', `${run.id}-${agent}`);
    mkdirSync(cache, { recursive: true }); writeFileSync(join(cache, 'fixture'), 'private');
    run.implementerCacheAgents = new Set([agent]);
    h.runner.finish(run, status, {});
    assert.equal(run.status, status);
    assert.equal(existsSync(cache), false, `${status} retained ${cache}`);
  }
});

test('single mode is refused at start(), before any provider, when the project does not declare `node --test`', { timeout: 30_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const markers = join(h.root, 'markers'); mkdirSync(markers);
  const testScript = marker(markers, 'test');
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { pretest: marker(markers, 'pretest'), test: testScript, posttest: marker(markers, 'posttest') } });
  for (const provider of ['codex', 'claude']) {
    let refusal; try { h.start(provider); } catch (error) { refusal = error; }
    assert.equal(refusal?.message, 'SINGLE_MODE_TEST_CONTRACT_MISMATCH', provider);
    assert.deepEqual(refusal?.detail, { allowed_scripts: ['node --test', 'vitest run'], project: testScript });
  }
  await sleep(500); // nothing was started that could still write
  assert.deepEqual(h.log(), [], 'no provider process started');
  assert.equal(h.runner.runs.size, 0); assert.equal(h.runner.providerInvocations, 0);
  assert.deepEqual(readdirSync(markers), [], 'no test or lifecycle script ran');
  const worktrees = h.runner.projects.get(h.project.id).worktreeRoot;
  assert.deepEqual(existsSync(worktrees) ? readdirSync(worktrees) : [], [], 'no worktree was provisioned');
});

test('single mode defaults off and refuses before reading the project or provisioning anything', t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  assert.deepEqual(new LiveRunner(join(h.root, 'disabled-data')).single, { enabled: false, codexHome: null });
  const markers = join(h.root, 'markers'); mkdirSync(markers);
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: marker(markers, 'test') } });
  h.runner.single.enabled = false;
  h.runner.projects.get = () => { throw new Error('PROJECT_READ'); };
  assert.throws(() => h.start('codex'), { message: 'SINGLE_MODE_DISABLED' });
  assert.equal(h.runner.providerInvocations, 0); assert.equal(h.runner.runs.size, 0); assert.deepEqual(h.log(), []);
  assert.deepEqual(readdirSync(markers), []);
  const worktrees = h.project.worktreeRoot;
  assert.deepEqual(existsSync(worktrees) ? readdirSync(worktrees) : [], []);
});

test('single mode rejects a missing or global CODEX_HOME before project access or provisioning', t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  h.runner.projects.get = () => { throw new Error('PROJECT_READ'); };
  for (const codexHome of [null, 'relative-codex-home', join(process.env.HOME ?? '', '.codex')]) {
    h.runner.single.codexHome = codexHome;
    assert.throws(() => h.start('claude'), { message: 'SINGLE_CODEX_HOME_REQUIRED' });
  }
  assert.equal(h.runner.providerInvocations, 0); assert.equal(h.runner.runs.size, 0); assert.deepEqual(h.log(), []);
  const worktrees = h.project.worktreeRoot;
  assert.deepEqual(existsSync(worktrees) ? readdirSync(worktrees) : [], []);
});

test('single providers receive only the base environment, and Codex gets the isolated CODEX_HOME', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' }, {}, { ORCHESTOR_OPERATOR_CODE: 'operator-secret-canary', ORCH_TEST_SECRET: 'test-secret-canary' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex'); await finished(run, 45_000);
  assert.equal(run.status, 'VERIFIED');
  assert.deepEqual(h.log().map(({ provider, operator_code, secret_canary, codex_home }) => [provider, operator_code, secret_canary, codex_home]), [
    ['codex', null, null, h.runner.single.codexHome], ['claude', null, null, null],
  ]);
});

test('Codex and Claude single implementers pass the OS containment probes; Claude exposes only its exact tool set', { ...sandboxed, timeout: 120_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
  const scenarioPath = join(h.root, 'scenario.json'); writeFileSync(scenarioPath, JSON.stringify({ implementation: 'impl-pass', audit: 'audit-pass', containment_home: h.providerHome }));
  mkdirSync(join(h.project.worktreeRoot, 'fixture-sibling')); writeFileSync(join(h.project.worktreeRoot, 'fixture-sibling/sentinel'), 'sentinel');
  for (const provider of ['codex', 'claude']) {
    const run = h.start(provider); await finished(run, 60_000);
    assert.equal(run.status, 'VERIFIED', JSON.stringify(run.result));
    const entry = h.log().find(call => call.provider === provider && call.phase === 'implementation');
    assert.deepEqual(entry.containment, { worktree_write: 'ALLOWED', home_write: 'EPERM', source_write: 'EPERM', deny_read: 'EPERM', sibling_read: 'EPERM', sibling_write: 'EPERM' });
    const applied = run.events.find(event => event.type === 'sandbox_applied' && event.kind === 'implementer-write-scope' && event.agent === provider);
    assert.ok(applied); assert.match(applied.profile_sha256, /^[a-f0-9]{64}$/);
    assert.deepEqual([applied.canary.worktree_write, applied.canary.state_0, applied.canary.home_write, applied.canary.source_write, applied.canary.sibling_root_metadata, applied.canary.sibling_read, applied.canary.sibling_write], ['ALLOWED', 'ALLOWED', 'EPERM', 'EPERM', 'ALLOWED', 'EPERM', 'EPERM']);
    if (provider === 'codex') {
      assert.ok(['ALLOWED', 'ECONNREFUSED'].includes(applied.canary.tcp_443));
      assert.deepEqual([applied.canary.tcp_9, applied.canary.udp_9, applied.canary.network_bind], ['EPERM', 'EPERM', 'EPERM']);
    } else assert.equal(applied.canary.user_cache_write, 'ALLOWED');
    assert.ok(Object.entries(applied.canary).filter(([key]) => key.startsWith('deny_read_')).every(([, value]) => value === 'EPERM'));
    assert.equal(run.cliReceipts[0].sandbox_profile_sha256, applied.profile_sha256);
    if (provider === 'claude') assert.deepEqual(entry.tools, ['Read', 'Edit', 'Write', 'Glob', 'Grep']);
    else assert.equal(entry.inner_sandbox, 'danger-full-access');
    const codexCalls = h.log().filter(call => call.provider === 'codex');
    assert.ok(codexCalls.length && codexCalls.every(call => call.inner_sandbox === 'danger-full-access'));
    const codexContainment = run.events.find(event => event.type === 'sandbox_applied' && event.kind === 'implementer-write-scope' && event.agent === 'codex');
    assert.ok(codexContainment);
    assert.equal(codexContainment.canary.worktree_write, provider === 'codex' ? 'ALLOWED' : 'EPERM', 'Codex auditor gets a read-only worktree profile');
  }
});

test('Codex danger-full-access cannot start outside its verified ORCHESTOR profile', async t => {
  const h = harness(t, { implementation: 'impl-pass' });
  const { run, cwd } = providerRun(h);
  await assert.rejects(h.runner.command(run, 'codex', ['exec', '--sandbox', 'danger-full-access', '--cd', cwd, 'prompt'], 'implementation'), { message: 'IMPLEMENTER_CONTAINMENT_UNPROVEN' });
  assert.equal(run.invocations, 0); assert.equal(h.runner.providerInvocations, 0); assert.deepEqual(h.log(), []);
});

test('invoke refuses unverified Codex danger-full-access in mission and gravity-codex routes', async t => {
  const h = harness(t, { implementation: 'impl-pass' });
  const { run, cwd } = providerRun(h);
  const profile = '(version 1)\n(deny default)\n';
  const hash = value => createHash('sha256').update(value).digest('hex');
  const args = (sandbox = '-p', profileArg = profile) => [sandbox, profileArg, '/fake/codex', 'exec', '--sandbox', 'danger-full-access', 'prompt'];
  let spawnAttempts = 0;
  h.runner.spawnGroup = async () => {
    spawnAttempts++;
    return { code: 0, signal: null, reason: null, error: null, termination: 'CONFIRMED', leaked_descendants: false, stdout: '', output: '' };
  };
  for (const mode of ['mission', 'gravity-codex']) {
    run.mode = mode;
    for (const [label, overrides] of [
      ['non-sandbox-exec command', { command: '/fake/codex', containment: { profile_sha256: hash(profile) } }],
      ['wrong sandbox-exec option', { args: args('exec'), containment: { profile_sha256: hash(profile) } }],
      ['mismatched argv profile', { args: args('-p', '/different/profile'), containment: { profile_sha256: hash(profile) } }],
      ['missing containment', { containment: null }],
      ['mismatched containment hash', { containment: { profile_sha256: hash('(version 1)\n(deny file-write*)\n') } }],
    ]) {
      const detail = await h.runner.invoke(run, {
        provider: 'codex', role: 'implementer', phase: 'implementation', command: h.runner.implementerSandbox.exec,
        args: args(), promptIndex: 6, cwd, env: {}, executable: { path: '/fake/codex', sha256: '0'.repeat(64) },
        sandboxProfile: profile, containment: { profile_sha256: hash(profile) }, ...overrides,
      }).then(() => null, error => error);
      assert.equal(detail?.message, 'IMPLEMENTER_CONTAINMENT_UNPROVEN', `${mode}: ${label}`);
      assert.equal(detail?.detail?.reason, 'CODEX_DANGER_FULL_ACCESS_OUTSIDE_PROFILE', `${mode}: ${label}`);
      assert.equal(spawnAttempts, 0, `${mode}: ${label} spawned`);
      assert.equal(run.invocations, 0, `${mode}: ${label} counted an invocation`);
      assert.equal(h.runner.providerInvocations, 0, `${mode}: ${label} counted a provider invocation`);
      assert.deepEqual(run.cliReceipts, [], `${mode}: ${label} created a receipt`);
      assert.deepEqual(run.events.filter(event => event.type === 'provider_started'), [], `${mode}: ${label} emitted provider_started`);
    }

    await h.runner.invoke(run, {
      provider: 'codex', role: 'implementer', phase: 'implementation', command: h.runner.implementerSandbox.exec,
      args: args(), promptIndex: 6, cwd, env: {}, executable: { path: '/fake/codex', sha256: '0'.repeat(64) },
      sandboxProfile: profile, containment: { profile_sha256: hash(profile) },
    });
    assert.equal(spawnAttempts, 1, `${mode}: verified profile did not reach the spawn stub`);
    assert.equal(run.invocations, 1, `${mode}: verified profile invocation count`);
    assert.equal(h.runner.providerInvocations, 1, `${mode}: verified provider invocation count`);
    assert.equal(run.cliReceipts.length, 1, `${mode}: verified profile receipt`);
    assert.equal(run.events.filter(event => event.type === 'provider_started').length, 1, `${mode}: verified profile provider_started`);

    spawnAttempts = 0; run.invocations = 0; h.runner.providerInvocations = 0; run.cliReceipts.length = 0; run.events.length = 0;
  }
});

test('invalid or missing implementer sandbox fails closed before any provider invocation', { ...sandboxed, timeout: 30_000 }, async t => {
  for (const setup of [
    h => { const profile = h.runner.implementerSandbox.profile; h.runner.implementerSandbox.profile = input => profile(input).replace(`(deny file-read* (subpath "${h.providerHome}/.ssh"))\n`, ''); },
    h => { h.runner.implementerSandbox.exec = join(h.root, 'missing-sandbox-exec'); },
  ]) {
    const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' }); setup(h);
    commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
    const run = h.start('codex'); await finished(run, 20_000);
    assert.equal(run.status, 'FAILED'); assert.equal(run.result.error, 'IMPLEMENTER_CONTAINMENT_UNPROVEN');
    assert.equal(run.invocations, 0); assert.equal(h.runner.providerInvocations, 0); assert.deepEqual(h.log(), []);
  }
});

test('network and Claude user-cache profile mutations fail the canary before any provider invocation', { ...sandboxed, timeout: 120_000 }, async t => {
  const setups = [
    { provider: 'codex', mutate: (profile, input) => profile(input).replace('(deny network*)\n', '') },
    { provider: 'codex', mutate: (profile, input) => profile(input).replace('(deny network*)\n', '(deny network*)\n(allow network-bind)\n') },
    { provider: 'claude', mutate: (profile, input, cache) => profile({ ...input, writableState: input.writableState.filter(path => path !== cache) }) },
  ];
  for (const setup of setups) {
    const h = harness(t, { implementation: 'impl-pass', audit: 'audit-pass' });
    const profile = h.runner.implementerSandbox.profile;
    h.runner.implementerSandbox.profile = input => setup.mutate(profile, input, h.providerUserCache);
    const run = h.start(setup.provider); await finished(run, 30_000);
    assert.equal(run.status, 'FAILED', `${setup.provider}: ${JSON.stringify({ result: run.result, applied: run.events.filter(event => event.type === 'sandbox_applied') })}`); assert.equal(run.result.error, 'IMPLEMENTER_CONTAINMENT_UNPROVEN');
    assert.equal(run.invocations, 0); assert.equal(h.runner.providerInvocations, 0); assert.deepEqual(h.log(), []);
  }
});

test('single Claude implementation and correction do not get an npm test tool, and the six-call budget refuses call seven', { timeout: 60_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-fail', correction: 'ok' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('claude'); await finished(run, 45_000);
  assert.equal(run.status, 'FAILED'); assert.equal(run.invocations, 6); assert.equal(run.budget, 6);
  assert.equal(run.plan.invocation_budget, 6);
  assert.equal(evidence(h, run).invocation_budget, 6);
  assert.equal(h.log().length, 6);
  assert.deepEqual(h.log().filter(entry => entry.provider === 'claude').map(entry => entry.npm_test_tool_allowed), [false, false, false]);
  const before = h.log().length;
  await assert.rejects(h.runner.command({ ...run, id: 'budget-check', status: 'RUNNING' }, 'codex', ['exec', 'must-not-start'], 'audit'), { message: 'SINGLE_BUDGET_EXHAUSTED' });
  assert.equal(h.log().length, before, 'the seventh process was not started');
});

test('single Codex implementation and correction both stay in the verified profile', { ...sandboxed, timeout: 120_000 }, async t => {
  const h = harness(t, { implementation: 'impl-pass', audit: 'audit-fail', correction: 'ok' });
  commitPackageJson(h, { name: 'single', private: true, type: 'module', scripts: { test: 'node --test' } });
  const run = h.start('codex'); await finished(run, 90_000);
  const codexCalls = h.log().filter(call => call.provider === 'codex');
  assert.ok(codexCalls.some(call => call.phase === 'implementation'));
  assert.ok(codexCalls.some(call => call.phase === 'correction'));
  assert.ok(codexCalls.every(call => call.inner_sandbox === 'danger-full-access'));
  const codexCanaries = run.events.filter(event => event.type === 'sandbox_applied' && event.kind === 'implementer-write-scope' && event.agent === 'codex');
  assert.equal(codexCanaries.length, codexCalls.length);
  assert.ok(codexCanaries.every(event => /^[0-9a-f]{64}$/.test(event.profile_sha256) && event.canary.worktree_write === 'ALLOWED'));
});

test('spawnGroup defaults to the minimal environment when the caller omits env', async t => {
  const h = harness(t, {}, {}, { ORCH_TEST_SECRET: 'spawn-secret-canary' });
  const { run, cwd } = providerRun(h);
  const result = await h.runner.spawnGroup(run, process.execPath, ['-e', 'process.stdout.write(JSON.stringify({ secret: process.env.ORCH_TEST_SECRET ?? null, operator: process.env.ORCHESTOR_OPERATOR_CODE ?? null }))'], { cwd, timeoutMs: 10_000 });
  assert.equal(result.code, 0);
  assert.deepEqual(JSON.parse(result.stdout), { secret: null, operator: null });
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
