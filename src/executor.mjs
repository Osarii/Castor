import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { planHash, validatePlan } from './contracts.mjs';
import { nextReady, validateDag } from './dag.mjs';
import { assertDisposableRepository, assertStateFile, headSha, pinnedRepositoryIdentity, provisionWorktree } from './git-worktrees.mjs';
import { StateStore } from './state-store.mjs';
const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };

export function createPlan({ file, stateFile, repo, disposableRoot, worktreeRoot }) {
  const plan = validatePlan(JSON.parse(readFileSync(file, 'utf8'))); validateDag(plan);
  const repository = resolve(repo); const baseSha = headSha(repository); const boundary = assertDisposableRepository({ repo: repository, disposableRoot, worktreeRoot, baseSha }); const trustedStateFile = assertStateFile({ stateFile, disposableRoot: boundary.root, repo: boundary.repository, worktreeRoot: boundary.worktrees, create: true }); const store = new StateStore(trustedStateFile, { create: true });
  try { return { plan_hash: planHash(plan), base_sha: baseSha, receipt: store.create({ plan, planHash: planHash(plan), baseSha, repo: boundary.repository, disposableRoot: boundary.root, worktreeRoot: boundary.worktrees }) }; }
  finally { store.close(); }
}
function openState(stateFile) {
  const probe = new StateStore(stateFile, { readOnly: true });
  let state;
  try { state = probe.snapshot(); if (!state) fail('STATE_MISSING'); assertStateFile({ stateFile, disposableRoot: state.disposable_root, repo: state.repo, worktreeRoot: state.worktree_root }); }
  finally { probe.close(); }
  return new StateStore(stateFile);
}
export function inspect(stateFile) { const store = openState(stateFile); try { const state = store.snapshot(); if (!state) fail('STATE_MISSING'); return state; } finally { store.close(); } }
export function approve({ stateFile, planHash: hash, baseSha, token }) {
  const store = openState(stateFile); try { store.verifyIntegrity(); const state = store.snapshot(); if (!state || headSha(state.repo) !== state.base_sha) fail('STALE_APPROVAL'); return store.approve(hash, baseSha, token); } finally { store.close(); }
}
export function next({ stateFile }) {
  const store = openState(stateFile);
  try {
    store.verifyIntegrity(); store.recover(); const state = store.snapshot(); if (!state || !state.approved_at) fail('PLAN_APPROVAL_REQUIRED');
    const pinned = pinnedRepositoryIdentity(store); if (headSha(pinned ?? state.repo) !== state.current_sha) fail('STALE_BASE');
    const blocked = Object.entries(state.tasks).find(([, task]) => task.status === 'BLOCKED_RECOVERY'); if (blocked) fail('RECOVERY_REQUIRED');
    const awaiting = Object.entries(state.tasks).find(([, task]) => task.status === 'AWAITING_INFERENCE_APPROVAL'); if (awaiting) return { task_id: awaiting[0], status: awaiting[1].status, provider_invocations: 0 };
    const task = nextReady(state.plan, Object.fromEntries(Object.entries(state.tasks).map(([id, value]) => [id, value.status]))); if (!task) return { status: 'NO_READY_TASK', provider_invocations: 0 };
    store.beginProvision(task.id);
    try { const worktree = provisionWorktree({ repo: state.repo, disposableRoot: state.disposable_root, worktreeRoot: state.worktree_root, taskId: task.id, baseSha: state.current_sha, pinned }); const receipt = store.awaitInference(task.id, worktree); return { task_id: task.id, status: 'AWAITING_INFERENCE_APPROVAL', worktree, receipt, provider_invocations: 0 }; }
    catch (error) { store.recover(); throw error; }
  } finally { store.close(); }
}
export function verify(stateFile) {
  let store;
  try { store = openState(stateFile); }
  catch (error) { if (/^ORCH_M05B1_/.test(error.message)) return { status: 'BLOCKED', reason: error.message, provider_invocations: 0 }; throw error; }
  try { try { store.verifyIntegrity(); } catch (error) { if (/^ORCH_M05B1_/.test(error.message)) return { status: 'BLOCKED', reason: error.message, provider_invocations: 0 }; throw error; } const recovered = store.recover(); store.verifyIntegrity(); const state = store.snapshot(); if (!state) fail('STATE_MISSING'); return { schema: state.schema, plan_hash: state.plan_hash, base_sha_matches: headSha(pinnedRepositoryIdentity(store) ?? state.repo) === state.current_sha, recovered, provider_invocations: 0 }; }
  finally { store.close(); }
}
