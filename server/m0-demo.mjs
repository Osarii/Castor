// Session routes construct this only from the registered project and saved draft.
import { createHash } from 'node:crypto';
import { existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { ExecutionCoordinator } from '../src/execution-coordinator.mjs';
import { M0SimulationWorkflow } from '../src/m0-simulation-workflow.mjs';

const id = value => createHash('sha256').update(value).digest('hex').slice(0, 24);
const verified = () => ({ status: 'VERIFIED', evidence: 'SIMULATED_EXECUTION_ONLY' });
const fakeRunner = async ({ signal }) => signal.aborted ? { ok: false, outcome: 'CANCELLED' } : { ok: true, declared: { provider: 'SIMULATED', provider_invocations: 0 } };

export function m0Coordinator({ sessionId, entry, project, draft, taskId }) {
  if (!draft?.plan || draft.status !== 'VALID') throw new Error('ORCH_M0_PLAN_INVALID');
  if (!project || project.status !== 'AVAILABLE' || !project.repo.head || !project.head_matches) throw new Error('ORCH_M0_PROJECT_UNAVAILABLE');
  const task = draft.plan.tasks.find(value => value.id === taskId);
  if (!task) throw new Error('ORCH_M0_TASK_UNKNOWN');
  const root = dirname(project.repo.path); const worktrees = join(root, '.orchestor-m0-worktrees');
  const file = join(root, '.orchestor-m0', `${id(`${sessionId}\n${entry.id}\n${taskId}`)}.json`);
  return new ExecutionCoordinator({ file, repo: project.repo.path, disposableRoot: root, worktreeRoot: worktrees, isolation: verified, runner: fakeRunner, simulated: true });
}

export function m0Workflow({ sessionId, entry, project, draft }) {
  if (!draft?.plan || draft.status !== 'VALID') throw new Error('ORCH_M0F_PLAN_INVALID');
  if (!project || project.status !== 'AVAILABLE' || !project.repo.head || !project.head_matches) throw new Error('ORCH_M0F_PROJECT_UNAVAILABLE');
  const root = dirname(project.repo.path);
  const file = join(root, '.orchestor-m0', `${id(`${sessionId}\n${entry.id}\n${draft.id}\nworkflow`)}.json`);
  return new M0SimulationWorkflow({ file, sessionId, plan: draft.plan, baseSha: project.repo.head });
}

export const state = coordinator => existsSync(coordinator.file) ? coordinator.state : null;
