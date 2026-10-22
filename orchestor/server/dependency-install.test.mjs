import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { connect as connectTcp, createServer as createTcpServer } from 'node:net';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';
import { finished, harness } from '../tests/live-runner-harness.mjs';
import { validatePlannerPolicy } from './phase-planner.mjs';
import { phasedPlanHash, validatePhaseResult, validatePhasedPlan } from './phased-plan.mjs';
import { buildDependencyInstallProfile, createRegistryProxy, validateDependencyRequests } from './dependency-install.mjs';

const policy = { implementers: ['codex'], test_contract: 'npm test (node --test)', max_total_invocations: 3,
  timeout_per_invocation_ms: 120_000, max_phases: 1, max_repairs: 0, allowed_prefixes: ['backend/'], package_roots: ['backend/'] };
const phase = { id: 'backend', title: 'Backend con dependencias', depends_on: [],
  assignments: [{ id: 'backend-impl', agent: 'codex', write_scope: ['backend/index.js', 'backend/tests/dependency.test.js'] }],
  objectives: [{ id: 'backend-test', statement: 'El test importa la dependencia instalada', verification: { kind: 'test_file', path: 'backend/tests/dependency.test.js' } }],
  limits: { max_repairs: 0, max_provider_invocations: 3 }, context: { from_phases: [], include: ['changed_files'], max_bytes: 4096 } };

async function registry(t, body, scriptedBody = null) {
  const server = createServer((request, response) => {
    const tar = request.url === '/demo-dep-1.0.0.tgz' ? body : request.url === '/demo-scripted-1.0.0.tgz' ? scriptedBody : null;
    if (tar) { response.writeHead(200, { 'content-type': 'application/octet-stream' }); response.end(tar); }
    else { response.writeHead(404); response.end('missing'); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => new Promise(resolve => server.close(resolve)));
  return `http://127.0.0.1:${server.address().port}/`;
}

const run = (command, args, options = {}) => new Promise((resolve, reject) => {
  const child = spawn(command, args, options); let stdout = '', stderr = '';
  child.stdout?.on('data', chunk => (stdout += chunk)); child.stderr?.on('data', chunk => (stderr += chunk));
  child.on('error', reject); child.on('close', status => resolve({ status, stdout, stderr }));
});

async function packageTar(t, { postinstall = false, name = 'demo-dep' } = {}) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-dependency-tar-')));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const dir = join(root, 'fixture-package', 'package'); mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, 'package.json'), JSON.stringify({ name, version: '1.0.0', type: 'module', main: 'index.js', ...(postinstall ? { scripts: { postinstall: 'node postinstall.js' } } : {}) }));
  writeFileSync(join(dir, 'index.js'), 'export const value = 7;\n');
  if (postinstall) writeFileSync(join(dir, 'postinstall.js'), "import { writeFileSync } from 'node:fs'; writeFileSync('postinstall-ran', 'yes');\n");
  const tar = join(root, `${name}-1.0.0.tgz`);
  const result = await run('/usr/bin/tar', ['-czf', tar, 'package'], { cwd: join(root, 'fixture-package') });
  assert.equal(result.status, 0, result.stderr);
  return readFileSync(tar);
}

function lab(t, registryUrl, body, { missingLock = false, afterInstall = null, lockVersion = 3, resolved = null, ignored = true, scriptedBody = null, dependencyRequests = [] } = {}) {
  const h = harness(t, { planner_proposal: { phases: [phase] }, supervisor: 'supervisor-plan', implementation: 'impl-dependency', audit: 'audit-pass', dependency_requests: dependencyRequests },
    { dependencyInstallTest: { registry: registryUrl, ...(afterInstall ? { afterInstall } : {}) }, dependencyInstallTimeoutMs: 30_000 });
  const repo = h.project.repoPath;
  mkdirSync(join(repo, 'backend'), { recursive: true });
  const manifest = { name: 'backend-fixture', version: '1.0.0', private: true, type: 'module', dependencies: { 'demo-dep': '1.0.0', ...(scriptedBody ? { 'demo-scripted': '1.0.0' } : {}) } };
  writeFileSync(join(repo, 'backend/package.json'), JSON.stringify(manifest));
  if (!missingLock) writeFileSync(join(repo, 'backend/package-lock.json'), JSON.stringify({ name: manifest.name, version: manifest.version, lockfileVersion: lockVersion,
    packages: { '': { name: manifest.name, version: manifest.version, dependencies: manifest.dependencies }, 'node_modules/demo-dep': {
      version: '1.0.0', resolved: resolved ?? `${registryUrl}demo-dep-1.0.0.tgz`, integrity: `sha512-${createHash('sha512').update(body).digest('base64')}` },
      ...(scriptedBody ? { 'node_modules/demo-scripted': { version: '1.0.0', resolved: `${registryUrl}demo-scripted-1.0.0.tgz`, integrity: `sha512-${createHash('sha512').update(scriptedBody).digest('base64')}`, hasInstallScript: true } } : {}) } }));
  if (!ignored) writeFileSync(join(repo, '.gitignore'), 'other-cache/\n');
  const git = createSafeGit(repositoryIdentity({ repo })); git.run(['add', '--', 'backend', '.gitignore']);
  git.run(['commit', '-m', 'Operator pins backend dependencies'], { config: { 'user.name': 'Operator Fixture', 'user.email': 'fixture@localhost' } });
  const policyPath = join(h.root, 'planner-policy.json'); writeFileSync(policyPath, JSON.stringify(policy));
  Object.assign(h.runner.mission, { enabled: true, implementers: ['codex'], codexHome: join(h.root, 'codex-home'), plannerPolicy: policyPath });
  const start = () => h.runner.start({ projectId: h.project.id, text: 'Build the backend using the pinned package', mode: 'phased', owner: 'owner-a', sessionId: 'session-a' });
  return { ...h, start, git };
}

test('F10 policy restricts package_roots to allowed roots or repository root', () => {
  assert.deepEqual(validatePlannerPolicy(policy).package_roots, ['backend/']);
  assert.deepEqual(validatePlannerPolicy({ ...policy, package_roots: ['./'] }).package_roots, ['']);
  for (const roots of [['Backend/', 'backend/'], ['backend/node_modules/'], ['backend/../'], ['frontend/'], ['.git/']]) {
    assert.throws(() => validatePlannerPolicy({ ...policy, package_roots: roots }), { message: 'PLANNER_POLICY_INVALID' });
  }
  const { package_roots: _ignored, ...withoutRoots } = policy;
  assert.equal(Object.hasOwn(validatePlannerPolicy(withoutRoots), 'package_roots'), false);
});

test('F10 loopback registry fixture is unavailable outside node:test', async t => {
  const h = harness(t, {});
  const code = `import { LiveRunner } from ${JSON.stringify(new URL('./live-runner.mjs', import.meta.url).href)};`+
    `const runner=new LiveRunner(${JSON.stringify(join(h.root, 'production-data'))},{dependencyInstallTest:{registry:'http://127.0.0.1:9999/'}});`+
    `console.log(JSON.stringify(runner.dependencyInstallTest));`;
  const result = await run(process.execPath, ['--input-type=module', '-e', code], { env: { HOME: h.providerHome, PATH: process.env.PATH } });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), '{}');
  const relayCode = `import { createRegistryProxy } from ${JSON.stringify(new URL('./dependency-install.mjs', import.meta.url).href)};`+
    `try { await createRegistryProxy({ connectUpstream: () => {} }); process.exitCode = 1; } catch (error) { console.log(error.message); }`;
  const relayResult = await run(process.execPath, ['--input-type=module', '-e', relayCode], { env: { HOME: h.providerHome, PATH: process.env.PATH } });
  assert.equal(relayResult.status, 0, relayResult.stderr);
  assert.equal(relayResult.stdout.trim(), 'REGISTRY_PROXY_TEST_ONLY');
});

test('F10 missing lockfile fails before planning, with no provider invocation or worktree', async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body, { missingLock: true });
  const run = h.start();
  assert.equal((await finished(run)).status, 'FAILED');
  assert.equal(run.result.error, 'DEPENDENCY_LOCKFILE_REQUIRED');
  assert.equal(run.invocations, 0);
  assert.equal(h.log().length, 0);
  assert.equal(run.events.some(event => event.type === 'worktree_created'), false);
});

test('F10 rejects old, non-registry and unignored dependency inputs before providers', async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  for (const [options, code] of [
    [{ lockVersion: 1 }, 'DEPENDENCY_LOCKFILE_REQUIRED'],
    [{ resolved: 'file:../local' }, 'DEPENDENCY_LOCKFILE_REQUIRED'],
    [{ ignored: false }, 'DEPENDENCY_NODE_MODULES_NOT_IGNORED'],
  ]) {
    await t.test(`${code}: ${JSON.stringify(options)}`, async child => {
      const h = lab(child, url, body, options);
      const run = h.start();
      assert.equal((await finished(run)).status, 'FAILED');
      assert.equal(run.result.error, code);
      assert.equal(run.invocations, 0);
      assert.equal(h.log().length, 0);
    });
  }
});

test('F10 npm ci imports a pinned package, ignores postinstall, and records lock evidence', { timeout: 120_000 }, async t => {
  const body = await packageTar(t);
  const scriptedBody = await packageTar(t, { postinstall: true, name: 'demo-scripted' });
  const url = await registry(t, body, scriptedBody);
  const request = { name: 'future-package', version: '2.3.4', package_root: 'backend/', reason: 'Pending operator review' };
  const h = lab(t, url, body, { scriptedBody, dependencyRequests: [request] });
  const run = h.start();
  assert.equal((await finished(run, 110_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1600));
  assert.equal(run.invocations, 4);
  assert.equal(run.result.phases[0].dependency_installations[0].package_count, 2);
  assert.deepEqual(run.result.phases[0].result.dependency_requests, [request]);
  const requestSchema = h.log().find(entry => entry.prompt.includes('one small programming mission')).json_schema.properties.dependency_requests;
  assert.equal(requestSchema.maxItems, 10);
  assert.equal(new RegExp(requestSchema.items.properties.version.pattern).test('^2.3.4'), false);
  assert.equal(new RegExp(requestSchema.items.properties.version.pattern).test('2.3.4'), true);
  assert.equal(new RegExp(requestSchema.items.properties.name.pattern).test('odd..name'), false);
  assert.deepEqual(run.events.find(event => event.type === 'phase_completed').dependency_requests, [request]);
  assert.equal(run.events.find(event => event.type === 'dependencies_installed').lockfile_sha256.length, 64);
  const candidate = run.events.find(event => event.type === 'candidate_created').worktree_path;
  assert.equal(existsSync(join(candidate, 'backend', 'postinstall-ran')), false);
  assert.equal(existsSync(join(candidate, 'backend', 'node_modules', 'demo-scripted', 'postinstall-ran')), false);
  assert.equal(existsSync(join(candidate, 'backend', 'node_modules', 'future-package')), false);
  const evidence = JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`)));
  assert.equal(evidence.dependency_lockfiles[0].lockfile_sha256.length, 64);
  assert.equal(evidence.result.phases[0].provider_invocations, 3);
  assert.deepEqual(evidence.result.phases[0].result.dependency_requests, [request]);
});

test('F10 npm ci passes both script suppression controls', { timeout: 90_000 }, async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body);
  const original = h.runner.spawnGroup.bind(h.runner);
  let npmCommand;
  h.runner.spawnGroup = (run, command, args, options) => {
    if (args.includes('ci')) npmCommand = { args, env: options.env };
    return original(run, command, args, options);
  };
  assert.equal((await finished(h.start(), 80_000)).status, 'VERIFIED');
  assert.ok(npmCommand.args.includes('--ignore-scripts'));
  assert.equal(npmCommand.env.npm_config_ignore_scripts, 'true');
});

test('F10 registry relay forwards only exact registry CONNECT and closes tunnel sockets', { timeout: 15_000 }, async t => {
  let upstreamOpens = 0;
  const upstream = createTcpServer(socket => { upstreamOpens++; socket.on('data', data => socket.write(`reply:${data}`)); });
  await new Promise(resolve => upstream.listen(0, '127.0.0.1', resolve));
  t.after(() => new Promise(resolve => upstream.close(resolve)));
  const proxy = await createRegistryProxy({ connectUpstream: () => connectTcp(upstream.address().port, '127.0.0.1') });
  t.after(() => proxy.close());
  const exchange = message => new Promise((resolve, reject) => {
    const socket = connectTcp(proxy.port, '127.0.0.1');
    let response = '';
    socket.on('connect', () => socket.write(message));
    socket.on('data', data => (response += data));
    socket.on('error', reject);
    socket.on('close', () => resolve(response));
  });
  for (const authority of ['evil.example.com:443', 'registry.npmjs.org.evil.com:443', 'registry.npmjs.org:80', '8.8.8.8:443', '127.0.0.1:22', 'registry.npmjs.org:443@evil.com']) {
    const response = await exchange(`CONNECT ${authority} HTTP/1.1\r\nHost: ${authority}\r\n\r\n`);
    assert.match(response, /^HTTP\/1\.1 403\b/, authority);
    assert.equal(upstreamOpens, 0, authority);
  }
  assert.match(await exchange('GET http://registry.npmjs.org/ HTTP/1.1\r\nHost: registry.npmjs.org\r\nConnection: close\r\n\r\n'), /^HTTP\/1\.1 403\b/);
  assert.equal(upstreamOpens, 0);
  const client = connectTcp(proxy.port, '127.0.0.1');
  t.after(() => client.destroy());
  const received = [];
  client.on('data', chunk => received.push(chunk.toString()));
  await new Promise(resolve => client.once('connect', resolve));
  client.write('CONNECT registry.npmjs.org:443 HTTP/1.1\r\nHost: registry.npmjs.org:443\r\n\r\n');
  while (!received.join('').includes('\r\n\r\n')) await new Promise(resolve => client.once('data', resolve));
  assert.match(received.join(''), /^HTTP\/1\.1 200\b/);
  client.write('ping');
  while (!received.join('').includes('reply:ping')) await new Promise(resolve => client.once('data', resolve));
  assert.equal(upstreamOpens, 1);
  const closed = new Promise(resolve => client.once('close', resolve));
  await proxy.close();
  await closed;
});

test('F10 untracked candidate file after npm ci fails before audit', { timeout: 90_000 }, async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body, { afterInstall: dir => writeFileSync(join(dir, 'untracked-after-install.txt'), 'dirty') });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'DEPENDENCY_INSTALL_FAILED');
  assert.equal(run.result.phases[0].error_detail.reason, 'CANDIDATE_DIRTY_AFTER_INSTALL');
  assert.equal(run.invocations, 3);
  assert.equal(h.log().some(entry => entry.phase === 'audit'), false);
  assert.equal(run.events.some(event => event.type === 'dependencies_installed'), false);
});

test('F10 rejects invalid supervisor dependency requests before implementers', async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body, { dependencyRequests: [{ name: 'bad', version: '^1.0.0', package_root: 'backend/', reason: 'range not allowed' }] });
  const run = h.start();
  assert.equal((await finished(run)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'SUPERVISOR_PLAN_INVALID');
  assert.equal(h.log().some(entry => entry.phase === 'implementation'), false);
  assert.equal(run.events.some(event => event.type === 'dependencies_installed'), false);
});

test('F10 nonexistent package fails installation without an audit or extra provider invocation', { timeout: 90_000 }, async t => {
  const body = await packageTar(t);
  const url = await registry(t, null);
  const h = lab(t, url, body);
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'DEPENDENCY_INSTALL_FAILED');
  assert.equal(run.result.phases[0].provider_invocations, 2);
  assert.equal(run.invocations, 3);
  assert.equal(h.log().some(entry => entry.phase === 'audit'), false);
  assert.equal(run.events.some(event => event.type === 'dependencies_installed'), false);
  assert.match(run.result.phases[0].error_detail.output_tail, /404|Not Found/i);
});

test('F10 changed lockfile after npm ci fails the integrity gate', { timeout: 90_000 }, async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body, { afterInstall: dir => writeFileSync(join(dir, 'package-lock.json'), '{}') });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'DEPENDENCY_LOCKFILE_MUTATED');
  assert.equal(h.log().some(entry => entry.phase === 'audit'), false);
});

test('F10 a failed dependency canary stops npm before installation', { timeout: 90_000 }, async t => {
  const body = await packageTar(t);
  const url = await registry(t, body);
  const h = lab(t, url, body);
  const original = h.runner.spawnGroup.bind(h.runner);
  let npmStarted = false;
  h.runner.spawnGroup = (run, command, args, options) => {
    if (args.some(arg => String(arg).includes('modules_write'))) return Promise.resolve({ code: 1, termination: 'CONFIRMED', output: 'Operation not permitted', stdout: '' });
    if (args.includes('ci')) npmStarted = true;
    return original(run, command, args, options);
  };
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.phases[0].reason, 'DEPENDENCY_INSTALL_FAILED');
  assert.equal(run.result.phases[0].error_detail.reason, 'DEPENDENCY_CONTAINMENT_UNPROVEN');
  assert.equal(npmStarted, false);
  assert.equal(run.invocations, 3);
});

test('F10 dependency-install profile enforces write, secret and port canaries', { skip: process.platform !== 'darwin' }, async t => {
  const h = harness(t, {});
  const root = realpathSync(h.root), worktree = join(root, 'worktrees', 'candidate'), packageDir = join(worktree, 'backend');
  const nodeModules = join(packageDir, 'node_modules'), cacheDir = join(root, 'cache'), sourceRoot = realpathSync(h.project.repoPath), siblingRoot = join(root, 'worktrees');
  for (const dir of [nodeModules, cacheDir]) mkdirSync(dir, { recursive: true });
  const secret = join(cacheDir, 'secret'); writeFileSync(secret, 'secret');
  const npmrc = join(realpathSync(h.providerHome), '.npmrc'); writeFileSync(npmrc, 'secret');
  const profile = buildDependencyInstallProfile({ worktree, packageDir, nodeModules, cacheDir, sourceRoot, siblingRoot, realHome: realpathSync(h.providerHome), secretCanary: secret, port: 12345 });
  assert.equal(profile.includes('(allow network*)'), false);
  assert.equal(profile.includes('(remote tcp "*:443")'), false);
  const probe = `const fs=require('fs'),net=require('net');const r={};const c=(k,f)=>{try{f();r[k]='ALLOWED'}catch(e){r[k]=e.code}};`+
    `c('modules',()=>fs.writeFileSync(${JSON.stringify(join(nodeModules, 'canary'))},'x'));`+
    `c('cache',()=>fs.writeFileSync(${JSON.stringify(join(cacheDir, 'canary'))},'x'));`+
    `c('outside',()=>fs.writeFileSync(${JSON.stringify(join(worktree, 'canary'))},'x'));`+
    `c('source',()=>fs.writeFileSync(${JSON.stringify(join(sourceRoot, 'canary'))},'x'));`+
    `c('secret',()=>fs.readFileSync(${JSON.stringify(secret)}));c('npmrc',()=>fs.readFileSync(${JSON.stringify(npmrc)}));`+
    `const s=net.connect(9,'127.0.0.1');s.on('error',e=>{r.tcp9=e.code;console.log(JSON.stringify(r))});s.on('connect',()=>{r.tcp9='ALLOWED';console.log(JSON.stringify(r))});`;
  const result = await run('/usr/bin/sandbox-exec', ['-p', profile, process.execPath, '-e', probe], { cwd: packageDir });
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout.trim()), { modules: 'ALLOWED', cache: 'ALLOWED', outside: 'EPERM', source: 'EPERM', secret: 'EPERM', npmrc: 'EPERM', tcp9: 'EPERM' });
  assert.equal(existsSync(join(sourceRoot, 'canary')), false);
});

test('F10 dependency request contract accepts exact versions only and never alters lockfiles', () => {
  const plan = validatePhasedPlan({ schema: 'orchestor.phased-plan/v1', objective: 'Build the backend using the pinned package', test_contract: policy.test_contract,
    limits: { max_total_invocations: 3, timeout_per_invocation_ms: 120_000 }, phases: [phase] },
  { implementers: ['codex'], allowedPrefixes: ['backend/'], packageRoots: ['backend/'] });
  const base = { phase_id: 'backend', status: 'VERIFIED', candidate_sha: 'a'.repeat(40), plan_sha256: phasedPlanHash(plan),
    changed_files: [{ path: 'backend/index.js', sha256: 'b'.repeat(64) }, { path: 'backend/tests/dependency.test.js', sha256: 'c'.repeat(64) }],
    interfaces: [], decisions: [], open_findings: [], objectives: [{ id: 'backend-test', verified: true, evidence: { kind: 'test_file', detail: 'passed' } }] };
  const request = { name: '@scope/package', version: '1.2.3', package_root: 'backend/', reason: 'Needed by API' };
  const result = validatePhaseResult({ ...base, dependency_requests: [request] }, { plan });
  assert.deepEqual(result.dependency_requests, [request]);
  for (const version of ['^1.2.3', 'git:repo', 'file:../local', '1.2', '1.2.3-..', '1.2.3-01']) assert.throws(() => validateDependencyRequests([{ ...request, version }], ['backend/']), { message: 'PHASE_RESULT_INVALID' });
  for (const name of ['../evil', 'https://x', '.hidden', 'odd..name']) assert.throws(() => validateDependencyRequests([{ ...request, name }], ['backend/']), { message: 'PHASE_RESULT_INVALID' });
});
