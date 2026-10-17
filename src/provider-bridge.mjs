import { existsSync } from 'node:fs';
import { relative, resolve } from 'node:path';
import { runCommand } from './broker.mjs';
import { headSha, pinnedWorktreeIdentity } from './git-worktrees.mjs';
import { validateProposal, executeProvider } from './providers.mjs';
import { verifyRuntimeIsolation } from './isolation.mjs';
import { canonicalJson } from './contracts.mjs';
import { createSafeGit, repositoryIdentityFrom, verifyIdentity } from './safe-git.mjs';

const fail = code => { throw new Error(`ORCH_M05B2_${code}`); };
const inside = (root, path) => { const rel = relative(root, path); return rel && !rel.startsWith('..') && !rel.includes(`..${process.sep}`); };
const taskFor = (state, taskId) => state.plan.tasks.find(task => task.id === taskId);
// Integration commits never depend on inherited user identity.
const INTEGRATION_AUTHOR = Object.freeze({ 'user.name': 'ORCHESTOR', 'user.email': 'orchestor@localhost.invalid' });
// Git clients for the task worktree and the main repository, both bound to the pin taken at provisioning.
function pinnedGit(store, taskId) {
  const identity = pinnedWorktreeIdentity(store, taskId);
  return { worktreeGit: createSafeGit(identity), repoGit: createSafeGit(repositoryIdentityFrom(identity)) };
}

export async function invokeAuthorized({ store, taskId, attemptId, executable, prompt, authorization, signal }) {
  store.verifyIntegrity(); const state = store.snapshot(); const task = taskFor(state, taskId);
  if (!task || !state.approved_at || !authorization || authorization.token !== 'I_AUTHORIZE_ORCHESTOR_INFERENCE' || authorization.plan_hash !== state.plan_hash || authorization.base_sha !== state.current_sha || authorization.provider !== task.provider.name || authorization.model !== task.provider.model || canonicalJson(authorization.budget) !== canonicalJson(task.provider.budget)) fail('INFERENCE_AUTHORIZATION_REQUIRED');
  if (state.tasks[taskId]?.status !== 'AWAITING_INFERENCE_APPROVAL' || !state.tasks[taskId].worktree_path) fail('TASK_NOT_READY');
  const { worktreeGit, repoGit } = pinnedGit(store, taskId);
  // The provisioning pin must still hold before the provider is given the worktree.
  verifyIdentity(worktreeGit.identity);
  if (headSha(repoGit.identity) !== state.current_sha) fail('TASK_NOT_READY');
  const isolation = verifyRuntimeIsolation(); if (isolation.status !== 'VERIFIED' || typeof isolation.wrap !== 'function') fail('ISOLATION_UNAVAILABLE');
  const worktree = resolve(state.tasks[taskId].worktree_path); if (!inside(state.worktree_root, worktree) || !existsSync(worktree)) fail('DISPOSABLE_BOUNDARY');
  store.authorizeProvider(taskId, attemptId, { plan_hash: state.plan_hash, base_sha: state.base_sha, provider: task.provider.name, model: task.provider.model, budget: task.provider.budget });
  const result = await executeProvider({ task, planSha: state.plan_hash, attemptId, baseSha: state.current_sha, worktree, executable, prompt, isolation, signal });
  if (!result.ok) return result;
  const proposal = validateProposal({ proposalText: result.proposalText, planSha: state.plan_hash, task, attemptId, baseSha: state.base_sha, git: worktreeGit });
  proposal.execution_receipt = result.receipt;
  store.saveProposal(taskId, attemptId, proposal);
  return { ok: true, proposal, receipt: result.receipt };
}

export async function auditProposal({ store, taskId, attemptId }) {
  store.verifyIntegrity(); const state = store.snapshot(); const task = taskFor(state, taskId); const attempt = state.attempts[taskId];
  if (!task || !attempt || attempt.attempt_id !== attemptId || attempt.status !== 'PROPOSED') fail('AUDIT_INPUT');
  const { worktreeGit, repoGit } = pinnedGit(store, taskId);
  if (headSha(repoGit.identity) !== state.base_sha) fail('AUDIT_INPUT');
  const worktree = state.tasks[taskId].worktree_path; validateProposal({ proposalText: JSON.stringify(attempt.proposal), planSha: state.plan_hash, task, attemptId, baseSha: state.current_sha, git: worktreeGit });
  const isolation = verifyRuntimeIsolation();
  if (isolation.status !== 'VERIFIED' || typeof isolation.wrap !== 'function') {
    const audit = { schema: 'orchestor.audit/v1', task_id: taskId, attempt_id: attemptId, plan_sha: state.plan_hash, base_sha: state.current_sha, status: 'REJECTED', checks: [{ outcome: 'ISOLATION_UNAVAILABLE' }] };
    store.saveAudit(taskId, attemptId, audit); return audit;
  }
  worktreeGit.run(['add', '-N', '--', ...attempt.proposal.files.map(file => file.path)]);
  const checks = [];
  for (const argv of task.verification_commands) {
    const result = await runCommand(argv, { cwd: worktree, allowedRoot: worktree, timeoutMs: task.provider.budget.timeout_ms, maxOutputBytes: task.provider.budget.output_bytes });
    checks.push({ argv, outcome: result.outcome, exit_code: result.code, stdout_bytes: result.stdout_bytes, stderr_bytes: result.stderr_bytes });
  }
  const audit = { schema: 'orchestor.audit/v1', task_id: taskId, attempt_id: attemptId, plan_sha: state.plan_hash, base_sha: state.current_sha, status: checks.every(check => check.outcome === 'COMPLETED') ? 'APPROVED' : 'REJECTED', checks };
  store.saveAudit(taskId, attemptId, audit);
  return audit;
}

export function integrateProposal({ store, taskId, attemptId }) {
  store.verifyIntegrity(); const state = store.snapshot(); const task = taskFor(state, taskId); const attempt = state.attempts[taskId];
  if (!task || !attempt || attempt.attempt_id !== attemptId || attempt.status !== 'AUDITED' || !attempt.approval || state.tasks[taskId]?.status !== 'APPROVED') fail('INTEGRATION_REQUIRED');
  const { worktreeGit, repoGit } = pinnedGit(store, taskId);
  if (headSha(repoGit.identity) !== state.current_sha) fail('INTEGRATION_REQUIRED');
  const paths = attempt.proposal.files.map(file => file.path);
  validateProposal({ proposalText: JSON.stringify(attempt.proposal), planSha: state.plan_hash, task, attemptId, baseSha: state.current_sha, git: worktreeGit });
  worktreeGit.run(['add', '-N', '--', ...paths]);
  const patch = worktreeGit.run(['diff', '--binary', '--no-renames', state.current_sha, '--']); if (!patch || patch.includes('GIT binary patch')) fail('INTEGRATION_SCOPE');
  // The patch must touch exactly the audited files: index flags in the worktree can hide or add paths in `git diff`.
  const touched = repoGit.run(['apply', '--numstat', '-z', '-'], { input: patch }).split('\0').filter(Boolean).map(record => /^(?:\d+|-)\t(?:\d+|-)\t(.+)$/s.exec(record)?.[1]);
  if (touched.length !== paths.length || touched.some(path => !path || !paths.includes(path)) || new Set(touched).size !== touched.length) fail('INTEGRATION_SCOPE');
  store.beginIntegration(taskId, attemptId);
  try {
    repoGit.run(['apply', '--check', '--whitespace=error', '-'], { input: patch }); repoGit.run(['apply', '--whitespace=error', '-'], { input: patch });
    repoGit.run(['add', '--', ...paths]); repoGit.run(['commit', '-m', `orchestor: apply ${taskId}`], { config: INTEGRATION_AUTHOR });
    return store.completeIntegration(taskId, attemptId, headSha(repoGit.identity));
  } catch (error) { try { store.blockIntegration(taskId, attemptId); } catch {} throw error; }
}
