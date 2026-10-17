import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { fixture } from './helpers.mjs';
import { M0SimulationWorkflow } from '../src/m0-simulation-workflow.mjs';
import { canonicalJson } from '../src/contracts.mjs';

const plan = () => ({ schema: 'orchestor.plan/v2', objective: 'Run a three task simulated workflow without a provider.', disposable_only: true, tasks: ['first', 'second', 'third'].map((id, index) => ({ id, owner: `owner-${id}`, write_scope: [`src/${id}/**`], depends_on: index ? [['first'], ['first'], ['second']][index] : [], acceptance_criteria: ['The fake dispatcher completes this task safely.'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['node', '--version']] })) });
const workflow = (t, options = {}) => { const f = fixture(t); return new M0SimulationWorkflow({ file: join(f.root, 'state', 'workflow.json'), sessionId: 'session-a', plan: plan(), baseSha: execFileSync('git', ['-C', f.repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), ...options }); };

test('M0-F advances a three-task simulation in order without provider invocation', async t => {
  const calls = []; const w = workflow(t, { dispatcher: { async dispatch(request) { calls.push(request.task.id); return { execution_id: request.execution_id, status: 'COMPLETED', verification: { ok: true }, provider_invocations: 0 }; } } });
  const prepared = await w.prepare(); await w.approve({ status: 'APPROVED', plan_sha: prepared.plan_sha, base_sha: prepared.base_sha }); const done = await w.start();
  assert.deepEqual(calls, ['first', 'second', 'third']); assert.equal(done.scheduler.status, 'WORKFLOW_SIMULATION_COMPLETED'); assert.ok(done.scheduler.events.some(event => event.kind === 'SIMULATED_TASK_COMPLETED')); assert.equal(existsSync(`${w.file}.lock`), false);
});

test('M0-F rejects stale approval, concurrent starts, and recovers uncertainty without replay', async t => {
  let release; const gate = new Promise(resolve => { release = resolve; }); const w = workflow(t, { dispatcher: { async dispatch(request) { await gate; return { execution_id: request.execution_id, status: 'COMPLETED', verification: { ok: true } }; } } });
  const prepared = await w.prepare(); await assert.rejects(w.approve({ status: 'APPROVED', plan_sha: '0'.repeat(64), base_sha: prepared.base_sha }), /STALE_APPROVAL/); await w.approve({ status: 'APPROVED', plan_sha: prepared.plan_sha, base_sha: prepared.base_sha });
  const starting = w.start(); await new Promise(resolve => setImmediate(resolve)); await assert.rejects(w.start(), /CONCURRENT_LAUNCH/); release(); await starting;
  const raw = JSON.parse(readFileSync(w.file, 'utf8')); raw.scheduler.status = 'PLAN_APPROVED'; raw.scheduler.tasks.third.status = 'RUNNING'; const { integrity, ...body } = raw; raw.integrity = createHash('sha256').update(canonicalJson(body)).digest('hex'); writeFileSync(w.file, JSON.stringify(raw));
  const restored = new M0SimulationWorkflow({ file: w.file, sessionId: 'session-a', plan: plan(), baseSha: prepared.base_sha }); const recovered = await restored.start(); assert.equal(recovered.scheduler.tasks.third.status, 'BLOCKED_RECOVERY');
});

test('M0-F unit dispatcher failure blocks dependent tasks without provider execution', async t => {
  let calls = 0; const w = workflow(t, { dispatcher: { async dispatch(request) { calls += 1; return { execution_id: request.execution_id, status: 'COMPLETED', verification: { ok: false, reason: 'SIMULATED_FAILURE' }, provider_invocations: 0 }; } } });
  const prepared = await w.prepare(); await w.approve({ status: 'APPROVED', plan_sha: prepared.plan_sha, base_sha: prepared.base_sha }); const blocked = await w.start();
  assert.equal(calls, 1); assert.equal(blocked.scheduler.status, 'BLOCKED'); assert.equal(blocked.scheduler.tasks.first.status, 'BLOCKED'); assert.equal(blocked.scheduler.tasks.second.status, 'PENDING');
});
