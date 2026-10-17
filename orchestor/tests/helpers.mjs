import { execFileSync } from 'node:child_process';
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export function fixture(t) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-m05b1-'))); const repo = join(root, 'repo');
  t?.after(() => rmSync(root, { recursive: true, force: true }));
  execFileSync('git', ['init', '-q', repo]); execFileSync('git', ['-C', repo, 'config', 'user.email', 'test@example.invalid']); execFileSync('git', ['-C', repo, 'config', 'user.name', 'Test']);
  writeFileSync(join(repo, 'README.md'), 'fixture\n'); writeFileSync(join(repo, '.orchestor-disposable'), 'orchestor-disposable-v1\n'); execFileSync('git', ['-C', repo, 'add', 'README.md', '.orchestor-disposable']); execFileSync('git', ['-C', repo, 'commit', '-qm', 'fixture']);
  const task = (id, owner, write_scope, depends_on, provider = 'codex') => ({ id, owner, write_scope, depends_on, acceptance_criteria: ['The bounded task has a declared acceptance condition.'], provider: { name: provider, model: 'offline-test-model', budget: { timeout_ms: 1_000, context_bytes: 4_096, output_bytes: 16_384 } }, verification_commands: [[process.execPath, '--version']] });
  const plan = { schema: 'orchestor.plan/v2', objective: 'Build a generic approved disposable demonstration.', disposable_only: true, tasks: [task('first-task', 'worker-a', ['src/first/**'], []), task('second-task', 'worker-b', ['src/second/**'], ['first-task'], 'claude')] };
  const planFile = join(root, 'plan.json'); writeFileSync(planFile, JSON.stringify(plan));
  return { root, repo, plan, planFile, stateFile: join(root, 'state', 'engine.db'), worktreeRoot: join(root, 'worktrees') };
}
