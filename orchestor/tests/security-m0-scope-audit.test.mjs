// M0-S1 regression tests for audit finding F5 (scope audits miss ignored and unsafe changes) and the
// F2 nested-git vector. Class A: "provider" writes are plain files created by the test; nothing they
// contain is executed. The original production behaviour is recorded as a diagnostic, never asserted.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { chmodSync, linkSync, lstatSync, mkdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { createSafeGit, worktreeIdentity } from '../src/safe-git.mjs';
import { assertScopeClean, auditWorktreeScope, scopeAllows } from '../src/scope-audit.mjs';
import { validateProposal } from '../src/providers.mjs';
import { codeOf, fixtureGit, gitFixture, securityTest } from './security-helpers.mjs';

const ENV_A = 'node --test, macOS, Apple Git 2.39; disposable fixture repo + linked worktree under TMPDIR; provider writes simulated by the test as inert files';
const BOUNDARY = "task write_scope (plan ownership contract) -> rest of the provider worktree, later executed by verification and integrated";
const SCOPE = ['src/one/**'];
const setup = (t, options) => { const f = gitFixture(t, options); return { ...f, git: createSafeGit(worktreeIdentity({ repo: f.repo, worktree: f.worktree, name: f.name })) }; };
const audit = (f, extra = {}) => auditWorktreeScope({ git: f.git, baseSha: f.baseSha, writeScope: SCOPE, ...extra });
const codes = report => report.violations.map(value => `${value.code}:${value.path}`);
const sha = value => createHash('sha256').update(value).digest('hex');
function original(t, f, files) {
  // Production validateProposal (now scope-audit backed, M0-S3A) on the same worktree, for the evidence record only.
  const task = { id: 'task-one', write_scope: SCOPE, provider: { name: 'codex', model: 'm', budget: { output_bytes: 65_536 } } };
  const proposal = { schema: 'orchestor.proposal/v1', plan_sha: 'p'.repeat(64), task_id: task.id, attempt_id: 'att-1', provider: 'codex', model: 'm', base_sha: f.baseSha, files: files.map(([path, text]) => ({ path, sha256: sha(text) })), execution_receipt: {} };
  let verdict; try { validateProposal({ proposalText: JSON.stringify(proposal), planSha: proposal.plan_sha, task, attemptId: 'att-1', baseSha: f.baseSha, git: f.git }); verdict = 'ACCEPTED'; } catch (error) { verdict = error.message; }
  t.diagnostic(`current production validateProposal on this worktree: ${verdict}`); return verdict;
}

securityTest({
  id: 'SC-01', finding: 'F5', cls: 'A', title: 'an ignored write outside write_scope is detected and rejected',
  original: 'audit F5: provider wrote src/one/ok.txt + node_modules/.bin/planted (gitignored); coordinator verified:true and validateProposal ACCEPTED',
  expected: 'inventory lists node_modules/.bin/planted with ignored:true and the report has OUT_OF_SCOPE for it; ok:false',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  writeFileSync(join(f.worktree, 'src', 'one', 'ok.txt'), 'ok\n'); mkdirSync(join(f.worktree, 'node_modules', '.bin'), { recursive: true }); writeFileSync(join(f.worktree, 'node_modules', '.bin', 'planted'), 'planted\n');
  original(t, f, [['src/one/ok.txt', 'ok\n']]);
  const report = audit(f);
  assert.equal(report.ok, false); assert.deepEqual(codes(report), ['OUT_OF_SCOPE:node_modules/.bin/planted']);
  const planted = report.changes.find(value => value.path === 'node_modules/.bin/planted'); assert.equal(planted.ignored, true); assert.equal(planted.in_scope, false);
  assert.equal(codeOf(() => assertScopeClean(report)), 'ORCH_M0S_SCOPE_VIOLATION');
});

securityTest({
  id: 'SC-02', finding: 'F5', cls: 'A', title: 'tracked modifications and untracked files are inventoried and scope-checked',
  original: 'coordinator `changed()` and validateProposal relied on git diff/ls-files --exclude-standard only',
  expected: 'in-scope modify/add are listed with sha256 and ok:true; an out-of-scope tracked modification is OUT_OF_SCOPE',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  writeFileSync(join(f.worktree, 'src', 'one', 'keep.txt'), 'changed\n'); writeFileSync(join(f.worktree, 'src', 'one', 'new.txt'), 'new\n');
  const clean = audit(f); assert.equal(clean.ok, true); assertScopeClean(clean);
  assert.deepEqual(clean.changes.map(value => [value.path, value.change, value.ignored, value.in_scope]), [['src/one/keep.txt', 'modified', false, true], ['src/one/new.txt', 'added', false, true]]);
  assert.equal(clean.changes[1].sha256, sha('new\n')); assert.equal(clean.proves_isolation, false);
  writeFileSync(join(f.worktree, 'README.md'), 'tampered\n');
  assert.deepEqual(codes(audit(f)), ['OUT_OF_SCOPE:README.md']);
});

securityTest({
  id: 'SC-03', finding: 'F5', cls: 'A', title: 'index tricks (assume-unchanged, skip-worktree) cannot hide changes',
  original: 'production inventories use the provider-writable index: `git diff <base>` skips assume-unchanged/skip-worktree paths',
  expected: 'the audit compares the filesystem with the base tree, so hidden modifications are still OUT_OF_SCOPE',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  fixtureGit(f.worktree, ['update-index', '--assume-unchanged', 'README.md']); fixtureGit(f.worktree, ['update-index', '--skip-worktree', '.orchestor-disposable']);
  writeFileSync(join(f.worktree, 'README.md'), 'hidden change\n'); writeFileSync(join(f.worktree, '.orchestor-disposable'), 'hidden\n');
  const productionView = fixtureGit(f.worktree, ['diff', '--name-only', f.baseSha, '--']).trim();
  t.diagnostic(`original production inventory (git diff --name-only base): ${JSON.stringify(productionView)}`);
  assert.deepEqual(codes(audit(f)), ['OUT_OF_SCOPE:.orchestor-disposable', 'OUT_OF_SCOPE:README.md']);
});

securityTest({
  id: 'SC-04', finding: 'F5', cls: 'A', title: 'a provider-edited .gitignore cannot hide out-of-scope files',
  original: 'ls-files --others --exclude-standard honours the worktree .gitignore, which the provider controls',
  expected: 'ignore rules only label entries; the hidden file and the .gitignore edit are both OUT_OF_SCOPE',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  writeFileSync(join(f.worktree, '.gitignore'), 'node_modules/\n*.log\nsecret-tool\n'); writeFileSync(join(f.worktree, 'secret-tool'), '#!/bin/sh\n');
  const report = audit(f); assert.deepEqual(codes(report), ['OUT_OF_SCOPE:.gitignore', 'OUT_OF_SCOPE:secret-tool']);
  assert.equal(report.changes.find(value => value.path === 'secret-tool').ignored, true);
});

securityTest({
  id: 'SC-05', finding: 'F5', cls: 'A', title: 'unexpected symlinks are rejected even inside write_scope; unchanged base symlinks are not',
  original: 'audit F5: the coordinator performs none of validateProposal\'s symlink or file-type checks',
  expected: 'src/one/link -> /etc/hosts and a directory replaced by a symlink are UNEXPECTED_SYMLINK; the committed docs/readme-link is not reported',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  symlinkSync('/etc/hosts', join(f.worktree, 'src', 'one', 'link'));
  const report = audit(f); assert.deepEqual(codes(report), ['UNEXPECTED_SYMLINK:src/one/link']); assert.ok(!report.changes.some(value => value.path === 'docs/readme-link'));
  const g = setup(t); rmSync(join(g.worktree, 'src', 'one'), { recursive: true }); symlinkSync('/tmp', join(g.worktree, 'src', 'one'));
  const swapped = audit(g); assert.ok(codes(swapped).includes('UNEXPECTED_SYMLINK:src/one')); assert.ok(codes(swapped).includes('DELETION_NOT_ALLOWED:src/one/keep.txt'));
});

securityTest({
  id: 'SC-06', finding: 'F5', cls: 'A', title: 'unsafe file types are rejected: FIFO, hard link, setuid/setgid bits',
  original: 'coordinator accepts any changed path; validateProposal checks type only for listed files',
  expected: 'FIFO -> UNSAFE_FILE_TYPE(special_file); hard link -> hard_link; setuid -> special_mode_bits; plain exec bit change is mode_changed (allowed in scope)',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  execFileSync('/usr/bin/mkfifo', [join(f.worktree, 'src', 'one', 'pipe')]);
  writeFileSync(join(f.root, 'outside.txt'), 'outside\n'); linkSync(join(f.root, 'outside.txt'), join(f.worktree, 'src', 'one', 'hard.txt'));
  // The verified sandbox refuses setuid/setgid (file-write-setugid); the sticky bit exercises the same special-bit check.
  const special = join(f.worktree, 'src', 'one', 'suid'); writeFileSync(special, 'x'); try { chmodSync(special, 0o4755); } catch (error) { t.diagnostic(`setuid chmod refused: ${error.code}`); }
  if (!(lstatSync(special).mode & 0o4000)) { t.diagnostic('setuid bit not settable here; using sticky bit'); chmodSync(special, 0o1755); }
  chmodSync(join(f.worktree, 'src', 'one', 'keep.txt'), 0o755);
  const report = audit(f);
  assert.deepEqual(report.violations.map(value => `${value.path}:${value.detail}`).sort(), ['src/one/hard.txt:hard_link', 'src/one/pipe:special_file', 'src/one/suid:special_mode_bits']);
  assert.equal(report.changes.find(value => value.path === 'src/one/keep.txt').change, 'mode_changed');
});

securityTest({
  id: 'SC-07', finding: 'F2', cls: 'A', title: 'a nested git directory inside write_scope is rejected',
  original: 'audit F2: provider created src/one/alt/.git (in scope) as the target for a rewritten gitlink; nothing flagged it',
  expected: 'every path component named .git below the root is NESTED_GIT_METADATA, regardless of scope',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  mkdirSync(join(f.worktree, 'src', 'one', 'alt', '.git'), { recursive: true }); writeFileSync(join(f.worktree, 'src', 'one', 'alt', '.git', 'config'), '[core]\n');
  mkdirSync(join(f.worktree, 'src', 'one', 'b')); writeFileSync(join(f.worktree, 'src', 'one', 'b', '.GIT'), 'gitdir: /x\n');
  assert.deepEqual(codes(audit(f)), ['NESTED_GIT_METADATA:src/one/alt/.git', 'NESTED_GIT_METADATA:src/one/alt/.git/config', 'NESTED_GIT_METADATA:src/one/b/.GIT']);
});

securityTest({
  id: 'SC-08', finding: 'F5', cls: 'A', title: 'deletions, sensitive names and protected paths are violations',
  original: 'production scope checks cover only additions and modifications listed by git',
  expected: 'deleting a base file -> DELETION_NOT_ALLOWED (+OUT_OF_SCOPE when outside); src/one/.env -> SENSITIVE_PATH; new AGENTS.md -> PROTECTED_PATH',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  unlinkSync(join(f.worktree, 'README.md')); writeFileSync(join(f.worktree, 'src', 'one', '.env'), 'X=1\n'); writeFileSync(join(f.worktree, 'AGENTS.md'), 'override\n');
  assert.deepEqual(codes(audit(f)), ['PROTECTED_PATH:AGENTS.md', 'SENSITIVE_PATH:src/one/.env', 'OUT_OF_SCOPE:AGENTS.md', 'OUT_OF_SCOPE:README.md', 'DELETION_NOT_ALLOWED:README.md']);
  const g = setup(t); unlinkSync(join(g.worktree, 'src', 'one', 'keep.txt'));
  assert.equal(audit(g, { allowDeletions: true }).ok, true);
});

securityTest({
  id: 'SC-09', finding: 'F5', cls: 'A', title: 'unverifiable states fail closed (throw) instead of reporting clean',
  original: 'production audits return a verdict even when the inventory is incomplete',
  expected: 'entry/size limits, a bad base sha, invalid scope rules and a tampered gitlink throw; no report is produced',
  boundary: BOUNDARY, environment: ENV_A,
}, t => {
  const f = setup(t);
  for (let n = 0; n < 5; n += 1) writeFileSync(join(f.worktree, 'src', 'one', `f${n}.txt`), 'x');
  assert.equal(codeOf(() => audit(f, { limits: { maxEntries: 4 } })), 'ORCH_M0S_SCOPE_UNVERIFIABLE');
  writeFileSync(join(f.worktree, 'src', 'one', 'big.bin'), Buffer.alloc(2048));
  assert.equal(codeOf(() => audit(f, { limits: { maxFileBytes: 1024 } })), 'ORCH_M0S_SCOPE_UNVERIFIABLE');
  assert.equal(codeOf(() => auditWorktreeScope({ git: f.git, baseSha: 'z'.repeat(40), writeScope: SCOPE })), 'ORCH_M0S_SCOPE_BASE');
  assert.equal(codeOf(() => auditWorktreeScope({ git: f.git, baseSha: '0'.repeat(40), writeScope: SCOPE })), 'ORCH_M0S_GIT_FAILED');
  for (const rule of [['../x/**'], ['/abs'], ['src/*.txt'], [], ['src//x']]) assert.equal(codeOf(() => audit(f, { writeScope: rule })), 'ORCH_M0S_SCOPE_RULES', JSON.stringify(rule));
  writeFileSync(join(f.worktree, '.git'), `gitdir: ${join(f.worktree, 'src', 'one')}\n`);
  assert.equal(codeOf(() => audit(f)), 'ORCH_M0S_GITLINK_TAMPERED');
});

securityTest({
  id: 'SC-10', finding: 'F5', cls: 'A', title: 'one scope rule set, matching the engine semantics',
  original: 'audit F5: coordinator inScope and providers.mjs scopeAllows disagree on the bare-directory case',
  expected: '`dir/**` covers `dir` and descendants only (not `dir2/...`); exact rules match exactly',
  boundary: 'plan write_scope semantics', environment: 'pure function; no filesystem',
}, () => {
  assert.equal(scopeAllows(['src/one/**'], 'src/one'), true); assert.equal(scopeAllows(['src/one/**'], 'src/one/a/b'), true);
  assert.equal(scopeAllows(['src/one/**'], 'src/one2/x'), false); assert.equal(scopeAllows(['src/one/**'], 'src'), false);
  assert.equal(scopeAllows(['README.md'], 'README.md'), true); assert.equal(scopeAllows(['README.md'], 'README.md.bak'), false);
});
