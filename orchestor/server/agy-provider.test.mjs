import test from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { AGY_MODES, AGY_PROMPT_INDEX, AgyStream, SANDBOX_EXEC, agyChildEnv, buildAgyArgv, buildAgySandboxProfile, pinAgyBinary, userCacheDir, verifyAgyBinary } from './agy-provider.mjs';

function lab() {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-agy-')));
  const worktree = join(root, 'worktree'), tmp = join(root, 'tmp'), source = join(root, 'bin', 'agy-source');
  mkdirSync(worktree); mkdirSync(tmp); mkdirSync(join(root, 'bin')); writeFileSync(source, '#!/bin/sh\necho fake-agy\n', { mode: 0o755 });
  return { root, worktree, tmp, source, close: () => rmSync(root, { recursive: true, force: true }) };
}
const digest = path => createHash('sha256').update(readFileSync(path)).digest('hex');

test('argv is headless stream-json with an explicit mode and the prompt at a fixed, redactable index', () => {
  const argv = buildAgyArgv({ bin: '/x/agy', prompt: 'do it', mode: AGY_MODES.implementation, model: 'gemini-3.8-flash-medium', effort: 'medium', timeoutSeconds: 900 });
  assert.equal(argv[AGY_PROMPT_INDEX], 'do it');
  assert.deepEqual(argv.slice(0, 2), ['/x/agy', '-p']);
  for (const flag of ['--output-format', 'stream-json', '--mode', 'accept-edits', '--sandbox', '--disable-slash-commands', '--print-timeout', '900s', '--model', '--effort']) assert.ok(argv.includes(flag), flag);
  assert.ok(!argv.includes('--dangerously-skip-permissions'));
  assert.throws(() => buildAgyArgv({ bin: '/x/agy', prompt: 'p', mode: 'auto', timeoutSeconds: 60 }), /AGY_MODE_INVALID/);
  assert.throws(() => buildAgyArgv({ bin: '/x/agy', prompt: ' ', mode: 'plan', timeoutSeconds: 60 }), /AGY_PROMPT_INVALID/);
  assert.throws(() => buildAgyArgv({ bin: '/x/agy', prompt: 'p', mode: 'plan', model: 'bad model', timeoutSeconds: 60 }), /AGY_MODEL_INVALID/);
});

test('the pinned copy must match the expected digest, and a drifted copy is refused before use', () => {
  const l = lab(); try {
    const expected = digest(l.source);
    const pinned = pinAgyBinary({ source: l.source, pinnedDir: join(l.root, 'pin'), expectedSha256: expected });
    assert.equal(verifyAgyBinary(pinned, expected), pinned);
    assert.throws(() => pinAgyBinary({ source: l.source, pinnedDir: join(l.root, 'pin2'), expectedSha256: 'a'.repeat(64) }), /AGY_SOURCE_DIGEST_MISMATCH/);
    rmSync(pinned, { force: true }); writeFileSync(pinned, 'tampered', { mode: 0o755 });
    assert.throws(() => verifyAgyBinary(pinned, expected), /AGY_BINARY_DIGEST_MISMATCH/);
  } finally { l.close(); }
});

test('the profile confines exec, writes and reads; keychain access is opt-in and never the default', () => {
  const l = lab(); try {
    const base = { worktree: l.worktree, binary: l.source, tmpDir: l.tmp };
    const profile = buildAgySandboxProfile(base);
    assert.match(profile, /\(deny process-exec\*\)/);
    assert.match(profile, /\(deny process-exec\* [^\n]*"\/usr\/bin\/security"/);
    assert.match(profile, /\(deny file-write\* \(subpath "\/"\)\)/);
    const readOnly = buildAgySandboxProfile({ ...base, readOnlyWorktree: true });
    assert.match(readOnly, /\(deny file-write\* \(subpath "\/"\)\)/);
    assert.ok(!readOnly.includes(`(allow file-write* (subpath ${JSON.stringify(l.worktree)})`), 'read-only Gravity has no worktree write allowance');
    assert.ok(profile.includes(`(subpath ${JSON.stringify(join(homedir(), '.codex'))})`));
    assert.ok(profile.includes(`(subpath ${JSON.stringify(join(homedir(), '.gemini/config'))})`));
    assert.ok(!profile.includes(join(homedir(), '.local/bin')), 'no exec or read allowance for ~/.local/bin (Serena, uv, other CLIs)');
    const withKeychain = buildAgySandboxProfile({ ...base, keychainCli: true });
    assert.ok(!/\(deny process-exec\* [^\n]*"\/usr\/bin\/security"/.test(withKeychain));
    assert.throws(() => buildAgySandboxProfile({ ...base, keychainCli: 'yes' }), /AGY_KEYCHAIN_OPTION/);
    assert.throws(() => buildAgySandboxProfile({ ...base, worktree: homedir() }), /AGY_WORKTREE/);
    assert.throws(() => buildAgySandboxProfile({ ...base, worktree: '/Users' }), /AGY_WORKTREE/);
    assert.throws(() => buildAgySandboxProfile({ ...base, worktree: 'relative' }), /AGY_WORKTREE/);
    assert.throws(() => buildAgySandboxProfile({ ...base, binary: join(l.root, 'agy') }), /AGY_BINARY_DIR/);
    assert.equal(userCacheDir().endsWith('/C'), true);
    const env = agyChildEnv({ tmpDir: l.tmp });
    assert.deepEqual(Object.keys(env).sort(), ['HOME', 'LANG', 'LOGNAME', 'NO_COLOR', 'PATH', 'SHELL', 'TERM', 'TMPDIR', 'USER']);
  } finally { l.close(); }
});

test('the sandbox profile opens exec and write only for explicit absolute extraExec and extraWrite paths', () => {
  const base = { home: '/Users/u', worktree: '/w/wt', binary: '/opt/agy/agy', tmpDir: '/w/tmp', node: '/usr/local/bin/node', cacheDir: '/w/cache' };
  const plain = buildAgySandboxProfile(base);
  assert.doesNotMatch(plain, /\/c\/extra/);
  const profile = buildAgySandboxProfile({ ...base, extraExec: ['/c/extra-bin'], extraWrite: ['/c/run'] });
  assert.match(profile.split('\n').find(line => line.startsWith('(allow process-exec*')), /\(literal "\/c\/extra-bin"\)\)$/);
  assert.match(profile.split('\n').find(line => line.startsWith('(allow file-write*')), /\(subpath "\/c\/run"\)\)$/);
  assert.throws(() => buildAgySandboxProfile({ ...base, extraExec: ['relative'] }), /AGY_EXTRA_EXEC/);
});

test('the kernel enforces the profile: worktree writable, everything else denied, Serena and other CLIs not executable', { skip: !existsSync(SANDBOX_EXEC) }, async () => {
  const l = lab(); try {
    const profile = buildAgySandboxProfile({ worktree: l.worktree, binary: l.source, tmpDir: l.tmp });
    const run = argv => new Promise(resolve => { const child = spawn(SANDBOX_EXEC, ['-p', profile, ...argv], { cwd: l.worktree, env: agyChildEnv({ tmpDir: l.tmp }), stdio: 'ignore' }); child.on('close', code => resolve(code)); });
    assert.equal(await run(['/bin/sh', '-c', 'echo ok > inside.txt']), 0);
    const outside = join(l.root, 'outside.txt');
    assert.notEqual(await run(['/bin/sh', '-c', `echo x > ${JSON.stringify(outside)}`]), 0); assert.equal(existsSync(outside), false);
    assert.notEqual(await run(['/bin/sh', '-c', `: >> ${JSON.stringify(l.source)}`]), 0, 'pinned binary is not writable');
    assert.notEqual(await run(['/bin/sh', '-c', `echo x > ${JSON.stringify(join(homedir(), '.orchestor-agy-test-canary'))}`]), 0);
    assert.equal(await run([process.execPath, '-e', '0']), 0);
    for (const program of ['/usr/bin/open', '/usr/bin/osascript', '/usr/bin/security', '/usr/bin/ssh', join(homedir(), '.local/bin/serena'), join(homedir(), '.local/bin/uv'), '/usr/local/bin/cloudflared'])
      if (existsSync(program)) assert.equal(await run([program, '--version']), 71, program);
    for (const secret of ['.ssh', '.codex', '.claude', '.config'].map(name => join(homedir(), name))) if (existsSync(secret)) assert.notEqual(await run(['/bin/ls', secret]), 0, secret);
  } finally { l.close(); }
});

const line = value => `${JSON.stringify(value)}\n`;
test('stream-json translation: only a final SUCCESS is COMPLETED; waiting, errors, cancellation and silence are not', () => {
  const ok = new AgyStream();
  const changes = ok.push(line({ event: 'init', conversation_id: 'c1', init: { tools: ['a', 'b'], permission_mode: 'request-review' } })
    + line({ event: 'step_update', step_update: { step_index: 1, state: 'ACTIVE', step_type: 'agent_response', text_delta: 'Hel' } })
    + line({ event: 'step_update', step_update: { step_index: 1, state: 'DONE', step_type: 'agent_response', text_delta: 'lo' } }) + '{"event":"result","res');
  // A repeated ACTIVE step is not a state change and is not re-emitted.
  assert.deepEqual(changes.map(change => change.state), ['RUNNING', 'RUNNING']);
  ok.push('ult":{"status":"SUCCESS","response":"Hello","num_turns":1}}\n');
  assert.deepEqual(ok.finish({ exitCode: 0 }).state, 'COMPLETED');
  assert.equal(ok.finish({ exitCode: 0 }).conversation_id, 'c1');
  assert.equal(ok.finish({ exitCode: 0 }).tools_exposed, 2);
  const outcome = (lines, exit = 0, stopReason = null) => { const s = new AgyStream(); s.push(lines.map(line).join('')); return s.finish({ exitCode: exit, stopReason }).state; };
  assert.equal(outcome([{ event: 'result', result: { status: 'ERROR' } }], 1), 'ERROR');
  assert.equal(outcome([{ event: 'result', result: { status: 'SOMETHING_NEW' } }]), 'ERROR');
  assert.equal(outcome([{ event: 'result', result: { status: 'CANCELED' } }]), 'CANCELED');
  assert.equal(outcome([{ event: 'result', result: { status: 'SUCCESS' } }], 3), 'ERROR', 'a non-zero exit is never COMPLETED');
  assert.equal(outcome([{ event: 'step_update', step_update: { state: 'WAITING_FOR_PERMISSION', step_type: 'tool' } }]), 'INTERRUPTED');
  assert.equal(outcome([{ event: 'init', init: {} }]), 'INTERRUPTED', 'no result event');
  assert.equal(outcome([{ event: 'result', result: { status: 'SUCCESS' } }], null, 'TIMEOUT'), 'INTERRUPTED');
  assert.equal(outcome([{ event: 'result', result: { status: 'SUCCESS' } }], null, 'CANCELLED'), 'CANCELED');
  const waiting = new AgyStream(); assert.equal(waiting.push(line({ event: 'step_update', step_update: { state: 'WAITING', step_type: 'permission' } }))[0].state, 'WAITING');
  const junk = new AgyStream(); junk.push('not json\n{"no_event":1}\n'); assert.equal(junk.finish({ exitCode: 0 }).invalid_lines, 2);
});
