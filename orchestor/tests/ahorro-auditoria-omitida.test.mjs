import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner } from '../server/live-runner.mjs';
import { repositoryIdentity } from '../src/safe-git.mjs';
import { DEFAULT_TEST_CONTRACT } from '../server/mission-orchestration.mjs';

for (const [firstTestsPass, twoImplementers] of [[false, false], [true, false], [false, true]]) test(`misión ${firstTestsPass ? 'verde audita' : twoImplementers ? 'roja con dos audita' : 'roja repara sin auditar'}`, async t => {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-audit-skip-')));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const runner = new LiveRunner(dir, { mission: { implementers: twoImplementers ? ['codex', 'claude'] : ['codex'], maxRepairs: 1, skipAuditOnRedTests: true } });
  const project = runner.createProject('audit skip');
  const assignment = { id: 'task1', agent: 'codex', write_scope: ['src/add.js'] };
  const run = { id: 'audit-skip', mode: 'mission', taskId: 'task-audit-skip', project, repoPath: project.repoPath, sourceRoot: project.repoPath, baseSha: project.head, gitIdentity: repositoryIdentity({ repo: project.repoPath }),
    prompt: 'Implement add', s0: { assignments: twoImplementers ? [assignment, { id: 'task2', agent: 'claude', write_scope: ['src/other.js'] }] : [assignment] }, testContract: DEFAULT_TEST_CONTRACT, maxRepairs: 1, events: [], listeners: new Set(), status: 'RUNNING' };
  const calls = [], repairPrompts = [];
  runner.claudeReadOnly = async (_run, { role }) => {
    calls.push(role);
    return { text: role === 'supervisor'
      ? JSON.stringify({ assignments: run.s0.assignments.map(({ id }) => ({ assignment_id: id, instructions: 'Implement assigned file.' })), integration_notes: '' })
      : JSON.stringify(twoImplementers && !firstTestsPass && calls.filter(call => call === 'auditor').length === 1 ? { verdict: 'REPAIR', findings: [{ file: 'src/add.js', problem: 'add failed', fix: 'Fix add.' }] } : { verdict: 'PASS', findings: [] }) };
  };
  runner.implementer = async (_run, _agent, slot, prompt, phase) => {
    calls.push(phase);
    if (phase.startsWith('repair-')) repairPrompts.push(prompt);
    mkdirSync(join(slot.worktree.path, 'src'), { recursive: true });
    writeFileSync(join(slot.worktree.path, slot.assignment.agent === 'claude' ? 'src/other.js' : 'src/add.js'), slot.assignment.agent === 'claude' ? 'export const other = 1;\n' : phase === 'implementation' ? 'export const add = () => 0;\n' : 'export const add = (a, b) => a + b;\n');
  };
  runner.tests = async (_run, phase) => {
    calls.push(phase);
    const pass = firstTestsPass || phase === 'candidate-1';
    return { exit_code: pass ? 0 : 1, total: 1, passed: pass ? 1 : 0, failed: pass ? 0 : 1, output: pass ? 'ok' : 'add failed' };
  };

  const result = await runner.executeMission(run);
  assert.equal(result.mission_status, 'VERIFIED');
  assert.equal(result.audit.verdict, 'PASS');
  assert.equal(calls.filter(call => call === 'auditor').length, twoImplementers ? 2 : 1);
  assert.deepEqual(calls.filter(call => call.startsWith('candidate-')), firstTestsPass ? ['candidate-0'] : ['candidate-0', 'candidate-1']);
  assert.deepEqual(calls.filter(call => call.startsWith('repair-')), firstTestsPass ? [] : ['repair-1']);
  if (!firstTestsPass) assert.match(repairPrompts[0], /add failed/);
  assert.deepEqual(run.events.filter(event => event.type === 'audit_skipped').map(event => [event.cycle, event.reason]), firstTestsPass || twoImplementers ? [] : [[0, 'TESTS_FAILED']]);
  if (!firstTestsPass && !twoImplementers) assert.equal(run.events.find(event => event.type === 'audit_completed' && event.cycle === 0).provider, 'engine');
});

test('por omisión (bandera apagada) la misión roja con una asignación SÍ llama al auditor', async t => {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-audit-default-')));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const runner = new LiveRunner(dir, { mission: { implementers: ['codex'], maxRepairs: 1 } });
  assert.equal(runner.mission.skipAuditOnRedTests ?? false, false);
  const project = runner.createProject('audit default');
  const run = { id: 'audit-default', mode: 'mission', taskId: 'task-audit-default', project, repoPath: project.repoPath, sourceRoot: project.repoPath, baseSha: project.head, gitIdentity: repositoryIdentity({ repo: project.repoPath }),
    prompt: 'Implement add', s0: { assignments: [{ id: 'task1', agent: 'codex', write_scope: ['src/add.js'] }] }, testContract: DEFAULT_TEST_CONTRACT, maxRepairs: 0, events: [], listeners: new Set(), status: 'RUNNING' };
  const calls = [];
  runner.claudeReadOnly = async (_run, { role }) => { calls.push(role); return { text: role === 'supervisor' ? JSON.stringify({ assignments: [{ assignment_id: 'task1', instructions: 'Implement.' }], integration_notes: '' }) : JSON.stringify({ verdict: 'REPAIR', findings: [{ file: 'src/add.js', problem: 'p', fix: 'f' }] }) }; };
  runner.implementer = async (_run, _agent, slot) => { mkdirSync(join(slot.worktree.path, 'src'), { recursive: true }); writeFileSync(join(slot.worktree.path, 'src/add.js'), 'export const add = () => 0;\n'); };
  runner.tests = async () => ({ exit_code: 1, total: 1, passed: 0, failed: 1, output: 'add failed' });
  await runner.executeMission(run);
  assert.ok(calls.includes('auditor'));
  assert.deepEqual(run.events.filter(event => event.type === 'audit_skipped'), []);
});
