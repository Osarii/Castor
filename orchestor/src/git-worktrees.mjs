import { existsSync, lstatSync, mkdirSync, realpathSync, readFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { isGitSha } from './contracts.mjs';
import { assertSamePin, createSafeGit, repositoryIdentity, repositoryIdentityFrom, restoreWorktreeIdentity, serializeIdentity, worktreeIdentity } from './safe-git.mjs';
const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };
const inside = (root, target) => { const rel = relative(root, target); return rel && !rel.startsWith('..') && !rel.includes(`..${process.sep}`); };
// All Git goes through safe-git. A pinned identity (from the engine receipts) is used whenever one exists;
// a fresh capture from a path is only trustworthy before any provider has run (plan creation, first provisioning)
// or for read-only display, where it still gets the neutralised config and minimal env but no tamper detection.
function repositoryGit(repoOrIdentity) {
  if (typeof repoOrIdentity !== 'string') return createSafeGit(repoOrIdentity);
  try { return createSafeGit(repositoryIdentity({ repo: repoOrIdentity })); } catch (error) { if (error.message === 'ORCH_M0S_GIT_IDENTITY') fail('DISPOSABLE_BOUNDARY'); throw error; }
}
const git = (client, args) => client.run(args).trim();
const stat = path => { try { return lstatSync(path); } catch { return null; } };

function physical(path, mustExist = true) {
  const absolute = resolve(path); const existing = mustExist || stat(absolute) ? absolute : dirname(absolute);
  if (!stat(existing)) fail('DISPOSABLE_BOUNDARY');
  let current = existing;
  while (true) { if (lstatSync(current).isSymbolicLink()) fail('DISPOSABLE_BOUNDARY'); const parent = dirname(current); if (parent === current) break; current = parent; }
  const canonical = realpathSync(existing);
  if (canonical !== existing) fail('DISPOSABLE_BOUNDARY');
  return mustExist ? canonical : resolve(canonical, absolute.slice(existing.length + 1));
}
export function assertDisposableRepository({ repo, disposableRoot, worktreeRoot, baseSha, pinned = null }) {
  const root = physical(disposableRoot); const repository = physical(repo); const worktrees = physical(worktreeRoot, false);
  if (pinned && pinned.workTree !== repository) fail('DISPOSABLE_BOUNDARY');
  let marker; try { marker = readFileSync(resolve(repository, '.orchestor-disposable'), 'utf8'); } catch { fail('DISPOSABLE_BOUNDARY'); }
  if (!inside(root, repository) || !inside(root, worktrees) || repository === worktrees || inside(repository, worktrees) || inside(worktrees, repository) || !isGitSha(baseSha) || marker !== 'orchestor-disposable-v1\n') fail('DISPOSABLE_BOUNDARY');
  const client = repositoryGit(pinned ?? repository);
  if (git(client, ['rev-parse', '--show-toplevel']) !== repository || git(client, ['rev-parse', 'HEAD']) !== baseSha || git(client, ['status', '--porcelain']) || git(client, ['remote'])) fail('DISPOSABLE_BOUNDARY');
  return { root, repository, worktrees, git: client };
}

export function assertStateFile({ stateFile, disposableRoot, repo, worktreeRoot, create = false }) {
  const root = physical(disposableRoot); const repository = physical(repo); const worktrees = physical(worktreeRoot, false); const file = resolve(stateFile);
  const fileStat = stat(file); let current = fileStat ? file : dirname(file);
  while (!stat(current)) current = dirname(current);
  while (true) { if (lstatSync(current).isSymbolicLink()) fail('DISPOSABLE_BOUNDARY'); const parent = dirname(current); if (parent === current) break; current = parent; }
  if ((!create && !fileStat) || (fileStat && !fileStat.isFile()) || !inside(root, file) || inside(repository, file) || inside(worktrees, file)) fail('DISPOSABLE_BOUNDARY');
  if (create) mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
  return file;
}

/** `repo` is a path (fresh capture) or a pinned repository identity. */
export function headSha(repo) { const sha = git(repositoryGit(repo), ['rev-parse', 'HEAD']); if (!isGitSha(sha)) fail('GIT_SHA'); return sha; }

/**
 * Creates the task worktree and pins its Git identity before any provider can run in it. The pin is
 * returned as `git_identity` and persisted in the EXECUTION_AWAITING_INFERENCE_APPROVAL receipt; later
 * steps re-load it with pinnedWorktreeIdentity() and never re-capture it. When `pinned` (the repository
 * pin of an earlier task) is given, the new worktree's shared metadata must still match it.
 */
export function provisionWorktree({ repo, disposableRoot, worktreeRoot, taskId, baseSha, repositoryBaseSha = baseSha, pinned = null }) {
  const { repository, worktrees, git: client } = assertDisposableRepository({ repo, disposableRoot, worktreeRoot, baseSha: repositoryBaseSha, pinned });
  if (baseSha !== repositoryBaseSha) {
    let cursor = baseSha;
    for (let depth = 0; depth < 6 && cursor !== repositoryBaseSha; depth++) {
      try { cursor = git(client, ['rev-parse', `${cursor}^`]); }
      catch { fail('DISPOSABLE_BOUNDARY'); }
    }
    if (cursor !== repositoryBaseSha) fail('DISPOSABLE_BOUNDARY');
  }
  if (!/^[a-z0-9][a-z0-9-]*$/.test(taskId)) fail('DISPOSABLE_BOUNDARY');
  const path = resolve(worktrees, taskId); if (!inside(worktrees, path) || existsSync(path)) fail('WORKTREE_EXISTS');
  mkdirSync(worktrees, { recursive: true, mode: 0o700 });
  client.run(['worktree', 'add', '-b', `task/${taskId}`, path, baseSha]);
  const identity = worktreeIdentity({ repo: repository, worktree: path, name: taskId });
  if (pinned) assertSamePin(identity, pinned);
  return { path, branch: `task/${taskId}`, base_sha: baseSha, git_identity: serializeIdentity(identity) };
}

const provisioned = store => store.receipts().filter(receipt => receipt.kind === 'EXECUTION_AWAITING_INFERENCE_APPROVAL');

/** The worktree identity pinned when `taskId` was provisioned, bound to the engine's paths. Fails closed if absent. */
export function pinnedWorktreeIdentity(store, taskId) {
  const state = store.snapshot(); const path = state?.tasks[taskId]?.worktree_path;
  const receipts = provisioned(store).filter(receipt => receipt.payload?.task_id === taskId);
  const worktree = receipts[0]?.payload.worktree;
  if (!path || receipts.length !== 1 || worktree?.path !== path || !worktree.git_identity) throw new Error('ORCH_M0S_GIT_IDENTITY_MISSING');
  return restoreWorktreeIdentity(worktree.git_identity, { repo: state.repo, worktree: path, name: taskId });
}

/** Repository pin taken at the first provisioning (before any provider ran), or null if nothing is provisioned yet. */
export function pinnedRepositoryIdentity(store) {
  const first = provisioned(store)[0]; if (!first) return null;
  return repositoryIdentityFrom(pinnedWorktreeIdentity(store, first.payload.task_id));
}
