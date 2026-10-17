import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { fixture } from './helpers.mjs';

const cli = join(dirname(fileURLToPath(import.meta.url)), '..', 'bin', 'orchestor.mjs');
const run = (args, cwd) => spawnSync(process.execPath, [cli, ...args], { cwd, encoding: 'utf8', timeout: 10_000 });
test('CLI executes the generic approved flow and stops before inference', t => {
  const f = fixture(t); const plan = run(['plan', '--file', f.planFile, '--state', f.stateFile, '--repo', f.repo, '--disposable-root', f.root, '--worktree-root', f.worktreeRoot], f.root); assert.equal(plan.status, 0, plan.stderr); const proposed = JSON.parse(plan.stdout);
  const denied = run(['next', '--state', f.stateFile], f.root); assert.notEqual(denied.status, 0);
  const approved = run(['approve', '--state', f.stateFile, '--plan-sha', proposed.plan_hash, '--base-sha', proposed.base_sha, '--token', 'I_APPROVE_ORCHESTOR_PLAN'], f.root); assert.equal(approved.status, 0, approved.stdout);
  const next = run(['next', '--state', f.stateFile], f.root); assert.equal(next.status, 0, next.stdout); const state = JSON.parse(next.stdout); assert.equal(state.status, 'AWAITING_INFERENCE_APPROVAL'); assert.equal(state.provider_invocations, 0);
  assert.equal(execFileSync('git', ['-C', f.repo, 'status', '--porcelain'], { encoding: 'utf8' }), '');
});
