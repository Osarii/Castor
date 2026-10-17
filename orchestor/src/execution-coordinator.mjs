// M0 execution is deliberately separate from the supervised workflow.  A real
// provider is fail-closed until the host supplies verified isolation.
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { validatePlan, planHash, canonicalJson } from './contracts.mjs';
import { headSha, provisionWorktree } from './git-worktrees.mjs';
import { verifyRuntimeIsolation } from './isolation.mjs';
import { runCommand } from './broker.mjs';
import { createSafeGit, restoreWorktreeIdentity } from './safe-git.mjs';
import { auditWorktreeScope } from './scope-audit.mjs';

const fail = code => { throw new Error(`ORCH_M0_${code}`); };
const digest = value => createHash('sha256').update(canonicalJson(value)).digest('hex');
export class ExecutionCoordinator {
  constructor({ file, repo, disposableRoot, worktreeRoot, isolation = verifyRuntimeIsolation, runner, simulated = false } = {}) {
    this.file = resolve(file); this.repo = resolve(repo); this.root = resolve(disposableRoot); this.worktrees = resolve(worktreeRoot);
    this.isolation = isolation; this.runner = runner; this.simulated = simulated; this.abort = null;
    if (existsSync(this.file)) { this.state = JSON.parse(readFileSync(this.file, 'utf8')); if (this.state.status === 'RUNNING' || this.state.status === 'AUDITING') this.event('RECOVERY_REQUIRED', { reason: 'ambiguous_restart' }, 'BLOCKED_RECOVERY'); }
  }
  save() { mkdirSync(dirname(this.file), { recursive: true, mode: 0o700 }); const next = `${this.file}.next`; writeFileSync(next, JSON.stringify(this.state), { mode: 0o600 }); renameSync(next, this.file); }
  event(kind, payload = {}, status = this.state.status) { this.state.status = status; this.state.events.push({ seq: (this.state.events.at(-1)?.seq ?? 0) + 1, at: new Date().toISOString(), kind, status, payload: this.simulated ? { ...payload, simulation: 'SIMULATED' } : payload }); if (this.state.events.length > 128) this.state.events.splice(0, this.state.events.length - 128); this.save(); return this.state; }
  prepare({ plan, taskId }) {
    if (existsSync(this.file)) fail('ALREADY_PREPARED');
    const valid = validatePlan(plan); const task = valid.tasks.find(value => value.id === taskId); if (!task) fail('TASK_UNKNOWN');
    const base_sha = headSha(this.repo); this.state = { schema: 'orchestor.execution/v1', mode: this.simulated ? 'SIMULATED' : 'LIVE', status: 'PLAN_VALID', plan: valid, plan_sha: planHash(valid), base_sha, task_id: taskId, authorization: null, worktree: null, events: [] };
    this.event('PLAN_VALID', { plan_sha: this.state.plan_sha, base_sha, task_id: taskId }, 'AWAITING_APPROVAL'); return this.state;
  }
  approve(authorization) {
    const s = this.state; const task = s?.plan.tasks.find(value => value.id === s.task_id);
    if (!s || s.status !== 'AWAITING_APPROVAL' || !task || headSha(this.repo) !== s.base_sha || !authorization || authorization.token !== 'I_AUTHORIZE_ORCHESTOR_EXECUTION' || authorization.plan_sha !== s.plan_sha || authorization.base_sha !== s.base_sha || authorization.task_id !== task.id || authorization.provider !== task.provider.name || authorization.model !== task.provider.model || canonicalJson(authorization.budget) !== canonicalJson(task.provider.budget)) fail('AUTHORIZATION_REQUIRED');
    s.authorization = { ...authorization, used_at: null, hash: digest(authorization) }; this.event('APPROVED', { authorization_hash: s.authorization.hash }, 'APPROVED'); return s;
  }
  async start() {
    const s = this.state; const task = s?.plan.tasks.find(value => value.id === s.task_id);
    if (!s || s.status !== 'APPROVED' || !task || s.authorization?.used_at || headSha(this.repo) !== s.base_sha) fail('NOT_READY');
    const isolation = this.isolation(); if (isolation.status !== 'VERIFIED') fail('ISOLATION_UNAVAILABLE');
    const worktree = provisionWorktree({ repo: this.repo, disposableRoot: this.root, worktreeRoot: this.worktrees, taskId: task.id, baseSha: s.base_sha }); s.worktree = worktree; this.event('WORKTREE_READY', { worktree: worktree.path }, 'WORKTREE_READY');
    s.authorization.used_at = new Date().toISOString(); this.event('RUNNING', { provider: task.provider.name, model: task.provider.model }, 'RUNNING');
    let result; this.abort = new AbortController();
    try {
      // Test runners are explicit dependency injection; production has no default launcher.
      result = this.runner ? await this.runner({ task, worktree: worktree.path, signal: this.abort.signal }) : await runCommand([], {});
    } catch (error) { this.event('EXECUTION_FAILED', { code: error.message }, 'FAILED'); throw error; }
    if (this.state.status === 'CANCELLED' || !result?.ok) { if (this.state.status !== 'CANCELLED') this.event('EXECUTION_FAILED', { outcome: result?.outcome ?? 'FAILED' }, result?.outcome === 'CANCELLED' ? 'CANCELLED' : 'FAILED'); return this.state; }
    this.abort = null; this.event('AUDITING', {}, 'AUDITING');
    const git = createSafeGit(restoreWorktreeIdentity(worktree.git_identity, { repo: this.repo, worktree: worktree.path, name: task.id }));
    const scope = auditWorktreeScope({ git, baseSha: s.base_sha, writeScope: task.write_scope }); const files = scope.changes.map(change => change.path);
    const checks = [];
    if (scope.ok) for (const argv of task.verification_commands) { if (this.simulated) checks.push({ argv, outcome: 'SIMULATED_NOT_RUN', exit_code: null }); else { const check = await runCommand(argv, { cwd: worktree.path, allowedRoot: worktree.path, timeoutMs: task.provider.budget.timeout_ms, maxOutputBytes: task.provider.budget.output_bytes }); checks.push({ argv, outcome: check.outcome, exit_code: check.code }); } }
    const audit = { files, checks, declared: result.declared ?? null, scope, verified: scope.ok && (this.simulated || checks.every(check => check.outcome === 'COMPLETED')) };
    this.event('AUDIT_COMPLETED', audit, audit.verified ? 'AWAITING_INTEGRATION_APPROVAL' : 'FAILED'); return this.state;
  }
  cancel() { if (!this.state || !['RUNNING', 'AUDITING'].includes(this.state.status)) fail('NOT_RUNNING'); this.abort?.abort(); return this.event('CANCELLED', {}, 'CANCELLED'); }
}
