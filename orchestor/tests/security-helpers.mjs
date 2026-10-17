// Shared harness for M0-S security regression tests.
// Class A tests run benign, test-authored inputs only. Class B tests run attacker-shaped payloads
// (marker-writing commands) and execute ONLY when ORCHESTOR_SECURITY_SANDBOX=verified AND a live
// self-check proves the OS sandbox denies external network, writes outside TMPDIR and reads of
// credential directories. Otherwise they are reported NOT_EXECUTED, never PASS.
import test from 'node:test';
import { execFileSync } from 'node:child_process';
import { randomBytes } from 'node:crypto';
import { lstatSync, mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { connect } from 'node:net';
import { tmpdir, userInfo } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const REQUIRED = ['id', 'finding', 'title', 'cls', 'original', 'expected', 'boundary', 'environment'];
const REPO_DIR = dirname(dirname(fileURLToPath(import.meta.url)));
export const FIXTURE_ENV = Object.freeze({ PATH: '/usr/bin:/bin', LANG: 'C', LC_ALL: 'C', HOME: '/var/empty', GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_TERMINAL_PROMPT: '0' });

let sandbox;
const denied = error => ['EPERM', 'EACCES'].includes(error?.code);
function probeWrite(path) {
  try { writeFileSync(path, 'probe', { flag: 'wx' }); } catch (error) { return denied(error) ? null : `write probe ${path}: ${error.code}`; }
  try { unlinkSync(path); } catch {}
  return `write outside TMPDIR succeeded: ${path}`;
}
function probeNetwork() {
  return new Promise(resolve => {
    const socket = connect({ host: '1.1.1.1', port: 443 }); const timer = setTimeout(() => { socket.destroy(); resolve('network probe timed out (ambiguous)'); }, 2_000);
    socket.once('connect', () => { clearTimeout(timer); socket.destroy(); resolve('external network connect succeeded'); });
    socket.once('error', error => { clearTimeout(timer); resolve(denied(error) ? null : `network probe: ${error.code}`); });
  });
}
function probeCredentials() {
  // Metadata-only probe (lstat); never reads, lists or copies credential contents.
  for (const name of ['.codex', '.claude', '.ssh', '.aws']) {
    try { lstatSync(join(userInfo().homedir, name)); return `credential path visible: ~/${name}`; } catch (error) { if (!denied(error) && error.code !== 'ENOENT') return `credential probe ~/${name}: ${error.code}`; }
  }
  return null;
}

/** Memoised live sandbox self-check. */
export function sandboxStatus() {
  sandbox ??= (async () => {
    if (process.env.ORCHESTOR_SECURITY_SANDBOX !== 'verified') return { verified: false, reason: 'ORCHESTOR_SECURITY_SANDBOX is not "verified"' };
    const tag = randomBytes(6).toString('hex');
    const problems = [probeWrite(join(userInfo().homedir, `.orchestor-sbx-probe-${tag}`)), probeWrite(join(REPO_DIR, `.orchestor-sbx-probe-${tag}`)), probeCredentials(), await probeNetwork()].filter(Boolean);
    return problems.length ? { verified: false, reason: `sandbox self-check failed: ${problems.join('; ')}` } : { verified: true, reason: 'self-check passed: network, out-of-scratch writes and credential paths denied' };
  })();
  return sandbox;
}

/**
 * Registers a documented security regression test. Diagnostics carry the required evidence fields
 * and a RESULT line: PASS, or NOT_EXECUTED for Class B without a verified sandbox (a failure is FAIL).
 */
export function securityTest(meta, fn) {
  for (const key of REQUIRED) if (typeof meta?.[key] !== 'string' || !meta[key]) throw new Error(`security test ${meta?.id ?? '?'} is missing ${key}`);
  if (!['A', 'B'].includes(meta.cls)) throw new Error(`security test ${meta.id} has invalid class`);
  test(`${meta.id} [${meta.finding}] ${meta.title}`, async t => {
    t.diagnostic(`threat boundary: ${meta.boundary}`); t.diagnostic(`original failing behaviour: ${meta.original}`); t.diagnostic(`expected secure behaviour: ${meta.expected}`); t.diagnostic(`reproduction environment: class ${meta.cls}; ${meta.environment}`);
    if (meta.cls === 'B') {
      const status = await sandboxStatus();
      if (!status.verified) { t.diagnostic(`RESULT: NOT_EXECUTED (${status.reason})`); t.skip(`NOT_EXECUTED: ${status.reason}`); return; }
      t.diagnostic(`sandbox: ${status.reason}`);
    }
    await fn(t);
    t.diagnostic('RESULT: PASS');
  });
}

export const fixtureGit = (cwd, args, options = {}) => execFileSync('/usr/bin/git', args, { cwd, env: { ...FIXTURE_ENV }, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], ...options });

export function tempRoot(t, prefix = 'orchestor-m0s-') {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return root;
}

/** Disposable repository with one committed base and one linked task worktree. */
export function gitFixture(t, { name = 'task-one' } = {}) {
  const root = tempRoot(t); const repo = join(root, 'repo'); const worktree = join(root, 'worktrees', name);
  mkdirSync(repo); fixtureGit(repo, ['init', '-q']);
  writeFileSync(join(repo, 'README.md'), 'fixture\n'); writeFileSync(join(repo, '.orchestor-disposable'), 'orchestor-disposable-v1\n');
  writeFileSync(join(repo, '.gitignore'), 'node_modules/\n*.log\n'); mkdirSync(join(repo, 'src', 'one'), { recursive: true }); writeFileSync(join(repo, 'src', 'one', 'keep.txt'), 'keep\n');
  mkdirSync(join(repo, 'docs')); symlinkSync('../README.md', join(repo, 'docs', 'readme-link'));
  fixtureGit(repo, ['add', '.']); fixtureGit(repo, ['-c', 'user.email=fixture@example.invalid', '-c', 'user.name=Fixture', 'commit', '-qm', 'base']);
  const baseSha = fixtureGit(repo, ['rev-parse', 'HEAD']).trim();
  mkdirSync(join(root, 'worktrees')); fixtureGit(repo, ['worktree', 'add', '-q', '-b', `task/${name}`, worktree, baseSha]);
  return { root, repo, worktree, name, baseSha, gitDir: join(repo, '.git', 'worktrees', name) };
}

/** Spy with the signature of execFileSync that records calls and never executes anything. */
export function runnerSpy(output = '') {
  const calls = []; const spy = (file, args, options) => { calls.push({ file, args, options }); return output; };
  spy.calls = calls; return spy;
}

export const codeOf = fn => { try { fn(); } catch (error) { return error.message; } return 'NO_ERROR'; };
