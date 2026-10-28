import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createSafeGit, repositoryIdentity, restoreWorktreeIdentity } from '../src/safe-git.mjs';
import { provisionWorktree } from '../src/git-worktrees.mjs';
import { harness, finished } from '../tests/live-runner-harness.mjs';
import { validateQualityBar, loadQualityBar, qualityForScope, qualityForPhase, qualityFindings } from './quality-bar.mjs';
import { parsePhasedPlanProposal, phasedPlannerPrompt, phasedPlannerSchema, validatePlannerPolicy } from './phase-planner.mjs';
import { auditSchema, auditorPrompt, implementerPrompt, repairPrompt, parseAuditVerdict } from './mission-orchestration.mjs';

const objective = 'Add an add function with tests.';
const rule = { id: 'GENERAL_QUALITY', applies_to: 'all', text: 'The implemented behavior has useful tests.', severity: 'blocking' };
const other = { id: 'FRONTEND_LABELS', applies_to: 'frontend', text: 'Every control has a visible accessible label.', severity: 'advisory' };
const document = rules => JSON.stringify({ schema: 'castor.quality/v1', rules });
const policy = { implementers: ['codex'], test_contract: 'npm test (node --test)', max_total_invocations: 6,
  timeout_per_invocation_ms: 120_000, max_phases: 1, max_repairs: 1, allowed_prefixes: ['src/', 'tests/'] };
const phase = { id: 'code', title: 'Code', depends_on: [],
  assignments: [{ id: 'code-impl', agent: 'codex', write_scope: ['src/add.js', 'tests/add.test.js'], instructions: 'Implement the function and its tests for GENERAL_QUALITY.' }],
  objectives: [{ id: 'function', statement: 'The function exists and is tested.', verification: { kind: 'test_file', path: 'tests/add.test.js' } }],
  limits: { max_repairs: 1, max_provider_invocations: 5 }, context: { from_phases: [], include: ['changed_files'], max_bytes: 4096 } };
const proposal = { phases: [phase] };

function lab(t, { rules, auditReplies, required = true, plan = proposal } = {}) {
  const h = harness(t, { planner_proposal: plan, supervisor: 'supervisor-plan', implementation: 'impl-pass', correction: 'impl-pass', audit_replies: auditReplies ?? [{ verdict: 'PASS', findings: [], quality: [{ id: rule.id, ok: true, file: 'src/add.js', note: 'Tested.' }] }] });
  const git = createSafeGit(repositoryIdentity({ repo: h.project.repoPath }));
  if (rules !== undefined) {
    writeFileSync(join(h.project.repoPath, 'castor.quality.json'), typeof rules === 'string' ? rules : document(rules));
    git.run(['add', '--', 'castor.quality.json']);
    git.run(['commit', '-q', '-m', 'Fixture quality bar'], { config: { 'user.name': 'Fixture', 'user.email': 'fixture@invalid' } });
  }
  const policyPath = join(h.root, 'policy.json');
  writeFileSync(policyPath, JSON.stringify({ ...policy, ...(required ? { quality_bar: 'required' } : {}) }));
  Object.assign(h.runner.mission, { enabled: true, implementers: ['codex'], codexHome: join(h.root, 'codex-home'), plannerPolicy: policyPath });
  return { ...h, git, start: () => h.runner.start({ projectId: h.project.id, text: objective, mode: 'phased', owner: 'owner', sessionId: 'session' }) };
}

test('quality file exact validation and base commit isolation', t => {
  const valid = validateQualityBar(document([rule, other]));
  assert.equal(valid.rules.length, 2);
  for (const raw of ['{', document([rule, rule]), document([{ ...rule, id: 'bad' }]), ' '.repeat(16385)])
    assert.throws(() => validateQualityBar(raw), { message: 'QUALITY_BAR_INVALID' });
  const h = lab(t, { rules: [rule] });
  const base = h.git.run(['rev-parse', 'HEAD']).trim();
  const worktree = provisionWorktree({ repo: h.project.repoPath, disposableRoot: h.project.root, worktreeRoot: h.project.worktreeRoot, taskId: 'quality-agent', baseSha: base });
  const agentGit = createSafeGit(restoreWorktreeIdentity(worktree.git_identity, { repo: h.project.repoPath, worktree: worktree.path, name: 'quality-agent' }));
  writeFileSync(join(worktree.path, 'castor.quality.json'), document([{ ...rule, text: 'An agent tried to lower the quality bar.' }]));
  assert.deepEqual(loadQualityBar(agentGit, base).rules, [rule]);
  assert.equal(loadQualityBar(agentGit, base).sha256, validateQualityBar(document([rule])).sha256);
});

test('quality bar supports 40 rules and filters module-specific rules by installed modules', () => {
  const rules = Array.from({ length: 40 }, (_, index) => ({ ...rule, id: `RULE_${String(index).padStart(3, '0')}` }));
  const forty = validateQualityBar(document(rules));
  assert.equal(forty.rules.length, 40);
  assert.throws(() => validateQualityBar(document([...rules, { ...rule, id: 'RULE_040' }])), { message: 'QUALITY_BAR_INVALID' });
  const moduleRule = { ...rule, id: 'TICKETS_QUALITY', modulos: ['tickets'] };
  const quality = validateQualityBar(document([moduleRule]));
  assert.deepEqual(qualityForScope(quality, ['backend/api.js']), []);
  assert.deepEqual(qualityForScope(quality, ['backend/api.js'], ['auth', 'tickets']), [quality.rules[0]]);
  const phase = { assignments: [{ write_scope: ['backend/api.js'] }] };
  assert.deepEqual(qualityForPhase(quality, phase), []);
  assert.deepEqual(qualityForPhase(quality, phase, ['tickets']), [quality.rules[0]]);
  assert.deepEqual(qualityFindings([{ id: 'TICKETS_QUALITY', ok: false, file: 'backend/api.js', note: 'missing' }], quality.rules, phase.assignments, ['tickets']), [
    { file: 'backend/api.js', problem: 'QUALITY:TICKETS_QUALITY: missing', fix: rule.text, severity: 'blocking' },
  ]);
});

test('missing and invalid required quality bars fail before providers or worktrees', t => {
  for (const rules of [undefined, '{', document([rule, rule]), ' '.repeat(16385)]) {
    const h = lab(t, { rules });
    assert.throws(() => h.start(), { message: 'QUALITY_BAR_INVALID' });
    assert.equal(h.log().length, 0);
    assert.equal(h.runner.runs.size, 0);
  }
});

test('without a quality file planner argv, schema, and event list remain unchanged', { timeout: 90_000 }, async t => {
  const h = lab(t, { required: false, auditReplies: [{ verdict: 'PASS', findings: [] }], plan: { phases: [{ ...phase, assignments: [{ id: 'code-impl', agent: 'codex', write_scope: ['src/add.js', 'tests/add.test.js'] }] }] } });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'VERIFIED');
  assert.equal(run.events.some(entry => entry.type === 'quality_bar_applied'), false);
  const planner = h.log().find(entry => entry.behavior === 'planner-proposal');
  assert.deepEqual(planner.json_schema, phasedPlannerSchema(validatePlannerPolicy(policy)));
  assert.equal(planner.prompt.includes('Quality bar'), false);
  assert.deepEqual(h.log().filter(entry => entry.phase === 'audit').map(entry => entry.json_schema), [auditSchema()]);
  assert.ok(h.log().find(entry => entry.phase === 'audit').prompt.includes('exactly the keys "verdict" (one of "PASS", "REPAIR", "BLOCK") and "findings" (array of at most 50 findings)'));
  assert.throws(() => parsePhasedPlanProposal(JSON.stringify(proposal), { objective, policy: validatePlannerPolicy(policy) }), { message: 'PHASED_PROPOSAL_INVALID' });
});

test('quality rules reach planner and scoped implementer, repair, and auditor prompts', () => {
  const quality = validateQualityBar(document([rule, other]));
  const validated = validatePlannerPolicy({ ...policy, quality_bar: 'required' });
  assert.throws(() => validatePlannerPolicy({ ...policy, quality_bar: 'optional' }), { message: 'PLANNER_POLICY_INVALID' });
  const planner = phasedPlannerPrompt({ objective, files: [], policy: validated, quality });
  assert.match(planner, /GENERAL_QUALITY/);
  assert.match(planner, /FRONTEND_LABELS/);
  assert.match(planner, /missing work/);
  assert.equal(phasedPlannerSchema(validated, { quality }).properties.phases.items.properties.assignments.items.required.includes('instructions'), true);
  const backend = qualityForScope(quality, ['backend/api.js']);
  assert.deepEqual(backend.map(item => item.id), ['GENERAL_QUALITY']);
  const assignment = { agent: 'codex', instructions: 'Build backend API.', write_scope: ['backend/api.js'] };
  assert.match(implementerPrompt({ objective, assignment, worktree: '/tmp/worktree', acceptance: policy.test_contract, qualityRules: backend }), /GENERAL_QUALITY/);
  assert.doesNotMatch(implementerPrompt({ objective, assignment, worktree: '/tmp/worktree', acceptance: policy.test_contract, qualityRules: backend }), /FRONTEND_LABELS/);
  assert.match(repairPrompt({ objective, assignment, findings: [], acceptance: policy.test_contract, qualityRules: backend }), /GENERAL_QUALITY/);
  assert.match(auditorPrompt({ objective, plan: { assignments: [assignment] }, candidate: { candidate_sha: 'a', base_sha: 'b', files: [], scope_ok: true, diff_sha256: 'c', diff: '' }, tests: { exit_code: 0, passed: 1, total: 1 }, qualityRules: backend }), /GENERAL_QUALITY/);
  assert.equal(qualityFindings([{ id: other.id, ok: false, file: 'frontend/view.js', note: 'Missing label' }], [other], [{ write_scope: ['frontend/view.js'] }])[0].severity, 'advisory');
});

test('quality coverage is mandatory and a false blocking rule overrides PASS', { timeout: 90_000 }, async t => {
  const replies = [
    { verdict: 'PASS', findings: [], quality: [{ id: rule.id, ok: false, file: 'src/add.js', note: 'Coverage is insufficient.' }] },
    { verdict: 'PASS', findings: [], quality: [{ id: rule.id, ok: true, file: 'src/add.js', note: 'Now tested.' }] },
  ];
  const h = lab(t, { rules: [rule], auditReplies: replies });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1000));
  assert.deepEqual(run.result.phases[0].quality.map(item => item.answers[0].ok), [false, true]);
  assert.equal(run.events.find(entry => entry.type === 'quality_bar_applied').sha256, validateQualityBar(document([rule])).sha256);
  assert.deepEqual(run.events.filter(entry => entry.type === 'audit_completed').map(entry => entry.verdict), ['REPAIR', 'PASS']);
  assert.match(run.events.find(entry => entry.type === 'audit_completed').findings[0].problem, /^QUALITY:GENERAL_QUALITY:/);
  assert.equal(run.events.filter(entry => entry.type === 'repair_requested').length, 1);
  assert.deepEqual(h.log().find(entry => entry.behavior === 'planner-proposal').json_schema, phasedPlannerSchema(validatePlannerPolicy({ ...policy, quality_bar: 'required' }), { quality: validateQualityBar(document([rule])) }));
  assert.ok(h.log().filter(entry => entry.phase === 'implementation').every(entry => entry.prompt.includes('GENERAL_QUALITY')));
  assert.ok(h.log().filter(entry => entry.phase === 'correction').every(entry => entry.prompt.includes('GENERAL_QUALITY')));
});

test('auditor omission is rejected and cannot verify the phase', { timeout: 90_000 }, async t => {
  const h = lab(t, { rules: [rule], auditReplies: [{ verdict: 'PASS', findings: [] }] });
  const run = h.start();
  assert.notEqual((await finished(run, 80_000)).status, 'VERIFIED');
  assert.ok(run.events.some(entry => entry.type === 'audit_reply_rejected'));
  assert.equal(run.events.some(entry => entry.type === 'repair_requested'), false);
  assert.throws(() => parseAuditVerdict('{"verdict":"PASS","findings":[]}', { qualityRules: [rule] }), { message: 'AUDIT_JSON_INVALID' });
});

test('engine has no product-specific vocabulary', () => {
  const files = ['quality-bar.mjs', 'phase-planner.mjs', 'phased-plan.mjs', 'mission-orchestration.mjs', 'live-runner.mjs'];
  for (const file of files) assert.doesNotMatch(readFileSync(new URL(file, import.meta.url), 'utf8'), /producto|categoría/i, file);
});
