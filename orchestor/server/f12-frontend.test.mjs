import test from 'node:test';
import assert from 'node:assert/strict';
import { cpSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';
import { finished, harness } from '../tests/live-runner-harness.mjs';
import { LiveRunner } from './live-runner.mjs';
import { validatePlannerPolicy, phasedPlannerPrompt } from './phase-planner.mjs';
import { planScopeWarning } from './plan-scope-warning.mjs';

const template = new URL('../templates/fullstack-base/frontend/', import.meta.url);
const objective = 'Add a function and its test';
const policy = { implementers: ['codex'], test_contract: 'npm test (node --test)', max_total_invocations: 5,
  timeout_per_invocation_ms: 120_000, max_phases: 1, max_repairs: 1, allowed_prefixes: ['src/', 'tests/', 'frontend/'],
  package_roots: ['frontend/'], frontend_checks: { package_root: 'frontend/', build: true, vitest: true } };
const proposal = { phases: [{ id: 'frontend', title: 'Implement and verify', depends_on: [],
  assignments: [{ id: 'frontend-impl', agent: 'codex', write_scope: ['src/add.js', 'tests/add.test.js'] }],
  objectives: [{ id: 'function-test', statement: 'The add function has a passing test.', verification: { kind: 'test_file', path: 'tests/add.test.js' } }],
  limits: { max_repairs: 1, max_provider_invocations: 5 }, context: { from_phases: [], include: ['changed_files'], max_bytes: 4096 } }] };

test('F12 policy is optional, closed and requires the installed frontend package', () => {
  const { frontend_checks, ...without } = policy;
  assert.equal(Object.hasOwn(validatePlannerPolicy(without), 'frontend_checks'), false);
  assert.deepEqual(validatePlannerPolicy(policy).frontend_checks, frontend_checks);
  for (const bad of [
    { ...policy, package_roots: [] },
    { ...policy, frontend_checks: { ...frontend_checks, package_root: 'backend/' } },
    { ...policy, frontend_checks: { ...frontend_checks, build: false } },
    { ...policy, frontend_checks: { ...frontend_checks, extra: true } },
  ]) assert.throws(() => validatePlannerPolicy(bad), error => error.message === 'PLANNER_POLICY_INVALID');
});

test('F12 scope warning normalizes existing user paths and ignores included or absent paths', () => {
  const files = ['frontend/src/services/api.js', 'frontend/src/App.jsx'];
  const plan = { phases: [{ assignments: [{ write_scope: ['frontend/src/App.jsx'] }] }] };
  const objectiveText = 'Extend src/services/api.js and use src/App.jsx; nonexistent src/missing.js is optional.';
  assert.deepEqual(planScopeWarning(objectiveText, files, plan, ['frontend/']), ['frontend/src/services/api.js']);
  plan.phases[0].assignments[0].write_scope.push('frontend/src/services/api.js');
  assert.deepEqual(planScopeWarning(objectiveText, files, plan, ['frontend/']), []);
  const prompt = phasedPlannerPrompt({ objective: objectiveText, files, policy: validatePlannerPolicy(policy) });
  assert.match(prompt, /existing file.*write_scope/i);
  assert.match(prompt, /node:test.*Vitest/);
});

test('F12 template Vitest only collects component tests, leaving node:test pure logic to Node', () => {
  const config = readFileSync(new URL('../templates/fullstack-base/frontend/vite.config.js', import.meta.url), 'utf8');
  assert.match(config, /include:\s*\[\s*['"]tests\/\*\*\/\*\.test\.jsx['"]\s*\]/);
});

function frontendLab(t, reports, { objectiveText = objective, auditReplies = null, frontend = true } = {}) {
  const h = harness(t, { supervisor: 'supervisor-plan', planner_proposal: proposal, implementation: 'impl-pass', audit: 'audit-pass', ...(auditReplies ? { audit_replies: auditReplies } : {}) });
  cpSync(template, join(h.project.repoPath, 'frontend'), { recursive: true });
  const git = createSafeGit(repositoryIdentity({ repo: h.project.repoPath }));
  git.run(['add', '--', 'frontend']);
  git.run(['commit', '-q', '-m', 'Add operator frontend package'], { config: { 'user.name': 'Test Operator', 'user.email': 'operator@castor.invalid' } });
  const path = join(h.root, 'policy.json'); writeFileSync(path, JSON.stringify(frontend ? policy : (({ frontend_checks, ...rest }) => rest)(policy)));
  Object.assign(h.runner.mission, { enabled: true, implementers: ['codex'], codexHome: join(h.root, 'codex-home'), plannerPolicy: path });
  h.runner.installDependencies = async () => [];
  let called = 0;
  h.runner.frontendChecks = async (run, phase) => {
    const report = reports[Math.min(called++, reports.length - 1)];
    h.runner.emit(run, 'frontend_build_completed', { phase, ...report.build });
    h.runner.emit(run, 'frontend_tests_completed', { phase, ...report.vitest });
    return report;
  };
  return { ...h, start: () => h.runner.start({ projectId: h.project.id, text: objectiveText, mode: 'phased', owner: 'test-owner', sessionId: 'test-session' }), calls: () => called };
}

const green = { build: { exit_code: 0, output: 'build passed' }, vitest: { exit_code: 0, output: 'vitest passed', total: 4, passed: 4, failed: 0 }, ok: true };

for (const [name, red] of [
  ['build', { build: { exit_code: 1, output: 'broken JSX' }, vitest: green.vitest, ok: false }],
  ['vitest', { build: green.build, vitest: { exit_code: 1, output: 'assertion failed', total: 4, passed: 3, failed: 1, failures: [{ file: 'tests/add.test.js', test: 'add returns the sum', message: 'Expected 10, received 9' }] }, ok: false }],
]) test(`F12 ${name} failure forces repair with blocking finding and output`, { timeout: 90000 }, async t => {
  const h = frontendLab(t, [red, green]);
  const run = h.start();
  assert.equal((await finished(run, 80000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.equal(h.calls(), 2);
  assert.equal(run.result.phases[0].frontend_checks[0].ok, false);
  const audit = run.events.find(event => event.type === 'audit_completed' && event.engine_reason === 'TESTS_FAILED_AFTER_AUDIT_PASS');
  assert.equal(audit?.findings[0].severity, 'blocking');
  if (name === 'vitest') {
    assert.equal(audit.findings[0].file, 'tests/add.test.js');
    assert.match(audit.findings[0].problem, /add returns the sum.*Expected 10, received 9/);
    assert.deepEqual(run.result.phases[0].frontend_checks[0].vitest.failures, red.vitest.failures);
  }
  const repairs = h.log().filter(entry => entry.phase === 'correction');
  assert.equal(repairs.length, 1);
  assert.match(JSON.stringify(repairs[0]), new RegExp(name === 'build' ? 'broken JSX' : 'assertion failed'));
  if (name === 'vitest') assert.match(JSON.stringify(repairs[0]), /add returns the sum.*Expected 10, received 9/);
});

test('F12 all three checks green verifies and records per-cycle evidence', { timeout: 90000 }, async t => {
  const h = frontendLab(t, [green]);
  const run = h.start();
  assert.equal((await finished(run, 80000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.equal(h.calls(), 1);
  assert.equal(run.result.frontend_checks[0].ok, true);
  assert.equal(run.events.filter(event => event.type === 'frontend_build_completed').length, 1);
  assert.equal(run.events.filter(event => event.type === 'frontend_tests_completed').length, 1);
  assert.equal(run.result.phases[0].frontend_checks[0].build.exit_code, 0);
  assert.equal(run.result.phases[0].frontend_checks[0].vitest.exit_code, 0);
});

test('F12 absent policy keeps frontend argv and events absent', { timeout: 90000 }, async t => {
  const h = frontendLab(t, [green], { frontend: false });
  const run = h.start();
  assert.equal((await finished(run, 80000)).status, 'VERIFIED');
  assert.equal(h.calls(), 0);
  assert.equal(Object.hasOwn(run.result, 'frontend_checks'), false);
  assert.equal(run.events.some(event => event.type.startsWith('frontend_')), false);
  assert.equal(run.events.some(event => event.type === 'sandbox_applied' && /-(build|vitest)$/.test(event.phase ?? '')), false);
});

test('F12 scope gap fails the phase without repair after a blocking auditor finding', { timeout: 90000 }, async t => {
  const file = 'frontend/src/services/api.js';
  const h = frontendLab(t, [green], { objectiveText: 'Extend src/services/api.js and add the function.', auditReplies: [
    { verdict: 'BLOCK', findings: [{ file, problem: 'PLAN_SCOPE_GAP: requested API extension is outside every write scope', fix: 'Include the file in a new plan.', severity: 'blocking' }] },
  ] });
  const run = h.start();
  assert.equal((await finished(run, 80000)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'PLAN_SCOPE_GAP');
  assert.deepEqual(run.events.find(event => event.type === 'plan_scope_warning')?.paths, [file]);
  assert.equal(run.events.some(event => event.type === 'repair_requested'), false);
  assert.equal(h.log().filter(entry => entry.phase === 'correction').length, 0);
});

test('F12 build and Vitest use pinned Node scripts and write only to the private temp directory', async t => {
  const h = frontendLab(t, [green]);
  const candidate = h.project.repoPath;
  for (const name of ['vite/bin/vite.js', 'vitest/vitest.mjs']) {
    const path = join(candidate, 'frontend/node_modules', name);
    mkdirSync(join(path, '..'), { recursive: true }); writeFileSync(path, '');
  }
  h.runner.testSandbox.profile = () => '(deny default)';
  h.runner.verifyTestSandbox = async () => ({ profile_sha256: 'canary', observed: { write_worktree: 'EPERM', network: 'EPERM', credential: 'EPERM' } });
  const calls = []; let collectionFailure = false, assertionFailure = false;
  h.runner.spawnGroup = async (_run, command, args, options) => {
    calls.push({ command, args, options });
    if (args.includes('build')) {
      const dist = args[args.indexOf('--outDir') + 1]; mkdirSync(dist, { recursive: true }); writeFileSync(join(dist, 'index.html'), '<h1>OK</h1>');
    } else {
      writeFileSync(args[args.indexOf('--outputFile') + 1], JSON.stringify(assertionFailure
        ? { numTotalTests: 1, numPassedTests: 0, numFailedTests: 1, testResults: [{ name: join(candidate, 'frontend/tests/category.test.jsx'), status: 'failed', message: '', assertionResults: [{ status: 'failed', fullName: 'category selects one item', failureMessages: [`\x1b[31mFound multiple elements at ${join(candidate, 'frontend/tests/category.test.jsx')}\x1b[0m`] }] }] }
        : collectionFailure
        ? { numTotalTests: 0, numPassedTests: 0, numFailedTests: 0, testResults: [{ status: 'failed', message: 'Cannot bundle Node.js built-in node:test' }] }
        : { numTotalTests: 1, numPassedTests: 1, numFailedTests: 0 }));
    }
    return { code: (collectionFailure || assertionFailure) && args.some(arg => arg.endsWith('/vitest.mjs')) ? 1 : 0, termination: 'CONFIRMED', output: '' };
  };
  const run = { id: 'argv-check', status: 'RUNNING', plannerPolicy: policy, events: [], listeners: new Set() };
  const report = await LiveRunner.prototype.frontendChecks.call(h.runner, run, 'candidate-0', { path: candidate });
  assert.equal(report.ok, true);
  assert.equal(calls.length, 2);
  const [build, vitest] = calls.map(call => call.args);
  for (const call of calls) {
    assert.equal(call.command, h.runner.testSandbox.exec);
    assert.equal(call.args[0], '-p');
    assert.equal(call.args[2], realpathSync(process.execPath));
    assert.equal(call.options.cwd, join(candidate, 'frontend'));
    assert.equal(call.options.env.HOME, call.options.env.TMPDIR);
    assert.equal(call.options.env.PATH, undefined);
  }
  assert.equal(build[3], join(candidate, 'frontend/node_modules/vite/bin/vite.js'));
  assert.equal(build[build.indexOf('--configLoader') + 1], 'runner');
  assert.equal(build.includes('--emptyOutDir'), true);
  assert.equal(build[build.indexOf('--outDir') + 1].startsWith(h.runner.dataDir), true);
  assert.equal(vitest[3], join(candidate, 'frontend/node_modules/vitest/vitest.mjs'));
  assert.equal(vitest.includes('--no-cache'), true);
  assert.equal(vitest[vitest.indexOf('--pool') + 1], 'threads');
  assert.equal(vitest[vitest.indexOf('--outputFile') + 1].startsWith(h.runner.dataDir), true);
  collectionFailure = true;
  const failed = await LiveRunner.prototype.frontendChecks.call(h.runner, run, 'candidate-1', { path: candidate });
  assert.equal(failed.ok, false);
  assert.match(failed.vitest.output, /Cannot bundle Node.js built-in node:test/);
  collectionFailure = false; assertionFailure = true;
  const assertion = await LiveRunner.prototype.frontendChecks.call(h.runner, run, 'candidate-2', { path: candidate });
  assert.equal(assertion.ok, false);
  assert.equal(assertion.vitest.failures[0].file, 'tests/category.test.jsx');
  assert.equal(assertion.vitest.failures[0].test, 'category selects one item');
  assert.match(assertion.vitest.output, /Found multiple elements/);
  assert.doesNotMatch(JSON.stringify(assertion.vitest), /\x1b\[|\/Users\/osariii\/Documents/);
  assert.deepEqual(run.events.findLast(event => event.type === 'frontend_tests_completed').failures, assertion.vitest.failures);
});
