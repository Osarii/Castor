import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, mkdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner, buildTestSandboxProfile, checkTestSocketDir, testCanaryExpected } from './live-runner.mjs';
import { DEFAULT_TEST_CONTRACT } from './mission-orchestration.mjs';
import { validatePlannerPolicy } from './phase-planner.mjs';

const sandbox = process.platform === 'darwin' ? undefined : 'macOS sandbox-exec only';
const policy = { implementers: ['codex'], test_contract: DEFAULT_TEST_CONTRACT.command, max_total_invocations: 4,
  timeout_per_invocation_ms: 120_000, max_phases: 1, max_repairs: 0, allowed_prefixes: ['backend/'] };

test('F11B policy defaults to none and rejects TCP loopback or unknown modes', () => {
  assert.equal(validatePlannerPolicy(policy).test_network, 'none');
  assert.equal(validatePlannerPolicy({ ...policy, test_network: 'unix' }).test_network, 'unix');
  for (const value of ['loopback', 'tcp', 'all', '']) assert.throws(() => validatePlannerPolicy({ ...policy, test_network: value }), error => error.message === 'PLANNER_POLICY_INVALID' && error.detail.reason === 'TEST_NETWORK');
});

test('F11B none profile retains G3 hash; unix adds only three socket network rules', () => {
  const base = { worktree: '/tmp/worktree', tmpDir: '/tmp/test', node: '/usr/bin/node' };
  const none = buildTestSandboxProfile(base);
  assert.equal(createHash('sha256').update(none).digest('hex'), '81c67f85c9ed3db5329282c73fcb600883ec7578f8640fad92259b8bb08b8602');
  assert.equal(buildTestSandboxProfile({ ...base, testNetwork: 'none' }), none);
  const unix = buildTestSandboxProfile({ ...base, testNetwork: 'unix', socketDir: '/private/tmp/orch-123456' });
  assert.deepEqual(unix.split('\n').filter(line => line.includes('network-')), [
    '(allow network-bind (local unix-socket (subpath "/private/tmp/orch-123456")))',
    '(allow network-inbound (local unix-socket (subpath "/private/tmp/orch-123456")))',
    '(allow network-outbound (remote unix-socket (subpath "/private/tmp/orch-123456")))',
  ]);
  assert.equal(/\b(?:tcp|udp|localhost)\b/i.test(unix), false);
  assert.throws(() => checkTestSocketDir(`/private/tmp/${'a'.repeat(100)}`), error => error.message === 'TEST_SOCKET_DIR_TOO_LONG');
  const expected = testCanaryExpected({ credential: null, testNetwork: 'unix', childNode: true });
  assert.equal(expected.unix_http, 'ALLOWED');
  assert.equal(expected.tcp_wildcard_bind, 'EPERM');
  assert.equal(expected.child_node_probes.unix_mdns, 'EPERM');
});

function fixture(t, source, { network = 'unix', timeout = 10_000 } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'orch-f11b-test-'));
  const cwd = join(root, 'candidate'); mkdirSync(join(cwd, 'tests'), { recursive: true });
  writeFileSync(join(cwd, 'package.json'), JSON.stringify({ type: 'module', scripts: { test: 'node --test' } }));
  writeFileSync(join(cwd, 'tests', 'app.test.js'), source);
  const socketDirs = [], socketModes = [];
  const runner = new LiveRunner(join(root, 'data'), { testTimeoutMs: timeout, killGraceMs: 100,
    testSandbox: { profile: args => { socketDirs.push(args.socketDir); if (args.socketDir) socketModes.push(statSync(args.socketDir).mode & 0o777); return buildTestSandboxProfile(args); } } });
  const run = { id: 'fixture', status: 'RUNNING', repoPath: cwd, testContract: DEFAULT_TEST_CONTRACT,
    plannerPolicy: { test_network: network }, children: new Set(), events: [], listeners: new Set() };
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return { runner, run, cwd, socketDirs, socketModes };
}

const unixHttp = `import test from 'node:test';import assert from 'node:assert/strict';import http from 'node:http';import path from 'node:path';
test('HTTP over private Unix socket',async()=>{const socket=path.join(process.env.ORCHESTOR_TEST_SOCKET_DIR??process.env.TMPDIR,'app.sock');const server=http.createServer((req,res)=>res.end('pong'));await new Promise((ok,bad)=>{server.once('error',bad);server.listen(socket,ok)});try{const body=await new Promise((ok,bad)=>http.get({socketPath:socket,path:'/'},res=>{let text='';res.on('data',d=>text+=d);res.on('end',()=>ok(text))}).on('error',bad));assert.equal(body,'pong')}finally{await new Promise(ok=>server.close(ok))}});`;

test('F11B real sandbox allows Unix HTTP, denies TCP in parent and child, and removes private socket dir', { skip: sandbox }, async t => {
  const { runner, run, cwd, socketDirs, socketModes } = fixture(t, unixHttp);
  const report = await runner.isolatedTests(run, 'implementation', { cwd });
  assert.equal(report.exit_code, 0, report.output);
  assert.equal(report.test_network, 'unix');
  assert.equal(report.sandbox.canary.unix_http, 'ALLOWED');
  for (const key of ['tcp_loopback_bind', 'tcp_wildcard_bind', 'tcp_ipv6_bind', 'unix_outside_bind', 'unix_mdns', 'network']) {
    assert.equal(report.sandbox.canary[key], 'EPERM', key);
    assert.equal(report.sandbox.canary.child_node_probes[key], 'EPERM', `child ${key}`);
  }
  assert.equal(socketModes[0], 0o700);
  assert.equal(existsSync(socketDirs[0]), false);
  assert.equal(run.events.find(event => event.type === 'tests_started').test_network, 'unix');
});

test('F11B none denies Unix HTTP; unix denies TCP wildcard; both remove socket dirs', { skip: sandbox }, async t => {
  const none = fixture(t, unixHttp, { network: 'none' });
  const noneReport = await none.runner.isolatedTests(none.run, 'implementation', { cwd: none.cwd });
  assert.notEqual(noneReport.exit_code, 0);
  assert.match(noneReport.output, /EPERM/);
  assert.equal(noneReport.test_network, 'none');
  assert.equal(none.socketDirs[0], null);
  const tcp = fixture(t, `import test from 'node:test';import assert from 'node:assert/strict';import net from 'node:net';test('TCP wildcard denied',async()=>{const server=net.createServer();const result=await new Promise(ok=>{server.once('error',e=>ok(e.code));server.listen(0,'0.0.0.0',()=>{server.close();ok('ALLOWED')})});assert.equal(result,'ALLOWED')});`);
  const report = await tcp.runner.isolatedTests(tcp.run, 'implementation', { cwd: tcp.cwd });
  assert.notEqual(report.exit_code, 0);
  assert.match(report.output, /EPERM/);
  assert.equal(existsSync(tcp.socketDirs[0]), false);
});

test('F11B private socket dir is removed after test failure and timeout', { skip: sandbox }, async t => {
  for (const [source, timeout] of [
    [`import test from 'node:test';test('fails',()=>{throw Error('expected fail')});`, 10_000],
    [`import test from 'node:test';test('hangs',async()=>new Promise(ok=>setTimeout(ok,10000)));`, 1_000],
  ]) {
    const { runner, run, cwd, socketDirs } = fixture(t, source, { timeout });
    const report = await runner.isolatedTests(run, 'implementation', { cwd });
    assert.notEqual(report.exit_code, 0);
    assert.equal(existsSync(socketDirs[0]), false);
  }
});

test('F11B an overlong canonical socket path refuses before tests start and is removed', { skip: sandbox }, async t => {
  const { runner, run, cwd } = fixture(t, unixHttp);
  const tooLong = join(tmpdir(), 'orch-' + 'x'.repeat(95));
  runner.testSandbox.socketDirFactory = () => { mkdirSync(tooLong, { mode: 0o700 }); return tooLong; };
  await assert.rejects(runner.isolatedTests(run, 'implementation', { cwd }), error => error.message === 'TEST_SOCKET_DIR_TOO_LONG');
  assert.equal(existsSync(tooLong), false);
  assert.equal(run.events.some(event => event.type === 'tests_started'), false);
  assert.equal(run.children.size, 0);
});
