import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { chmodSync, linkSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { assessCodexReadiness, compareGlobalFingerprints, fingerprintGlobalCodexState, REASON_CODES } from '../src/m0-provider-preflight.mjs';

const sha = value => createHash('sha256').update(value).digest('hex');
const SECRET = 'sk-test-SENTINEL-must-never-appear-in-report';
const BUDGET = { timeout_ms: 1_000, context_bytes: 4_096, output_bytes: 16_384 };
const BINDING = { plan_hash: 'a'.repeat(64), base_sha: 'b'.repeat(40), model: 'offline-test-model', budget: BUDGET };
const AUTHORIZATION = { token: 'I_AUTHORIZE_ORCHESTOR_INFERENCE', plan_hash: BINDING.plan_hash, base_sha: BINDING.base_sha, provider: 'codex', model: BINDING.model, budget: BUDGET };
const VERIFIED_ISOLATION = { status: 'VERIFIED', wrap: argv => argv, evidence: 'test double' };

// Builds a safe isolated layout; nothing here is ever executed.
function fixture(t) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-m0-preflight-')));
  t.after(() => { try { chmodSync(join(root, 'iso'), 0o700); } catch {} rmSync(root, { recursive: true, force: true }); });
  const bin = join(root, 'bin'); mkdirSync(bin, { mode: 0o755 }); chmodSync(bin, 0o755);
  const executable = join(bin, 'codex'); const bytes = Buffer.from([0xcf, 0xfa, 0xed, 0xfe, 0x01, 0x02, 0x03, 0x04]);
  writeFileSync(executable, bytes, { mode: 0o755 }); chmodSync(executable, 0o755);
  const isolationRoot = join(root, 'iso'); const home = join(isolationRoot, 'home'); const codexHome = join(home, 'codex-home');
  mkdirSync(codexHome, { recursive: true, mode: 0o700 }); for (const dir of [isolationRoot, home, codexHome]) chmodSync(dir, 0o700);
  writeFileSync(join(codexHome, 'auth.json'), JSON.stringify({ token: SECRET }), { mode: 0o600 });
  const worktree = join(root, 'worktree'); mkdirSync(worktree);
  const realHome = join(root, 'realhome'); mkdirSync(join(realHome, '.codex'), { recursive: true });
  writeFileSync(join(realHome, '.codex', 'auth.json'), JSON.stringify({ token: SECRET }), { mode: 0o600 });
  writeFileSync(join(realHome, '.codex', 'config.toml'), 'model = "global"\n');
  const managed = join(root, 'etc-codex');
  const input = {
    executable, expectedExecutable: { path: executable, sha256: sha(bytes) }, codexHome, isolationRoot, worktree, realHome,
    managedConfigPaths: [managed], launchEnv: { PATH: '/usr/bin:/bin', LANG: 'C', LC_ALL: 'C', HOME: home, CODEX_HOME: codexHome },
    authAttestation: { method: 'isolated_login', attested_by: 'operator' }, isolation: VERIFIED_ISOLATION, authorization: AUTHORIZATION, binding: BINDING,
  };
  return { root, bin, executable, isolationRoot, home, codexHome, worktree, realHome, managed, input };
}
const codes = report => report.reasons.map(reason => reason.code);

test('safe isolated CODEX_HOME is ready; readiness and permission are reported separately and nothing executes', t => {
  const f = fixture(t);
  const report = assessCodexReadiness(f.input);
  assert.deepEqual(report.reasons, []); assert.equal(report.ready, true);
  assert.equal(report.permission.granted, true); assert.equal(report.execution_performed, false); assert.equal(report.ignore_user_config_trusted, false);
  assert.equal(report.checks.authentication.status, 'ATTESTED'); assert.equal(report.checks.isolation.status, 'VERIFIED');
  const { authorization, ...withoutAuthorization } = f.input; void authorization;
  const unauthorized = assessCodexReadiness(withoutAuthorization);
  assert.equal(unauthorized.ready, true); assert.equal(unauthorized.permission.granted, false);
  assert.deepEqual(unauthorized.permission.reasons, [{ code: 'AUTHORIZATION_REQUIRED', subject: 'authorization' }]);
});

test('missing CODEX_HOME directory fails closed', t => {
  const f = fixture(t); rmSync(f.codexHome, { recursive: true });
  const report = assessCodexReadiness(f.input);
  assert.equal(report.ready, false); assert.ok(codes(report).includes('CODEX_HOME_MISSING')); assert.ok(codes(report).includes('AUTH_MATERIAL_MISSING'));
});

test('symlink attacks on CODEX_HOME, its ancestors, its entries, and hard-linked credentials are rejected', t => {
  const f = fixture(t);
  rmSync(f.codexHome, { recursive: true }); symlinkSync(join(f.realHome, '.codex'), f.codexHome);
  assert.ok(codes(assessCodexReadiness(f.input)).includes('CODEX_HOME_SYMLINK'));

  const g = fixture(t); const realIso = join(g.root, 'real-iso'); mkdirSync(realIso, { mode: 0o700 });
  const linkedHome = join(g.home, 'linked'); symlinkSync(realIso, linkedHome);
  assert.ok(codes(assessCodexReadiness({ ...g.input, codexHome: join(linkedHome, 'x'), launchEnv: { ...g.input.launchEnv, CODEX_HOME: join(linkedHome, 'x') } })).some(code => code === 'CODEX_HOME_MISSING' || code === 'CODEX_HOME_SYMLINK'));
  mkdirSync(join(realIso, 'x'), { mode: 0o700 });
  assert.ok(codes(assessCodexReadiness({ ...g.input, codexHome: join(linkedHome, 'x'), launchEnv: { ...g.input.launchEnv, CODEX_HOME: join(linkedHome, 'x') } })).includes('CODEX_HOME_SYMLINK'));

  const h = fixture(t); rmSync(join(h.codexHome, 'auth.json')); symlinkSync(join(h.realHome, '.codex', 'auth.json'), join(h.codexHome, 'auth.json'));
  const entryReport = assessCodexReadiness(h.input);
  assert.ok(entryReport.reasons.some(reason => reason.code === 'CODEX_HOME_ENTRY_SYMLINK' && reason.subject === 'codex_home/auth.json'));

  const k = fixture(t); rmSync(join(k.codexHome, 'auth.json')); linkSync(join(k.realHome, '.codex', 'auth.json'), join(k.codexHome, 'auth.json'));
  assert.ok(codes(assessCodexReadiness(k.input)).includes('AUTH_MATERIAL_SHARED'));
});

test('unexpected global configuration dependency and inherited configuration paths are rejected', t => {
  const f = fixture(t); mkdirSync(f.managed);
  const managed = assessCodexReadiness(f.input);
  assert.deepEqual(managed.reasons, [{ code: 'GLOBAL_CONFIG_DEPENDENCY', subject: f.managed }]);

  const g = fixture(t);
  const inherited = assessCodexReadiness({ ...g.input, launchEnv: { ...g.input.launchEnv, HOME: g.realHome, CODEX_HOME: join(g.realHome, '.codex'), XDG_CONFIG_HOME: join(g.realHome, '.config'), NODE_OPTIONS: '--require /tmp/x.js' } });
  assert.deepEqual(codes(inherited), ['LAUNCH_ENV_UNEXPECTED_VARIABLE', 'LAUNCH_ENV_CODEX_HOME_UNBOUND', 'LAUNCH_ENV_HOME_NOT_ISOLATED', 'LAUNCH_ENV_INHERITED_CONFIG_PATH']);

  const unbound = { ...g.input.launchEnv }; delete unbound.CODEX_HOME;
  assert.ok(codes(assessCodexReadiness({ ...g.input, launchEnv: unbound })).includes('LAUNCH_ENV_CODEX_HOME_UNBOUND'));
  const globalHome = assessCodexReadiness({ ...g.input, codexHome: join(g.realHome, '.codex'), launchEnv: { ...g.input.launchEnv, CODEX_HOME: join(g.realHome, '.codex') } });
  assert.ok(codes(globalHome).includes('CODEX_HOME_IS_GLOBAL')); assert.ok(codes(globalHome).includes('CODEX_HOME_OUTSIDE_ISOLATION_ROOT'));

  const k = fixture(t); writeFileSync(join(k.codexHome, 'config.toml'), 'sandbox_mode = "danger-full-access"\n', { mode: 0o600 });
  assert.ok(codes(assessCodexReadiness(k.input)).includes('CODEX_CONFIG_UNPINNED'));
  assert.ok(codes(assessCodexReadiness({ ...k.input, codexConfigSha256: '0'.repeat(64) })).includes('CODEX_CONFIG_MISMATCH'));
  assert.equal(assessCodexReadiness({ ...k.input, codexConfigSha256: sha('sandbox_mode = "danger-full-access"\n') }).ready, true);
  writeFileSync(join(k.codexHome, 'sessions'), ''); chmodSync(join(k.codexHome, 'sessions'), 0o600);
  assert.ok(codes(assessCodexReadiness({ ...k.input, codexConfigSha256: sha('sandbox_mode = "danger-full-access"\n') })).includes('CODEX_HOME_UNEXPECTED_ENTRY'));
});

test('unverified authentication fails closed and credential material never appears in the report', t => {
  const f = fixture(t);
  const env = { ...f.input.launchEnv, OPENAI_API_KEY: SECRET };
  const noAttestation = assessCodexReadiness({ ...f.input, launchEnv: env, authAttestation: undefined });
  assert.deepEqual(codes(noAttestation), ['AUTH_UNVERIFIED']); assert.equal(noAttestation.checks.authentication.status, 'UNVERIFIED');
  assert.equal(noAttestation.checks.authentication.material_present.api_key_env, true);
  assert.equal(JSON.stringify(noAttestation).includes(SECRET), false);
  assert.ok(codes(assessCodexReadiness({ ...f.input, authAttestation: { method: 'api_key_env', attested_by: 'operator' } })).includes('AUTH_MATERIAL_MISSING'));
  assert.ok(codes(assessCodexReadiness({ ...f.input, authAttestation: { method: 'copied_login', attested_by: 'operator' } })).includes('AUTH_UNVERIFIED'));
  chmodSync(join(f.codexHome, 'auth.json'), 0o644);
  assert.ok(codes(assessCodexReadiness(f.input)).includes('AUTH_MATERIAL_UNSAFE'));
});

test('incorrect executable identity is rejected', t => {
  const f = fixture(t);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, expectedExecutable: { path: '/opt/codex/bin/codex', sha256: f.input.expectedExecutable.sha256 } })), ['EXECUTABLE_LOCATION_MISMATCH']);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, expectedExecutable: { path: f.executable, sha256: '0'.repeat(64) } })), ['EXECUTABLE_DIGEST_MISMATCH']);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, expectedExecutable: { path: f.executable } })), ['EXECUTABLE_DIGEST_UNPINNED']);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, executable: 'bin/codex' })), ['EXECUTABLE_PATH_INVALID']);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, executable: join(f.bin, 'missing') })), ['EXECUTABLE_MISSING']);
  const link = join(f.bin, 'codex-link'); symlinkSync(f.executable, link);
  assert.deepEqual(codes(assessCodexReadiness({ ...f.input, executable: link, expectedExecutable: { ...f.input.expectedExecutable, path: link } })), ['EXECUTABLE_SYMLINK']);
  const script = join(f.bin, 'codex.js'); const body = '#!/usr/bin/env node\nconsole.log(1)\n'; writeFileSync(script, body, { mode: 0o755 });
  const scripted = assessCodexReadiness({ ...f.input, executable: script, expectedExecutable: { path: script, sha256: sha(body) } });
  assert.deepEqual(codes(scripted), ['EXECUTABLE_INTERPRETER_UNPINNED']); assert.equal(scripted.checks.executable.interpreter, '/usr/bin/env node');
  chmodSync(f.executable, 0o775);
  assert.ok(codes(assessCodexReadiness(f.input)).includes('EXECUTABLE_UNSAFE_PERMISSIONS'));
});

test('missing or unverifiable isolation fails closed', t => {
  const f = fixture(t);
  const { isolation, ...runtimeDefault } = f.input; void isolation;
  const runtime = assessCodexReadiness(runtimeDefault);
  assert.deepEqual(codes(runtime), ['ISOLATION_UNVERIFIED']); assert.equal(runtime.ready, false); assert.equal(runtime.permission.granted, false);
  assert.deepEqual(runtime.permission.reasons, [{ code: 'READINESS_NOT_MET', subject: 'readiness' }]);
  assert.ok(codes(assessCodexReadiness({ ...f.input, isolation: { status: 'VERIFIED' } })).includes('ISOLATION_UNVERIFIED'));
  assert.ok(codes(assessCodexReadiness({ ...f.input, isolation: null })).includes('ISOLATION_UNVERIFIED'));
  chmodSync(f.codexHome, 0o755);
  assert.ok(codes(assessCodexReadiness(f.input)).includes('CODEX_HOME_UNSAFE_PERMISSIONS'));
  chmodSync(f.codexHome, 0o700);
  const inWorktree = join(f.worktree, 'codex-home'); mkdirSync(inWorktree, { mode: 0o700 });
  assert.ok(codes(assessCodexReadiness({ ...f.input, codexHome: inWorktree, launchEnv: { ...f.input.launchEnv, CODEX_HOME: inWorktree } })).includes('CODEX_HOME_OVERLAPS_WORKTREE'));
  chmodSync(f.isolationRoot, 0o777);
  assert.ok(codes(assessCodexReadiness(f.input)).includes('ISOLATION_ROOT_INVALID'));
  assert.deepEqual(codes(assessCodexReadiness(null)), ['INPUT_INVALID']);
});

test('denied authorization never grants permission even when ready', t => {
  const f = fixture(t);
  for (const authorization of [
    { ...AUTHORIZATION, token: 'I_APPROVE_ORCHESTOR_PLAN' },
    { ...AUTHORIZATION, base_sha: 'c'.repeat(40) },
    { ...AUTHORIZATION, plan_hash: 'd'.repeat(64) },
    { ...AUTHORIZATION, provider: 'claude' },
    { ...AUTHORIZATION, model: 'other-model' },
    { ...AUTHORIZATION, budget: { ...BUDGET, timeout_ms: 2_000 } },
  ]) {
    const report = assessCodexReadiness({ ...f.input, authorization });
    assert.equal(report.ready, true); assert.equal(report.permission.granted, false); assert.equal(report.execution_performed, false);
    assert.deepEqual(report.permission.reasons, [{ code: 'AUTHORIZATION_INVALID', subject: 'authorization' }]);
  }
  assert.equal(assessCodexReadiness({ ...f.input, binding: undefined }).permission.granted, false);
});

test('assessment is deterministic, read-only, and the module cannot spawn processes', t => {
  const f = fixture(t); mkdirSync(f.managed);
  const input = { ...f.input, executable: join(f.bin, 'missing'), authAttestation: undefined, isolation: undefined };
  const before = fingerprintGlobalCodexState({ realHome: f.realHome, managedConfigPaths: [f.managed] });
  const first = assessCodexReadiness(input); const second = assessCodexReadiness(input);
  assert.deepEqual(first, second); assert.match(first.assessment_sha256, /^[0-9a-f]{64}$/);
  const order = codes(first).map(code => REASON_CODES.indexOf(code)); assert.deepEqual(order, [...order].sort((a, b) => a - b));
  assert.equal(compareGlobalFingerprints(before, fingerprintGlobalCodexState({ realHome: f.realHome, managedConfigPaths: [f.managed] })).mutated, false);
  utimesSync(join(f.realHome, '.codex', 'config.toml'), new Date(0), new Date(0));
  const after = compareGlobalFingerprints(before, fingerprintGlobalCodexState({ realHome: f.realHome, managedConfigPaths: [f.managed] }));
  assert.deepEqual(after, { mutated: true, changed: [join(f.realHome, '.codex', 'config.toml')] });
  const source = readFileSync(new URL('../src/m0-provider-preflight.mjs', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /from 'node:child_process'|import\(|\b(?:spawn|spawnSync|exec|execSync|execFile|execFileSync|fork)\(|\b(?:writeFile|writeFileSync|appendFileSync|mkdirSync|copyFileSync|cpSync|renameSync|rmSync|unlinkSync|chmodSync|chownSync|symlinkSync|linkSync|utimesSync)\b/);
});
