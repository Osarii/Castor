// M0-S1 regression tests for audit finding F2 (host git trusts provider-controlled metadata).
// Class A only: Git is replaced by a recording spy, except SG-09 which runs real Git on a benign fixture.
import assert from 'node:assert/strict';
import { appendFileSync, mkdirSync, readFileSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { ALLOWED_SUBCOMMANDS, GIT_CONFIG_OVERRIDES, GIT_ENV, createSafeGit, repositoryIdentity, verifyIdentity, worktreeIdentity } from '../src/safe-git.mjs';
import { codeOf, gitFixture, runnerSpy, securityTest } from './security-helpers.mjs';

const ENV_A = 'node --test, macOS, Apple Git 2.39; disposable fixture repo + linked worktree under TMPDIR; Git replaced by a recording spy (no command executed)';
const BOUNDARY = 'provider-writable worktree (gitlink, nested git dirs, repo metadata) -> unsandboxed orchestrator git process';

securityTest({
  id: 'SG-01', finding: 'F2', cls: 'A', title: 'capturing an identity and constructing a client run no git',
  original: 'n/a (new module); production helpers call execFileSync("git", ["-C", worktree, ...]) on first use',
  expected: 'worktreeIdentity() and createSafeGit() only read metadata files; the runner is not invoked until run()',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = gitFixture(t); const spy = runnerSpy();
  const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
  assert.equal(spy.calls.length, 0); assert.ok(Object.isFrozen(git) && Object.isFrozen(git.identity));
  assert.equal(git.identity.gitDir, f.gitDir); assert.equal(git.identity.commonDir, join(f.repo, '.git'));
});

securityTest({
  id: 'SG-02', finding: 'F2', cls: 'A', title: 'a rewritten gitlink fails GITLINK_TAMPERED before any git process starts',
  original: 'audit F2: worktree/.git rewritten to "gitdir: <wt>/src/one/alt/.git"; host `git -C <wt> diff` followed it and ran the attacker fsmonitor command',
  expected: 'run() re-verifies the pinned gitlink and throws ORCH_M0S_GITLINK_TAMPERED; the spy records zero calls',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = gitFixture(t); const spy = runnerSpy();
  const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
  mkdirSync(join(f.worktree, 'src', 'one', 'alt', '.git'), { recursive: true });
  writeFileSync(join(f.worktree, '.git'), `gitdir: ${join(f.worktree, 'src', 'one', 'alt', '.git')}\n`);
  assert.equal(codeOf(() => git.run(['status', '--porcelain'])), 'ORCH_M0S_GITLINK_TAMPERED'); assert.equal(spy.calls.length, 0);
});

securityTest({
  id: 'SG-03', finding: 'F2', cls: 'A', title: 'tampering with the back-link or commondir fails closed',
  original: 'production code never inspects <repo>/.git/worktrees/<id>/{gitdir,commondir}; git resolves the common dir from whatever commondir says',
  expected: 'any change to gitdir or commondir (even same-length rewrites or replacement by a symlink) throws GITLINK_TAMPERED before Git runs',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  for (const mutate of [
    f => writeFileSync(join(f.gitDir, 'commondir'), '../../\n'),
    f => { const back = join(f.gitDir, 'gitdir'); const text = readFileSync(back, 'utf8'); rmSync(back); writeFileSync(back, text); },
    f => { const common = join(f.gitDir, 'commondir'); renameSync(common, `${common}.orig`); symlinkSync(`${common}.orig`, common); },
  ]) {
    const f = gitFixture(t); const spy = runnerSpy(); const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
    mutate(f); assert.equal(codeOf(() => git.run(['rev-parse', 'HEAD'])), 'ORCH_M0S_GITLINK_TAMPERED'); assert.equal(spy.calls.length, 0);
  }
});

securityTest({
  id: 'SG-04', finding: 'F2', cls: 'A', title: 'a mutated repository config, attributes or worktree config fails GIT_METADATA_TAMPERED',
  original: 'production git reads <repo>/.git/config (core.fsmonitor, filters, diff drivers) without detecting changes made after provisioning',
  expected: 'protected metadata is fingerprinted at capture; any later change, or a new config.worktree, throws before Git runs',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  for (const mutate of [
    f => appendFileSync(join(f.repo, '.git', 'config'), '[core]\n\tfsmonitor = /nonexistent/not-run\n'),
    f => { mkdirSync(join(f.repo, '.git', 'info'), { recursive: true }); writeFileSync(join(f.repo, '.git', 'info', 'attributes'), '* filter=x\n'); },
    f => writeFileSync(join(f.gitDir, 'config.worktree'), '[core]\n\thooksPath = /tmp\n'),
  ]) {
    const f = gitFixture(t); const spy = runnerSpy(); const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
    mutate(f); assert.equal(codeOf(() => git.run(['status'])), 'ORCH_M0S_GIT_METADATA_TAMPERED'); assert.equal(spy.calls.length, 0);
  }
});

securityTest({
  id: 'SG-05', finding: 'F2', cls: 'A', title: 'the child receives explicit git-dir/work-tree, neutralising config and a minimal env',
  original: 'production calls inherit process.env (GIT_DIR, GIT_CONFIG_*, HOME, PATH) and let git discover the repository from the worktree',
  expected: 'argv starts --git-dir <pinned> --work-tree <pinned>, carries every override (fsmonitor=false, hooksPath=/dev/null, ...), diff family gets --no-ext-diff --no-textconv; env deep-equals GIT_ENV',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = gitFixture(t); const spy = runnerSpy('');
  process.env.GIT_DIR = '/should/not/leak'; t.after(() => { delete process.env.GIT_DIR; });
  const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
  git.run(['diff', '--name-only', f.baseSha, '--']);
  const [{ file, args, options }] = spy.calls;
  assert.equal(file, '/usr/bin/git'); assert.deepEqual(args.slice(0, 5), ['--git-dir', f.gitDir, '--work-tree', f.worktree, '--no-replace-objects']);
  for (const value of GIT_CONFIG_OVERRIDES) assert.ok(args.includes(value), value);
  assert.ok(args.includes('core.fsmonitor=false') && args.includes('core.hooksPath=/dev/null'));
  const command = args.indexOf('diff'); assert.deepEqual(args.slice(command, command + 3), ['diff', '--no-ext-diff', '--no-textconv']);
  assert.deepEqual(options.env, { ...GIT_ENV }); assert.equal(options.shell, false); assert.equal(options.cwd, f.worktree);
});

securityTest({
  id: 'SG-06', finding: 'F2', cls: 'A', title: 'identity capture rejects worktrees that are not exactly what was provisioned',
  original: 'production accepts any directory path and lets git interpret its .git file',
  expected: 'symlinked .git, a gitlink to another dir, an invalid name, a repo path with a symlink or a worktree inside the repo throw GIT_IDENTITY',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const a = gitFixture(t); renameSync(join(a.worktree, '.git'), join(a.worktree, 'gitlink')); symlinkSync(join(a.worktree, 'gitlink'), join(a.worktree, '.git'));
  assert.equal(codeOf(() => worktreeIdentity({ repo: a.repo, worktree: a.worktree, name: a.name })), 'ORCH_M0S_GIT_IDENTITY');
  const b = gitFixture(t); writeFileSync(join(b.worktree, '.git'), `gitdir: ${join(b.repo, '.git')}\n`);
  assert.equal(codeOf(() => worktreeIdentity({ repo: b.repo, worktree: b.worktree, name: b.name })), 'ORCH_M0S_GIT_IDENTITY');
  const c = gitFixture(t);
  assert.equal(codeOf(() => worktreeIdentity({ repo: c.repo, worktree: c.worktree, name: '../x' })), 'ORCH_M0S_GIT_IDENTITY');
  symlinkSync(c.repo, join(c.root, 'repo-link'));
  assert.equal(codeOf(() => worktreeIdentity({ repo: join(c.root, 'repo-link'), worktree: c.worktree, name: c.name })), 'ORCH_M0S_GIT_IDENTITY');
  assert.equal(codeOf(() => worktreeIdentity({ repo: c.repo, worktree: join(c.repo, 'src'), name: c.name })), 'ORCH_M0S_GIT_IDENTITY');
  writeFileSync(join(c.repo, 'not-a-repo'), ''); assert.equal(codeOf(() => repositoryIdentity({ repo: join(c.repo, 'src') })), 'ORCH_M0S_GIT_IDENTITY');
});

securityTest({
  id: 'SG-07', finding: 'F2', cls: 'A', title: 'subcommands and options that escape the identity are refused before Git runs',
  original: 'production helpers accept arbitrary argv',
  expected: 'non-allowlisted subcommands (config, worktree, fetch, -c), --exec-path, --git-dir, --output and --ext-diff after the subcommand, and unknown extra config keys throw GIT_ARGS',
  boundary: 'orchestrator caller input -> git process authority', environment: ENV_A,
}, t => {
  const f = gitFixture(t); const spy = runnerSpy(); const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }), { runner: spy });
  for (const args of [['config', 'core.fsmonitor', 'x'], ['worktree', 'add', 'x'], ['fetch'], ['-c', 'core.fsmonitor=x', 'status'], ['diff', '--output=/tmp/x'], ['diff', '--ext-diff'], ['log', '--exec-path=/tmp'], ['status', '--git-dir=/tmp'], ['status', 'a\0b'], []])
    assert.equal(codeOf(() => git.run(args)), 'ORCH_M0S_GIT_ARGS', JSON.stringify(args));
  assert.equal(codeOf(() => git.run(['commit', '-m', 'x'], { config: { 'core.fsmonitor': 'x' } })), 'ORCH_M0S_GIT_ARGS');
  assert.equal(codeOf(() => git.run(['diff', '--', '--output=literal-path'])), 'NO_ERROR');
  assert.ok(!ALLOWED_SUBCOMMANDS.includes('config')); assert.equal(spy.calls.length, 1);
});

securityTest({
  id: 'SG-08', finding: 'F2', cls: 'A', title: 'git failures surface as GIT_FAILED with bounded detail; allowed exit codes return output',
  original: 'production lets execFileSync errors (including stderr of attacker-influenced commands) propagate unbounded',
  expected: 'non-allowed exit -> ORCH_M0S_GIT_FAILED with status and stderr capped at 2048 bytes; allowExitCodes returns stdout',
  boundary: 'git process -> orchestrator error handling', environment: ENV_A,
}, t => {
  const f = gitFixture(t); const identity = worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name });
  const failing = () => { const error = new Error('x'); error.status = 128; error.stderr = 'e'.repeat(10_000); error.stdout = 'partial'; throw error; };
  let caught; try { createSafeGit(identity, { runner: failing }).run(['status']); } catch (error) { caught = error; }
  assert.equal(caught.message, 'ORCH_M0S_GIT_FAILED'); assert.equal(caught.detail.status, 128); assert.equal(caught.detail.stderr.length, 2048);
  const one = () => { const error = new Error('x'); error.status = 1; error.stdout = 'out'; throw error; };
  assert.equal(createSafeGit(identity, { runner: one }).run(['check-ignore', '--stdin'], { input: 'a\n', allowExitCodes: [1] }), 'out');
});

securityTest({
  id: 'SG-09', finding: 'F2', cls: 'A', title: 'real git works through the pinned identity on a benign fixture',
  original: 'n/a (functional baseline for the new helper)',
  expected: 'rev-parse/status/ls-tree succeed via /usr/bin/git with the minimal env; the identity still verifies afterwards',
  boundary: BOUNDARY, environment: 'node --test, macOS, Apple Git 2.39 (/usr/bin/git); benign fixture authored by the test; no attacker-controlled config or hooks',
}, t => {
  const f = gitFixture(t); const git = createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name }));
  assert.equal(git.run(['rev-parse', 'HEAD']).trim(), f.baseSha);
  writeFileSync(join(f.worktree, 'src', 'one', 'new.txt'), 'x\n');
  assert.match(git.run(['status', '--porcelain=v1', '--untracked-files=all']), /\?\? src\/one\/new\.txt/);
  assert.match(git.run(['ls-tree', '-r', '--name-only', f.baseSha]), /src\/one\/keep\.txt/);
  assert.equal(verifyIdentity(git.identity), true);
  const main = createSafeGit(repositoryIdentity({ repo: f.repo })); assert.equal(main.run(['rev-parse', 'HEAD']).trim(), f.baseSha);
});
