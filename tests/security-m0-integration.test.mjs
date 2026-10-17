// M0-S3A regression tests: safe-git (F2) and scope-audit (F5) wired into the production engine path
// (provisionWorktree -> invokeAuthorized / validateProposal / auditProposal / integrateProposal).
// Class A: every "provider" write and every Git config/hook is authored by the test and benign (a hook that
// only exits 1, a diff driver that is /usr/bin/false). Class B tests carry attacker-shaped payloads
// (fsmonitor commands that write a marker) and run only under a verified sandbox; otherwise NOT_EXECUTED.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { appendFileSync, chmodSync, existsSync, linkSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { receiptHash } from '../src/contracts.mjs';
import { approve, createPlan, next } from '../src/executor.mjs';
import { headSha, pinnedRepositoryIdentity, pinnedWorktreeIdentity } from '../src/git-worktrees.mjs';
import { auditProposal, integrateProposal, invokeAuthorized } from '../src/provider-bridge.mjs';
import { validateProposal } from '../src/providers.mjs';
import { createSafeGit, restoreWorktreeIdentity, serializeIdentity, verifyIdentity } from '../src/safe-git.mjs';
import { StateStore } from '../src/state-store.mjs';
import { fixture } from './helpers.mjs';
import { codeOf, fixtureGit, securityTest } from './security-helpers.mjs';

const ENV_A = 'node --test, macOS, Apple Git 2.39; disposable engine fixture (createPlan/approve/next) under TMPDIR; provider writes simulated by the test as inert files';
const F2 = 'provider-writable worktree and shared .git metadata -> unsandboxed orchestrator git (audit, integration)';
const F5 = 'task write_scope (plan ownership contract) -> rest of the provider worktree, later verified and integrated';
const sha = value => createHash('sha256').update(value).digest('hex');
const RESULT = 'src/first/result.txt';
const SRC_DIR = join(dirname(dirname(fileURLToPath(import.meta.url))), 'src');

/** Engine fixture with the first task provisioned. `prepare(f)` runs before createPlan (operator-owned repo state). */
function engine(t, { prepare } = {}) {
  const f = fixture(t); prepare?.(f);
  const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot });
  approve({ stateFile: f.stateFile, planHash: created.plan_hash, baseSha: created.base_sha, token: 'I_APPROVE_ORCHESTOR_PLAN' });
  const scheduled = next({ stateFile: f.stateFile }); const store = new StateStore(f.stateFile); t.after(() => { try { store.close(); } catch {} });
  return { f, created, scheduled, store, task: f.plan.tasks[0], worktree: scheduled.worktree.path, gitDir: join(f.repo, '.git', 'worktrees', f.plan.tasks[0].id) };
}
const commitInRepo = (f, files) => { for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(f.repo, path)), { recursive: true }); writeFileSync(join(f.repo, path), text); } fixtureGit(f.repo, ['add', '.']); fixtureGit(f.repo, ['commit', '-qm', 'operator setup']); };
const write = (e, path, text) => { mkdirSync(dirname(join(e.worktree, path)), { recursive: true }); writeFileSync(join(e.worktree, path), text); };
function proposal(e, attemptId, files) { return { schema: 'orchestor.proposal/v1', plan_sha: e.created.plan_hash, task_id: e.task.id, attempt_id: attemptId, provider: e.task.provider.name, model: e.task.provider.model, base_sha: e.created.base_sha, files: Object.entries(files).map(([path, text]) => ({ path, sha256: sha(text) })), execution_receipt: { synthetic: true } }; }
const AUDIT = (e, attemptId) => ({ schema: 'orchestor.audit/v1', task_id: e.task.id, attempt_id: attemptId, plan_sha: e.created.plan_hash, base_sha: e.created.base_sha, status: 'APPROVED', checks: [] });
function proposed(e, attemptId, files) { const value = proposal(e, attemptId, files); e.store.authorizeProvider(e.task.id, attemptId, {}); e.store.saveProposal(e.task.id, attemptId, value); return value; }
function approved(e, attemptId, files) {
  const value = proposed(e, attemptId, files); e.store.saveAudit(e.task.id, attemptId, AUDIT(e, attemptId));
  e.store.approveTask(e.task.id, attemptId, { token: 'I_APPROVE_ORCHESTOR_PROPOSAL', plan_sha: e.created.plan_hash, task_id: e.task.id, attempt_id: attemptId, proposal_sha: receiptHash(value), audit_sha: receiptHash(AUDIT(e, attemptId)), base_sha: e.created.base_sha });
  return value;
}
const validate = (e, value) => () => validateProposal({ proposalText: JSON.stringify(value), planSha: e.created.plan_hash, task: e.task, attemptId: value.attempt_id, baseSha: e.created.base_sha, git: createSafeGit(pinnedWorktreeIdentity(e.store, e.task.id)) });
const violations = fn => { try { fn(); } catch (error) { return (Array.isArray(error.detail) ? error.detail : []).map(value => `${value.code}:${value.path}`); } return []; };
const kinds = e => e.store.receipts().map(receipt => receipt.kind);
const rejectsWith = async (promise, code) => { let message = 'NO_ERROR'; try { await promise; } catch (error) { message = error.message; } assert.equal(message, code); };

securityTest({
  id: 'SI-01', finding: 'F2', cls: 'A', title: 'provisioning pins the worktree identity in the engine receipt before any provider runs',
  original: 'no identity existed; every later git call ran `git -C <worktree>` and discovered the repository from the provider-writable gitlink',
  expected: 'next() returns git_identity; the EXECUTION_AWAITING_INFERENCE_APPROVAL receipt carries it; re-loading reproduces the capture exactly, verifies, and persists no file contents',
  boundary: F2, environment: ENV_A,
}, t => {
  const e = engine(t); const record = e.scheduled.worktree.git_identity;
  assert.equal(record.kind, 'worktree'); assert.equal(record.workTree, e.worktree); assert.equal(record.gitDir, e.gitDir);
  assert.ok(!JSON.stringify(record).includes('"text"'));
  const receipt = e.store.receipts().find(value => value.kind === 'EXECUTION_AWAITING_INFERENCE_APPROVAL'); assert.deepEqual(receipt.payload.worktree.git_identity, record);
  const restored = pinnedWorktreeIdentity(e.store, e.task.id); assert.deepEqual(serializeIdentity(restored), record); assert.equal(verifyIdentity(restored), true);
  assert.equal(pinnedRepositoryIdentity(e.store).workTree, e.f.repo); assert.equal(headSha(pinnedRepositoryIdentity(e.store)), e.created.base_sha);
  assert.equal(e.store.verifyIntegrity(), true);
});

securityTest({
  id: 'SI-02', finding: 'F2', cls: 'A', title: 'a gitlink rewritten after provisioning blocks invoke, validate, audit and integrate before any git runs',
  original: 'audit F2: host `git -C <wt>` followed a rewritten worktree/.git (fsmonitor executed in the orchestrator)',
  expected: 'ORCH_M0S_GITLINK_TAMPERED from every engine entry point; no PROVIDER_AUTHORIZED / AUDIT_COMPLETED / INTEGRATION_STARTED receipt; repo HEAD unchanged',
  boundary: F2, environment: `${ENV_A}; the gitlink is redirected to a non-existent path (no attacker git dir exists)`,
}, async t => {
  const tamper = e => writeFileSync(join(e.worktree, '.git'), `gitdir: ${join(e.worktree, 'src', 'first', 'alt', '.git')}\n`);
  const fresh = engine(t); tamper(fresh); const before = kinds(fresh);
  const authorization = { token: 'I_AUTHORIZE_ORCHESTOR_INFERENCE', plan_hash: fresh.created.plan_hash, base_sha: fresh.created.base_sha, provider: fresh.task.provider.name, model: fresh.task.provider.model, budget: fresh.task.provider.budget };
  await rejectsWith(invokeAuthorized({ store: fresh.store, taskId: fresh.task.id, attemptId: 'attempt-tamper', executable: process.execPath, prompt: '{}', authorization }), 'ORCH_M0S_GITLINK_TAMPERED');
  assert.deepEqual(kinds(fresh), before);

  const e = engine(t); write(e, RESULT, 'ok\n'); const value = proposed(e, 'attempt-audit', { [RESULT]: 'ok\n' }); tamper(e);
  assert.equal(codeOf(validate(e, value)), 'ORCH_M0S_GITLINK_TAMPERED');
  await rejectsWith(auditProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-audit' }), 'ORCH_M0S_GITLINK_TAMPERED');
  assert.ok(!kinds(e).includes('AUDIT_COMPLETED'));

  const g = engine(t); write(g, RESULT, 'ok\n'); approved(g, 'attempt-integrate', { [RESULT]: 'ok\n' }); tamper(g);
  assert.equal(codeOf(() => integrateProposal({ store: g.store, taskId: g.task.id, attemptId: 'attempt-integrate' })), 'ORCH_M0S_GITLINK_TAMPERED');
  assert.ok(!kinds(g).includes('INTEGRATION_STARTED')); assert.equal(g.store.snapshot().tasks[g.task.id].status, 'APPROVED');
  assert.equal(fixtureGit(g.f.repo, ['rev-parse', 'HEAD']).trim(), g.created.base_sha);
});

securityTest({
  id: 'SI-03', finding: 'F2', cls: 'A', title: 'shared Git metadata changed after provisioning is rejected and never re-pinned',
  original: 'no metadata pin; a later provisioning or integration would silently run under modified repository config',
  expected: 'config / config.worktree / info/attributes changes -> ORCH_M0S_GIT_METADATA_TAMPERED from audit, integrate, next() and verify; the second task is not provisioned under tampered config',
  boundary: F2, environment: `${ENV_A}; tampering = appending an inert [orchestor] section or creating empty metadata files`,
}, async t => {
  const e = engine(t); write(e, RESULT, 'ok\n'); proposed(e, 'attempt-cfg', { [RESULT]: 'ok\n' });
  appendFileSync(join(e.f.repo, '.git', 'config'), '[orchestor]\n\tprobe = s3a\n');
  await rejectsWith(auditProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-cfg' }), 'ORCH_M0S_GIT_METADATA_TAMPERED');
  assert.equal(codeOf(() => next({ stateFile: e.f.stateFile })), 'ORCH_M0S_GIT_METADATA_TAMPERED');

  const w = engine(t); writeFileSync(join(w.gitDir, 'config.worktree'), '');
  assert.equal(codeOf(() => verifyIdentity(pinnedWorktreeIdentity(w.store, w.task.id))), 'ORCH_M0S_GIT_METADATA_TAMPERED');
  const a = engine(t); mkdirSync(join(a.f.repo, '.git', 'info'), { recursive: true }); writeFileSync(join(a.f.repo, '.git', 'info', 'attributes'), '');
  assert.equal(codeOf(() => headSha(pinnedRepositoryIdentity(a.store))), 'ORCH_M0S_GIT_METADATA_TAMPERED');

  // Laundering attempt: integrate task 1, tamper, then ask the engine to provision task 2 (which would re-capture).
  const l = engine(t); write(l, RESULT, 'ok\n'); approved(l, 'attempt-chain', { [RESULT]: 'ok\n' }); integrateProposal({ store: l.store, taskId: l.task.id, attemptId: 'attempt-chain' });
  appendFileSync(join(l.f.repo, '.git', 'config'), '[orchestor]\n\tprobe = s3a\n');
  assert.equal(codeOf(() => next({ stateFile: l.f.stateFile })), 'ORCH_M0S_GIT_METADATA_TAMPERED');
  assert.equal(existsSync(join(l.f.worktreeRoot, 'second-task')), false); assert.equal(l.store.snapshot().tasks['second-task'].status, 'PENDING');
});

securityTest({
  id: 'SI-04', finding: 'F2', cls: 'A', title: 'repository hooks, diff drivers, user identity and process environment are not inherited by engine git',
  original: 'execFileSync("git", ["-C", ...]) inherited process.env (GIT_DIR, GIT_INDEX_FILE, ...), global/repo hooksPath, diff.external and the user identity',
  expected: 'with a failing pre-commit hook (via core.hooksPath and .git/hooks), diff.external=/usr/bin/false and hostile GIT_* env vars, integration still commits exactly the audited file as ORCHESTOR',
  boundary: F2, environment: `${ENV_A}; hooks only "exit 1"; diff.external is /usr/bin/false; nothing writes outside the fixture`,
}, t => {
  const hook = '#!/bin/sh\nexit 1\n';
  const e = engine(t, { prepare: f => {
    const hooks = join(f.root, 'operator-hooks'); mkdirSync(hooks); for (const name of ['pre-commit', 'commit-msg', 'post-checkout']) { writeFileSync(join(hooks, name), hook); chmodSync(join(hooks, name), 0o755); writeFileSync(join(f.repo, '.git', 'hooks', name), hook); chmodSync(join(f.repo, '.git', 'hooks', name), 0o755); }
    fixtureGit(f.repo, ['config', 'core.hooksPath', hooks]); fixtureGit(f.repo, ['config', 'diff.external', '/usr/bin/false']);
  } });
  write(e, RESULT, 'integrated\n'); approved(e, 'attempt-env', { [RESULT]: 'integrated\n' });
  const hostile = { GIT_DIR: join(e.f.root, 'nowhere'), GIT_WORK_TREE: join(e.f.root, 'nowhere'), GIT_INDEX_FILE: join(e.f.root, 'nowhere', 'index'), GIT_CONFIG_PARAMETERS: "'user.name=Inherited'" };
  const saved = Object.fromEntries(Object.keys(hostile).map(key => [key, process.env[key]]));
  Object.assign(process.env, hostile);
  let receipt; try { receipt = integrateProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-env' }); }
  finally { for (const [key, value] of Object.entries(saved)) { if (value === undefined) delete process.env[key]; else process.env[key] = value; } }
  assert.equal(e.store.snapshot().tasks[e.task.id].status, 'APPLIED');
  assert.equal(fixtureGit(e.f.repo, ['log', '-1', '--format=%an <%ae>']).trim(), 'ORCHESTOR <orchestor@localhost.invalid>');
  assert.equal(fixtureGit(e.f.repo, ['show', '--name-only', '--format=', receipt.payload.commit_sha]).trim(), RESULT);
  assert.equal(readFileSync(join(e.f.repo, RESULT), 'utf8'), 'integrated\n'); assert.equal(existsSync(join(e.f.root, 'nowhere')), false);
});

securityTest({
  id: 'SI-05', finding: 'F5', cls: 'A', title: 'ignored writes are inventoried by validate, audit and integrate',
  original: 'audit F5 / SC-01: validateProposal ACCEPTED with an ignored out-of-scope node_modules/.bin/planted',
  expected: 'out-of-scope ignored file -> PROPOSAL_FILES (OUT_OF_SCOPE) at validate and audit; a late write after approval blocks integration with HEAD unchanged; an in-scope ignored file must be listed',
  boundary: F5, environment: `${ENV_A}; base commits .gitignore with node_modules/ and *.log`,
}, async t => {
  const prepare = f => commitInRepo(f, { '.gitignore': 'node_modules/\n*.log\n' });
  const e = engine(t, { prepare }); write(e, RESULT, 'ok\n'); write(e, 'node_modules/.bin/planted', 'planted\n');
  const value = proposed(e, 'attempt-ignored', { [RESULT]: 'ok\n' });
  assert.equal(codeOf(validate(e, value)), 'ORCH_M05B2_PROPOSAL_FILES'); assert.deepEqual(violations(validate(e, value)), ['OUT_OF_SCOPE:node_modules/.bin/planted']);
  await rejectsWith(auditProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-ignored' }), 'ORCH_M05B2_PROPOSAL_FILES');
  assert.ok(!kinds(e).includes('AUDIT_COMPLETED'));

  const late = engine(t, { prepare }); write(late, RESULT, 'ok\n'); approved(late, 'attempt-late', { [RESULT]: 'ok\n' }); write(late, 'node_modules/.bin/planted', 'planted\n');
  assert.equal(codeOf(() => integrateProposal({ store: late.store, taskId: late.task.id, attemptId: 'attempt-late' })), 'ORCH_M05B2_PROPOSAL_FILES');
  assert.equal(fixtureGit(late.f.repo, ['rev-parse', 'HEAD']).trim(), late.created.base_sha); assert.equal(late.store.snapshot().tasks[late.task.id].status, 'APPROVED');

  const inScope = engine(t, { prepare }); write(inScope, RESULT, 'ok\n'); write(inScope, 'src/first/debug.log', 'log\n');
  assert.equal(codeOf(validate(inScope, proposal(inScope, 'attempt-x', { [RESULT]: 'ok\n' }))), 'ORCH_M05B2_PROPOSAL_FILES');
  assert.equal(codeOf(validate(inScope, proposal(inScope, 'attempt-y', { [RESULT]: 'ok\n', 'src/first/debug.log': 'log\n' }))), 'NO_ERROR');
});

securityTest({
  id: 'SI-06', finding: 'F5', cls: 'A', title: 'index flags cannot hide tracked changes from validation or from the integrated patch',
  original: 'SC-03: assume-unchanged / skip-worktree edits were invisible to `git diff --name-only <base>`',
  expected: 'hidden out-of-scope edits -> PROPOSAL_FILES; a listed in-scope edit hidden from `git diff` makes the patch path set differ -> INTEGRATION_SCOPE before INTEGRATION_STARTED',
  boundary: F5, environment: `${ENV_A}; index flags set with fixture git inside the task worktree`,
}, t => {
  const e = engine(t); write(e, RESULT, 'ok\n');
  writeFileSync(join(e.worktree, 'README.md'), 'hidden\n'); fixtureGit(e.worktree, ['update-index', '--assume-unchanged', 'README.md']);
  writeFileSync(join(e.worktree, '.orchestor-disposable'), 'hidden\n'); fixtureGit(e.worktree, ['update-index', '--skip-worktree', '.orchestor-disposable']);
  const value = proposal(e, 'attempt-index', { [RESULT]: 'ok\n' });
  assert.deepEqual(violations(validate(e, value)), ['OUT_OF_SCOPE:.orchestor-disposable', 'OUT_OF_SCOPE:README.md']);

  const g = engine(t, { prepare: f => commitInRepo(f, { 'src/first/base.txt': 'base\n' }) });
  write(g, RESULT, 'ok\n'); write(g, 'src/first/base.txt', 'edited\n'); fixtureGit(g.worktree, ['update-index', '--assume-unchanged', 'src/first/base.txt']);
  const files = { [RESULT]: 'ok\n', 'src/first/base.txt': 'edited\n' }; approved(g, 'attempt-hidden', files);
  assert.equal(codeOf(validate(g, proposal(g, 'attempt-hidden', files))), 'NO_ERROR');
  assert.equal(codeOf(() => integrateProposal({ store: g.store, taskId: g.task.id, attemptId: 'attempt-hidden' })), 'ORCH_M05B2_INTEGRATION_SCOPE');
  assert.ok(!kinds(g).includes('INTEGRATION_STARTED')); assert.equal(fixtureGit(g.f.repo, ['rev-parse', 'HEAD']).trim(), g.created.base_sha);
});

securityTest({
  id: 'SI-07', finding: 'F5', cls: 'A', title: 'unsafe symlinks, nested git dirs, hard links, empty dirs, deletions and content swaps are rejected',
  original: 'validateProposal type-checked listed files only and trusted `git diff`/`ls-files` for everything else',
  expected: 'each unexpected filesystem change fails validateProposal with PROPOSAL_FILES (named violation) or PROPOSAL_CONTENT',
  boundary: F5, environment: `${ENV_A}; symlinks target /etc/hosts but are never followed; nested .git contains one inert file`,
}, t => {
  const e = engine(t); write(e, RESULT, 'ok\n'); const value = proposal(e, 'attempt-types', { [RESULT]: 'ok\n' });
  assert.equal(codeOf(validate(e, value)), 'NO_ERROR');
  const cases = [
    ['UNEXPECTED_SYMLINK:docs/link', () => { mkdirSync(join(e.worktree, 'docs')); symlinkSync('/etc/hosts', join(e.worktree, 'docs', 'link')); }, () => rmSync(join(e.worktree, 'docs'), { recursive: true })],
    ['NESTED_GIT_METADATA:src/first/sub/.git/HEAD', () => write(e, 'src/first/sub/.git/HEAD', 'ref: refs/heads/main\n'), () => rmSync(join(e.worktree, 'src', 'first', 'sub'), { recursive: true })],
    ['UNSAFE_FILE_TYPE:src/first/result.txt', () => linkSync(join(e.worktree, RESULT), join(e.f.root, 'outside-link')), () => unlinkSync(join(e.f.root, 'outside-link'))],
    ['DELETION_NOT_ALLOWED:README.md', () => unlinkSync(join(e.worktree, 'README.md')), () => writeFileSync(join(e.worktree, 'README.md'), 'fixture\n')],
  ];
  for (const [expected, apply, revert] of cases) { apply(); assert.ok(violations(validate(e, value)).includes(expected), expected); revert(); assert.equal(codeOf(validate(e, value)), 'NO_ERROR', `reverted ${expected}`); }
  mkdirSync(join(e.worktree, 'src', 'first', 'empty')); assert.equal(codeOf(validate(e, value)), 'ORCH_M05B2_PROPOSAL_FILES'); rmSync(join(e.worktree, 'src', 'first', 'empty'), { recursive: true });
  write(e, RESULT, 'swapped\n'); assert.equal(codeOf(validate(e, value)), 'ORCH_M05B2_PROPOSAL_CONTENT');
});

securityTest({
  id: 'SI-08', finding: 'F2', cls: 'A', title: 'pinned identity records fail closed and safe-git refuses repository mutations outside provisioning',
  original: 'n/a (new persistence path)',
  expected: 'missing pin -> GIT_IDENTITY_MISSING; any record that does not name exactly the provisioned paths -> GIT_IDENTITY; `worktree remove`, `worktree add` on a task identity and `remote add` -> GIT_ARGS',
  boundary: F2, environment: ENV_A,
}, t => {
  const e = engine(t); const record = e.scheduled.worktree.git_identity; const bind = { repo: e.f.repo, worktree: e.worktree, name: e.task.id };
  const fakeStore = { snapshot: () => e.store.snapshot(), receipts: () => e.store.receipts().map(value => value.kind === 'EXECUTION_AWAITING_INFERENCE_APPROVAL' ? { ...value, payload: { ...value.payload, worktree: { ...value.payload.worktree, git_identity: undefined } } } : value) };
  assert.equal(codeOf(() => pinnedWorktreeIdentity(fakeStore, e.task.id)), 'ORCH_M0S_GIT_IDENTITY_MISSING');
  assert.equal(codeOf(() => pinnedWorktreeIdentity(e.store, 'second-task')), 'ORCH_M0S_GIT_IDENTITY_MISSING');
  const variants = [{ ...record, workTree: e.f.repo }, { ...record, extra: 1 }, { ...record, protected: record.protected.slice(1) }, { ...record, protected: record.protected.map((value, index) => index === 4 ? { ...value, sha256: 'x' } : value) }, { ...record, protected: record.protected.map((value, index) => index === 3 ? { ...value, exists: true } : value) }];
  for (const variant of variants) assert.equal(codeOf(() => restoreWorktreeIdentity(variant, bind)), 'ORCH_M0S_GIT_IDENTITY');
  assert.equal(codeOf(() => restoreWorktreeIdentity(record, { ...bind, name: 'second-task' })), 'ORCH_M0S_GIT_IDENTITY');
  const worktreeGit = createSafeGit(restoreWorktreeIdentity(record, bind)); const repoGit = createSafeGit(pinnedRepositoryIdentity(e.store));
  assert.equal(codeOf(() => repoGit.argvFor(['worktree', 'remove', e.worktree])), 'ORCH_M0S_GIT_ARGS');
  assert.equal(codeOf(() => worktreeGit.argvFor(['worktree', 'add', join(e.f.root, 'x')])), 'ORCH_M0S_GIT_ARGS');
  assert.equal(codeOf(() => repoGit.argvFor(['remote', 'add', 'origin', 'https://example.invalid/x.git'])), 'ORCH_M0S_GIT_ARGS');
});

securityTest({
  id: 'SI-09', finding: 'F2', cls: 'A', title: 'static invariant: no engine or server git call bypasses safe-git (R-F2d)',
  original: 'audit F2: execFileSync("git", ["-C", <worktree>, ...]) in providers.mjs, provider-bridge.mjs and git-worktrees.mjs',
  expected: 'no execFileSync/execSync/spawnSync, "git" executable literal or "-C" argument in src/ or server/ outside src/safe-git.mjs',
  boundary: F2, environment: 'static scan of the source tree; no execution',
}, () => {
  const roots = [SRC_DIR, join(dirname(SRC_DIR), 'server')]; const offenders = [];
  for (const root of roots) for (const name of readdirSync(root).filter(value => value.endsWith('.mjs'))) {
    if (root === SRC_DIR && name === 'safe-git.mjs') continue;
    readFileSync(join(root, name), 'utf8').split('\n').forEach((line, index) => { if (/\b(?:execFileSync|execSync|spawnSync)\b|['"]git['"]|['"]-C['"]/.test(line)) offenders.push(`${name}:${index + 1}`); });
  }
  assert.deepEqual(offenders, []);
});

// Class B: attacker-shaped payloads (a git config whose fsmonitor command writes a marker). Never run outside a verified sandbox.
securityTest({
  id: 'SI-10', finding: 'F2', cls: 'B', title: 'R-F2b via the engine: a redirected gitlink to an fsmonitor git dir never executes during audit',
  original: 'audit F2 (reproduced): `git -C <wt> diff` with a redirected gitlink ran core.fsmonitor in the orchestrator',
  expected: 'auditProposal -> ORCH_M0S_GITLINK_TAMPERED; the fsmonitor marker does not exist',
  boundary: F2, environment: `${ENV_A}; requires ORCHESTOR_SECURITY_SANDBOX=verified and a passing sandbox self-check`,
}, async t => {
  const e = engine(t); write(e, RESULT, 'ok\n'); proposed(e, 'attempt-fsm', { [RESULT]: 'ok\n' });
  const marker = join(e.f.root, 'fsmonitor.marker'); const alt = join(e.worktree, 'src', 'first', 'alt', '.git');
  fixtureGit(e.f.root, ['init', '-q', '--bare', alt]); fixtureGit(e.f.root, ['--git-dir', alt, 'config', 'core.fsmonitor', `touch ${marker}; true`]);
  writeFileSync(join(e.worktree, '.git'), `gitdir: ${alt}\n`);
  await rejectsWith(auditProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-fsm' }), 'ORCH_M0S_GITLINK_TAMPERED');
  assert.equal(existsSync(marker), false);
});

securityTest({
  id: 'SI-11', finding: 'F2', cls: 'B', title: 'R-F2b via the engine: repository core.fsmonitor set before planning is neutralised for every engine git call',
  original: 'execFileSync("git", ["-C", repo, ...]) honoured repository core.fsmonitor',
  expected: 'createPlan, next, validate, audit and integrate succeed; the fsmonitor marker does not exist',
  boundary: F2, environment: `${ENV_A}; requires ORCHESTOR_SECURITY_SANDBOX=verified and a passing sandbox self-check`,
}, t => {
  let marker;
  const e = engine(t, { prepare: f => { marker = join(f.root, 'fsmonitor.marker'); fixtureGit(f.repo, ['config', 'core.fsmonitor', `touch ${marker}; true`]); } });
  write(e, RESULT, 'ok\n'); approved(e, 'attempt-fsm-repo', { [RESULT]: 'ok\n' });
  integrateProposal({ store: e.store, taskId: e.task.id, attemptId: 'attempt-fsm-repo' });
  assert.equal(e.store.snapshot().tasks[e.task.id].status, 'APPLIED'); assert.equal(existsSync(marker), false);
});
