// FIX-P3-P4 regression tests: repository substitution (P3) and pre-verification module execution (P4).
// Class A: disposable fixtures under TMPDIR, real /usr/bin/git on test-authored repos, the real bootstrap in a
// child process with a minimal env. Only --prepare-authorization runs (fails or writes a request under a temp
// HOME); no Lima, no VM and no provider is reached.
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readFileSync, renameSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { FakeLimaTransport } from '../infra/lima/runner-transport.mjs';
import { fixtureGit, gitFixture, securityTest, tempRoot } from './security-helpers.mjs';

const SOURCE = resolve('.'); const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const ENV_A = 'node --test, macOS, Apple Git 2.39; disposable source root + git fixtures under TMPDIR; bootstrap run as a child with PATH=/usr/bin:/bin and a temp HOME';
const P3 = 'filesystem writer of the orchestrator worktree / gitlink -> repository identity bound into the operator authorization';
const P4 = 'filesystem writer of the source root -> code executed by the bootstrap before and after the trust-anchor check';
const commit = (cwd, message) => { fixtureGit(cwd, ['-c', 'user.email=fixture@example.invalid', '-c', 'user.name=Fixture', 'commit', '-q', '--allow-empty', '-m', message]); return fixtureGit(cwd, ['rev-parse', 'HEAD']).trim(); };

/** Copies the bootstrap closure into `root` and writes an external anchor pinning it. */
function sourceRoot(root, anchorDir, repositoryRoot = '/director-pinned/repository') {
  for (const path of ['bin', 'src', 'infra/lima']) cpSync(join(SOURCE, path), join(root, path), { recursive: true });
  return { root, anchor: () => writeAnchor(root, anchorDir, repositoryRoot) };
}
function writeAnchor(root, anchorDir, repositoryRoot) {
  const manifestPath = join(root, 'infra/lima/m1-c4-source-manifest.json'); const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
  const path = join(anchorDir, 'anchor.json');
  writeFileSync(path, JSON.stringify({ schema: 'orchestor.m1-c4-trust-anchor/v1', source_root: root, repository_root: repositoryRoot, manifest_sha256: sha(readFileSync(manifestPath)), bootstrap_sha256: sha(readFileSync(join(root, 'bin/m1-c4-one-shot-launcher.mjs'))), files: manifest.files }));
  return path;
}
function rehash(root, relative) { const path = join(root, 'infra/lima/m1-c4-source-manifest.json'); const manifest = JSON.parse(readFileSync(path, 'utf8')); manifest.files[relative] = sha(readFileSync(join(root, relative))); writeFileSync(path, `${JSON.stringify(manifest, null, 2)}\n`); }
const sideEffect = (marker, text) => `import { writeFileSync as fixtureSideEffect } from 'node:fs'; fixtureSideEffect(${JSON.stringify(marker)}, 'ran');\n${text}`;
function bootstrap(root, anchor, args, { home, env = {} } = {}) {
  const result = spawnSync(process.execPath, [join(root, 'bin/m1-c4-one-shot-launcher.mjs'), ...args, '--trust-anchor', anchor], { encoding: 'utf8', env: { PATH: '/usr/bin:/bin', HOME: home ?? '/var/empty', ...env } });
  return { ...result, code: /ORCH_M1C4_[A-Z_]+/.exec(result.stderr)?.[0] ?? (result.status === 0 ? 'OK' : result.stderr.slice(0, 300)) };
}
/** Trusted repository + registered worktree whose `orchestor/` is the source root, as in the canonical layout. */
function repositoryFixture(t) {
  const f = gitFixture(t); const home = join(f.root, 'home'); mkdirSync(home);
  const source = sourceRoot(join(f.worktree, 'orchestor'), f.root, f.repo);
  const prepare = (baseSha = f.baseSha, options = {}) => bootstrap(source.root, options.anchor ?? source.anchor(), ['--prepare-authorization', '--base-sha', baseSha], { home, ...options });
  return { ...f, home, source, prepare };
}
/** Clone of the trusted repository with a worktree registered under the same name at the same commit. */
function forgedRepository(f) {
  const forged = join(f.root, 'forged'); fixtureGit(f.root, ['clone', '-q', '--no-hardlinks', f.repo, forged]);
  const worktree = join(f.root, 'forged-worktree'); fixtureGit(forged, ['worktree', 'add', '-q', '--detach', worktree, f.baseSha]);
  renameSync(join(forged, '.git', 'worktrees', 'forged-worktree'), join(forged, '.git', 'worktrees', f.name));
  return { forged, gitDir: join(forged, '.git', 'worktrees', f.name) };
}

securityTest({
  id: 'P3-01', finding: 'P3', cls: 'A', title: 'baseline: the bootstrap binds the request to the anchored repository and its registered HEAD',
  original: 'n/a (functional baseline for the substitution cases below)',
  expected: '--prepare-authorization succeeds and the PENDING request carries repository_root = anchor.repository_root and base_sha = HEAD',
  boundary: P3, environment: ENV_A,
}, t => {
  const f = repositoryFixture(t); const result = f.prepare();
  assert.equal(result.code, 'OK', result.stderr); const request = JSON.parse(result.stdout);
  assert.equal(request.status, 'PENDING'); assert.equal(request.repository_root, f.repo); assert.equal(request.base_sha, f.baseSha);
});

securityTest({
  id: 'P3-02', finding: 'P3', cls: 'A', title: 'a forged repository with identical history and HEAD is refused',
  original: 'attack: gitlink rewritten to a clone of the trusted repository whose worktree back-link names our worktree',
  expected: 'safe-git resolves the forged repository and the bootstrap fails REPOSITORY_UNTRUSTED (HEAD equality is not enough)',
  boundary: P3, environment: ENV_A,
}, t => {
  const f = repositoryFixture(t); const forged = forgedRepository(f);
  writeFileSync(join(forged.gitDir, 'gitdir'), `${f.worktree}/.git\n`); writeFileSync(join(f.worktree, '.git'), `gitdir: ${forged.gitDir}\n`);
  assert.equal(fixtureGit(f.worktree, ['rev-parse', 'HEAD']).trim(), f.baseSha);
  assert.equal(f.prepare().code, 'ORCH_M1C4_REPOSITORY_UNTRUSTED');
});

securityTest({
  id: 'P3-03', finding: 'P3', cls: 'A', title: 'a changed HEAD invalidates preparation and an existing approval',
  original: 'attack: a new commit, or a direct rewrite of <gitdir>/HEAD, after the operator chose base_sha',
  expected: 'preparation fails OPTIONS; an approval prepared before the change fails AUTHORIZATION_BINDING before any controller is built',
  boundary: P3, environment: ENV_A,
}, async t => {
  const f = repositoryFixture(t); commit(f.worktree, 'moved');
  assert.equal(f.prepare().code, 'ORCH_M1C4_OPTIONS');
  const g = repositoryFixture(t); const other = commit(g.repo, 'other'); writeFileSync(join(g.gitDir, 'HEAD'), `${other}\n`);
  assert.equal(g.prepare().code, 'ORCH_M1C4_OPTIONS'); assert.equal(g.prepare(other).code, 'OK');
  const h = repositoryFixture(t); const launcher = await import(pathToFileURL(join(h.source.root, 'src/m1-c4-one-shot-launcher.mjs')).href);
  const registryDir = join(h.root, 'registry'); const sourceManifestSha = launcher.requiredSources().manifest_sha256;
  const request = launcher.prepareAuthorization({ root: h.source.root, baseSha: h.baseSha, sourceManifestSha, registryDir, approvalId: 'a'.repeat(32), trustedRepository: h.repo });
  launcher.authorizePreparedRequest({ registryDir, approvalId: request.approval_id, confirm: `AUTHORIZE ${request.approval_id}` });
  commit(h.worktree, 'after approval'); const transport = new FakeLimaTransport();
  await assert.rejects(launcher.runOneShot({ root: h.source.root, stateDir: join(h.root, 'state'), baseSha: h.baseSha, approvalId: request.approval_id, registryDir, transport, preflightOnly: false, trustedRepository: h.repo }), /AUTHORIZATION_BINDING/);
  assert.equal(transport.getInvocations().length, 0);
});

securityTest({
  id: 'P3-04', finding: 'P3', cls: 'A', title: 'gitlink substitution within the trusted repository fails closed',
  original: 'attack: gitlink pointed at the main .git, at another registered worktree, or written as a relative path',
  expected: 'every variant fails REPOSITORY_HEAD_UNAVAILABLE: the back-link must name this worktree and the gitlink must be absolute and canonical',
  boundary: P3, environment: ENV_A,
}, t => {
  const f = repositoryFixture(t); writeFileSync(join(f.worktree, '.git'), `gitdir: ${join(f.repo, '.git')}\n`);
  assert.equal(f.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
  const g = repositoryFixture(t); fixtureGit(g.repo, ['worktree', 'add', '-q', '--detach', join(g.root, 'worktrees', 'task-two'), g.baseSha]);
  writeFileSync(join(g.worktree, '.git'), `gitdir: ${join(g.repo, '.git', 'worktrees', 'task-two')}\n`);
  assert.equal(g.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
  const h = repositoryFixture(t); writeFileSync(join(h.worktree, '.git'), 'gitdir: ../../repo/.git/worktrees/task-one\n');
  assert.equal(fixtureGit(h.worktree, ['rev-parse', 'HEAD']).trim(), h.baseSha, 'git itself accepts the relative gitlink');
  assert.equal(h.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
});

securityTest({
  id: 'P3-05', finding: 'P3', cls: 'A', title: 'symlinked gitlink, symlinked worktree gitdir and a symlinked anchor repository path are refused',
  original: 'attack: symlinks redirect identity resolution while keeping the textual paths',
  expected: 'symlinked .git or <repo>/.git/worktrees/<name> fail REPOSITORY_HEAD_UNAVAILABLE; an anchor naming the repository through a symlink fails REPOSITORY_UNTRUSTED',
  boundary: P3, environment: ENV_A,
}, t => {
  const f = repositoryFixture(t); renameSync(join(f.worktree, '.git'), join(f.root, 'gitlink')); symlinkSync(join(f.root, 'gitlink'), join(f.worktree, '.git'));
  assert.equal(f.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
  const g = repositoryFixture(t); renameSync(g.gitDir, join(g.root, 'moved-gitdir')); symlinkSync(join(g.root, 'moved-gitdir'), g.gitDir);
  assert.equal(g.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
  const h = repositoryFixture(t); const link = join(h.root, 'repo-link'); symlinkSync(h.repo, link);
  assert.equal(h.prepare(h.baseSha, { anchor: writeAnchor(h.source.root, h.root, link) }).code, 'ORCH_M1C4_REPOSITORY_UNTRUSTED');
});

securityTest({
  id: 'P3-06', finding: 'P3', cls: 'A', title: 'alternate common directories, via commondir or inherited Git environment, cannot substitute the repository',
  original: 'attack: <gitdir>/commondir pointed at a forged repository; GIT_DIR/GIT_COMMON_DIR/GIT_WORK_TREE/GIT_CONFIG_PARAMETERS exported to the bootstrap',
  expected: 'a rewritten commondir fails REPOSITORY_HEAD_UNAVAILABLE; inherited Git variables are ignored, so only the trusted HEAD is accepted',
  boundary: P3, environment: ENV_A,
}, t => {
  const f = repositoryFixture(t); const forged = forgedRepository(f); writeFileSync(join(f.gitDir, 'commondir'), `${join(forged.forged, '.git')}\n`);
  assert.equal(f.prepare().code, 'ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE');
  const g = repositoryFixture(t); const other = forgedRepository(g); const forgedHead = commit(other.forged, 'forged head');
  const env = { GIT_DIR: join(other.forged, '.git'), GIT_COMMON_DIR: join(other.forged, '.git'), GIT_WORK_TREE: other.forged, GIT_CONFIG_PARAMETERS: "'core.worktree=/'" };
  assert.equal(g.prepare(forgedHead, { env }).code, 'ORCH_M1C4_OPTIONS'); assert.equal(g.prepare(g.baseSha, { env }).code, 'OK');
});

securityTest({
  id: 'P4-01', finding: 'P4', cls: 'A', title: 'tampered or symlinked transitive modules never execute',
  original: 'attack: import-time side effect prepended to src/dag.mjs (reached only transitively), or the module replaced by a symlink',
  expected: 'SOURCE_HASH_MISMATCH before any project import; the side-effect marker is never written',
  boundary: P4, environment: ENV_A,
}, t => {
  const base = tempRoot(t); const source = sourceRoot(join(base, 'orchestor'), base); const anchor = source.anchor();
  const marker = join(base, 'marker'); const target = join(source.root, 'src/dag.mjs'); const original = readFileSync(target, 'utf8');
  writeFileSync(target, sideEffect(marker, original));
  assert.equal(bootstrap(source.root, anchor, ['--prepare-authorization']).code, 'ORCH_M1C4_SOURCE_HASH_MISMATCH'); assert.equal(existsSync(marker), false);
  writeFileSync(join(base, 'dag.mjs'), original); unlinkSync(target); symlinkSync(join(base, 'dag.mjs'), target);
  assert.equal(bootstrap(source.root, anchor, ['--prepare-authorization']).code, 'ORCH_M1C4_SOURCE_HASH_MISMATCH');
});

securityTest({
  id: 'P4-02', finding: 'P4', cls: 'A', title: 'a symlinked source directory cannot redirect imports to unverified siblings',
  original: 'reproduced: src/ -> attacker/src (identical bytes, so every hash passed); Node imported from the real path and ../infra/lima resolved to attacker/infra/lima, executing an unhashed runner-transport.mjs',
  expected: 'the bootstrap refuses symlinked components (SOURCE_HASH_MISMATCH); no attacker module runs',
  boundary: P4, environment: ENV_A,
}, t => {
  const base = tempRoot(t); const source = sourceRoot(join(base, 'orchestor'), base); const anchor = source.anchor(); const attacker = join(base, 'attacker'); mkdirSync(attacker);
  renameSync(join(source.root, 'src'), join(attacker, 'src')); symlinkSync(join(attacker, 'src'), join(source.root, 'src')); cpSync(join(source.root, 'infra'), join(attacker, 'infra'), { recursive: true });
  const marker = join(base, 'marker'); const target = join(attacker, 'infra/lima/runner-transport.mjs'); writeFileSync(target, sideEffect(marker, readFileSync(target, 'utf8')));
  assert.equal(bootstrap(source.root, anchor, ['--prepare-authorization']).code, 'ORCH_M1C4_SOURCE_HASH_MISMATCH'); assert.equal(existsSync(marker), false);
});

securityTest({
  id: 'P4-03', finding: 'P4', cls: 'A', title: 'a module outside the anchored file set cannot be imported',
  original: 'reproduced: a listed module importing an unlisted src/extra.mjs passed verification and extra.mjs ran with its side effect',
  expected: 'the import fails UNVERIFIED_MODULE and the unlisted module is never evaluated',
  boundary: P4, environment: ENV_A,
}, t => {
  const base = tempRoot(t); const source = sourceRoot(join(base, 'orchestor'), base); const marker = join(base, 'marker');
  writeFileSync(join(source.root, 'src/extra.mjs'), sideEffect(marker, 'export {};\n')); const target = join(source.root, 'src/dag.mjs');
  writeFileSync(target, `import './extra.mjs';\n${readFileSync(target, 'utf8')}`); rehash(source.root, 'src/dag.mjs');
  assert.equal(bootstrap(source.root, source.anchor(), ['--prepare-authorization']).code, 'ORCH_M1C4_UNVERIFIED_MODULE'); assert.equal(existsSync(marker), false);
});

securityTest({
  id: 'P4-04', finding: 'P4', cls: 'A', title: 'a concurrent writer cannot swap a module between hashing and import',
  original: 'reproduced: a writer atomically alternating src/dag.mjs between verified and side-effect bytes got the side effect executed after the hash check passed in 15/60 runs',
  expected: 'the bootstrap executes the exact bytes it hashed; across 30 raced runs the side effect never executes',
  boundary: P4, environment: `${ENV_A}; one racing child process per run doing link+rename swaps`,
}, async t => {
  for (let run = 0; run < 30; run++) {
    const base = tempRoot(t); const source = sourceRoot(join(base, 'orchestor'), base); const anchor = source.anchor(); const marker = join(base, 'marker'); const target = join(source.root, 'src/dag.mjs');
    const good = join(base, 'good.mjs'); const bad = join(base, 'bad.mjs'); writeFileSync(good, readFileSync(target)); writeFileSync(bad, sideEffect(marker, readFileSync(target, 'utf8')));
    const racer = spawn(process.execPath, ['-e', "const fs=require('fs');const [t,g,b]=process.argv.slice(1);for(;;)for(const s of [g,b]){try{fs.unlinkSync(t+'.n')}catch{}fs.linkSync(s,t+'.n');fs.renameSync(t+'.n',t)}", target, good, bad], { stdio: 'ignore' });
    await new Promise(done => setTimeout(done, 30));
    try { bootstrap(source.root, anchor, ['--prepare-authorization']); } finally { racer.kill('SIGKILL'); await new Promise(done => racer.exitCode !== null || racer.signalCode !== null ? done() : racer.once('exit', done)); }
    assert.equal(existsSync(marker), false, `side effect executed on run ${run}`);
  }
});
