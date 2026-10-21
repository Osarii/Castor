import test from 'node:test';
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';
import { finished, harness } from '../tests/live-runner-harness.mjs';

const objective = 'Implement backend and frontend modules with passing tests';
const assignment = (id, files) => ({ id, agent: 'codex', write_scope: files });
const check = (id, kind, path) => ({ id, statement: `Verify ${path}`, verification: { kind, path } });
const context = from => ({ from_phases: from, include: ['changed_files'], max_bytes: 4096 });
const phase = (id, depends_on, files, objectives, max_repairs = 0) => ({
  id, title: `${id} work`, depends_on, assignments: [assignment(`${id}-impl`, files)], objectives,
  limits: { max_repairs, max_provider_invocations: max_repairs ? 5 : 3 }, context: context(depends_on),
});
const plan = ({ failing = false, missing = false } = {}) => {
  const phases = [
    phase('backend', [], ['src/add.js', 'tests/add.test.js'], [
      check('backend-file', 'file_in_candidate', missing ? 'src/missing.js' : 'src/add.js'),
      check('backend-test', 'test_file', 'tests/add.test.js'),
    ], failing ? 1 : 0),
    phase('frontend', ['backend'], ['src/ui.js', 'tests/ui.test.js'], [
      check('frontend-file', 'file_in_candidate', 'src/ui.js'),
      check('frontend-test', 'test_file', 'tests/ui.test.js'),
    ]),
  ];
  return {
    schema: 'orchestor.phased-plan/v1',
    objective,
    test_contract: 'npm test (node --test)',
    limits: {
      max_total_invocations: phases.reduce((sum, p) => sum + p.limits.max_provider_invocations, 0),
      timeout_per_invocation_ms: 120_000,
    },
    phases,
  };
};

function lab(t, options = {}, scenario = {}) {
  const h = harness(t, { supervisor: 'supervisor-plan', implementation: ['impl-pass', 'impl-ui'], audit: 'audit-pass', correction: 'ok', ...scenario });
  const manifest = join(h.root, 'phased-manifest.json');
  const git = createSafeGit(repositoryIdentity({ repo: h.project.repoPath }));
  const base = git.run(['rev-parse', 'HEAD']).trim();
  const data = { project_id: h.project.id, base_commit: base, plan: plan(options) };
  writeFileSync(manifest, JSON.stringify(data));
  Object.assign(h.runner.mission, { enabled: true, implementers: ['codex'], codexHome: join(h.root, 'codex-home'), phasedManifest: manifest });
  const start = () => h.runner.start({ projectId: h.project.id, text: objective, mode: 'phased', owner: 'owner-a', sessionId: 'session-a' });
  return { ...h, manifest, base, data, start };
}

test('phased execution emits ordered phase_started and phase_completed with exact payloads for verified phases', { timeout: 90_000 }, async t => {
  const h = lab(t);
  const run = h.start();
  const final = await finished(run, 80_000);
  assert.equal(final.status, 'VERIFIED');

  const phaseEvents = run.events.filter(e => e.type === 'phase_started' || e.type === 'phase_completed');

  // Verify order of events
  assert.deepEqual(
    phaseEvents.map(e => ({ type: e.type, phase_id: e.phase_id })),
    [
      { type: 'phase_started', phase_id: 'backend' },
      { type: 'phase_completed', phase_id: 'backend' },
      { type: 'phase_started', phase_id: 'frontend' },
      { type: 'phase_completed', phase_id: 'frontend' },
    ],
  );

  // Check phase_started for backend
  const backendStart = phaseEvents[0];
  assert.equal(backendStart.phase_id, 'backend');
  assert.equal(backendStart.title, 'backend work');
  assert.deepEqual(backendStart.depends_on, []);
  assert.equal(backendStart.base_sha, h.base);
  assert.equal(backendStart.max_provider_invocations, 3);
  assert.equal(typeof backendStart.invocations_before, 'number');
  assert.deepEqual(backendStart.objectives, [
    { id: 'backend-file', statement: 'Verify src/add.js', kind: 'file_in_candidate', path: 'src/add.js' },
    { id: 'backend-test', statement: 'Verify tests/add.test.js', kind: 'test_file', path: 'tests/add.test.js' },
  ]);

  // Check phase_completed for backend
  const backendComplete = phaseEvents[1];
  assert.equal(backendComplete.phase_id, 'backend');
  assert.equal(backendComplete.status, 'VERIFIED');
  assert.equal(backendComplete.reason, 'TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED');
  assert.equal(backendComplete.base_sha, h.base);
  assert.equal(typeof backendComplete.candidate_sha, 'string');
  assert.equal(backendComplete.context_pack_sha256, null);
  assert.equal(backendComplete.context_pack_bytes, null);
  assert.equal(backendComplete.candidate_sha.length, 40);
  assert.equal(typeof backendComplete.provider_invocations, 'number');
  assert.ok(backendComplete.provider_invocations > 0);
  assert.deepEqual(backendComplete.objectives, [
    { id: 'backend-file', verified: true, detail: `src/add.js verified in ${backendComplete.candidate_sha}` },
    { id: 'backend-test', verified: true, detail: `tests/add.test.js verified in ${backendComplete.candidate_sha}` },
  ]);

  // Check phase_started for frontend
  const frontendStart = phaseEvents[2];
  assert.equal(frontendStart.phase_id, 'frontend');
  assert.equal(frontendStart.title, 'frontend work');
  assert.deepEqual(frontendStart.depends_on, ['backend']);
  assert.equal(frontendStart.base_sha, backendComplete.candidate_sha);
  assert.equal(frontendStart.max_provider_invocations, 3);
  assert.equal(typeof frontendStart.invocations_before, 'number');
  assert.deepEqual(frontendStart.objectives, [
    { id: 'frontend-file', statement: 'Verify src/ui.js', kind: 'file_in_candidate', path: 'src/ui.js' },
    { id: 'frontend-test', statement: 'Verify tests/ui.test.js', kind: 'test_file', path: 'tests/ui.test.js' },
  ]);

  // Check phase_completed for frontend
  const frontendComplete = phaseEvents[3];
  assert.equal(frontendComplete.phase_id, 'frontend');
  assert.equal(frontendComplete.status, 'VERIFIED');
  assert.equal(frontendComplete.reason, 'TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED');
  assert.equal(frontendComplete.base_sha, backendComplete.candidate_sha);
  assert.equal(typeof frontendComplete.candidate_sha, 'string');
  assert.equal(typeof frontendComplete.context_pack_sha256, 'string');
  assert.equal(frontendComplete.context_pack_sha256.length, 64);
  assert.equal(typeof frontendComplete.context_pack_bytes, 'number');
  assert.ok(frontendComplete.context_pack_bytes > 0);
  assert.equal(frontendComplete.candidate_sha.length, 40);
  assert.equal(typeof frontendComplete.provider_invocations, 'number');
  assert.ok(frontendComplete.provider_invocations > 0);
  assert.deepEqual(frontendComplete.objectives, [
    { id: 'frontend-file', verified: true, detail: `src/ui.js verified in ${frontendComplete.candidate_sha}` },
    { id: 'frontend-test', verified: true, detail: `tests/ui.test.js verified in ${frontendComplete.candidate_sha}` },
  ]);
});

test('a failing first phase emits phase_completed with FAILED and the second phase never emits phase_started', { timeout: 90_000 }, async t => {
  const h = lab(t, { failing: true }, { implementation: 'impl-failing-test' });
  const run = h.start();
  const final = await finished(run, 80_000);
  assert.equal(final.status, 'FAILED');

  const phaseEvents = run.events.filter(e => e.type === 'phase_started' || e.type === 'phase_completed');

  // Verify only backend events were emitted
  assert.deepEqual(
    phaseEvents.map(e => ({ type: e.type, phase_id: e.phase_id })),
    [
      { type: 'phase_started', phase_id: 'backend' },
      { type: 'phase_completed', phase_id: 'backend' },
    ],
  );

  const backendComplete = phaseEvents[1];
  assert.equal(backendComplete.status, 'FAILED');
  assert.equal(backendComplete.phase_id, 'backend');
  assert.equal(typeof backendComplete.provider_invocations, 'number');
  assert.ok(Array.isArray(backendComplete.objectives));

  // Assert frontend NEVER emitted phase_started
  assert.equal(run.events.some(e => e.type === 'phase_started' && e.phase_id === 'frontend'), false);
  assert.equal(run.events.some(e => e.type === 'phase_completed' && e.phase_id === 'frontend'), false);
});
