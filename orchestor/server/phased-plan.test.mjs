// Phased plan unit tests: deterministic validation, DAG waves, phase results, and context pack construction.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PHASED_PLAN_SCHEMA,
  validatePhasedPlan,
  phasedPlanHash,
  validatePhaseResult,
  buildContextPack,
} from './phased-plan.mjs';

const cause = fn => {
  try {
    fn();
    return null;
  } catch (error) {
    return { code: error.message, phase: error.phase, ...error.detail };
  }
};

/** Standard valid 2-phase plan: backend API followed by frontend UI that depends on backend. */
function validTwoPhasePlan() {
  return {
    schema: PHASED_PLAN_SCHEMA,
    objective: 'Implement backend API and frontend UI for the user dashboard',
    test_contract: 'npm test (node --test)',
    limits: {
      max_total_invocations: 20,
      timeout_per_invocation_ms: 120_000,
    },
    phases: [
      {
        id: 'backend',
        title: 'Backend API implementation',
        depends_on: [],
        assignments: [
          { id: 'backend-impl', agent: 'codex', write_scope: ['src/api.js'] },
          { id: 'backend-tests', agent: 'antigravity', write_scope: ['tests/api.test.js'] },
        ],
        objectives: [
          {
            id: 'api-file',
            statement: 'API module exists in candidate',
            verification: { kind: 'file_in_candidate', path: 'src/api.js' },
          },
          {
            id: 'api-tests',
            statement: 'API test file passes',
            verification: { kind: 'test_file', path: 'tests/api.test.js' },
          },
        ],
        limits: {
          max_repairs: 1,
          max_provider_invocations: 7, // n=2: min=4, max=7
        },
        context: {
          from_phases: [],
          include: ['changed_files'],
          max_bytes: 4096,
        },
      },
      {
        id: 'frontend',
        title: 'Frontend UI implementation',
        depends_on: ['backend'],
        assignments: [
          { id: 'frontend-impl', agent: 'codex', write_scope: ['src/ui.js'] },
        ],
        objectives: [
          {
            id: 'ui-file',
            statement: 'UI module exists in candidate',
            verification: { kind: 'file_in_candidate', path: 'src/ui.js' },
          },
          {
            id: 'backend-regression',
            statement: 'Backend tests still pass in candidate',
            verification: { kind: 'test_file', path: 'tests/api.test.js' },
          },
        ],
        limits: {
          max_repairs: 0,
          max_provider_invocations: 3, // n=1: min=3, max=3
        },
        context: {
          from_phases: ['backend'],
          include: ['changed_files', 'interfaces'],
          max_bytes: 4096,
        },
      },
    ],
  };
}

/** Standard verified phase result for the backend phase, keyed to the given validated plan. */
function validBackendResult(plan) {
  const p = plan ?? validatePhasedPlan(validTwoPhasePlan());
  return {
    phase_id: 'backend',
    status: 'VERIFIED',
    candidate_sha: 'a'.repeat(40),
    plan_sha256: phasedPlanHash(p),
    changed_files: [
      { path: 'src/api.js', sha256: '1'.repeat(64) },
      { path: 'tests/api.test.js', sha256: '2'.repeat(64) },
    ],
    interfaces: [
      { path: 'src/api.js', exports: ['getUser', 'login'] },
    ],
    decisions: [
      { text: 'Architecture uses stateless REST endpoints', source: 'supervisor' },
      { text: 'Audit confirms strict auth check', source: 'auditor' },
    ],
    open_findings: [
      { file: 'src/api.js', problem: 'Future rate limiting needed' },
    ],
    objectives: [
      { id: 'api-file', verified: true, evidence: { kind: 'file_check', detail: 'found' } },
      { id: 'api-tests', verified: true, evidence: { kind: 'test_run', detail: 'pass 2/2' } },
    ],
  };
}

test('valid 2-phase plan normalizes, computes waves, and generates stable hash', () => {
  const input = validTwoPhasePlan();
  const plan = validatePhasedPlan(input);

  assert.equal(plan.schema, PHASED_PLAN_SCHEMA);
  assert.equal(plan.objective, 'Implement backend API and frontend UI for the user dashboard');
  assert.deepEqual(plan.waves, [['backend'], ['frontend']]);
  assert.equal(plan.phases.length, 2);
  assert.ok(Object.isFrozen(plan));
  assert.ok(Object.isFrozen(plan.phases[0]));
  assert.ok(Object.isFrozen(plan.phases[1]));
  assert.ok(Object.isFrozen(plan.waves));

  const hash1 = phasedPlanHash(plan);
  const hash2 = phasedPlanHash(plan);
  assert.equal(hash1.length, 64);
  assert.equal(hash1, hash2);

  // Permuting phase assignments order in input normalizes to stable hash
  const permuted = validTwoPhasePlan();
  permuted.phases[0].assignments = [
    input.phases[0].assignments[1],
    input.phases[0].assignments[0],
  ];
  const planPermuted = validatePhasedPlan(permuted);
  assert.equal(phasedPlanHash(planPermuted), hash1);
});

test('F9: phase result rejects protected changed files and node_modules in every path field', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const base = validBackendResult(plan);
  base.status = 'FAILED';
  assert.equal(validatePhaseResult(base, { plan }).status, 'FAILED');
  for (const file of ['src/secret.pem', 'src/secret.KEY', 'src/.env.local', 'src/package.json', 'src/package-lock.json', 'src/node_modules/x.js', 'Src/Node_Modules/x.js']) {
    const result = structuredClone(base);
    result.changed_files = [{ path: file, sha256: '1'.repeat(64) }];
    const error = cause(() => validatePhaseResult(result, { plan }));
    assert.equal(error.code, 'PHASE_RESULT_INVALID', file);
    assert.equal(error.reason, 'INVALID_PATH', file);
    assert.equal(error.path, 'changed_files[0].path', file);
  }
  for (const [field, entry, path] of [
    ['interfaces', { path: 'Src/Node_Modules/x.js', exports: ['x'] }, 'interfaces[0].path'],
    ['open_findings', { file: 'src/node_modules/x.js', problem: 'unsafe' }, 'open_findings[0].file'],
  ]) {
    const result = structuredClone(base);
    result[field] = [entry];
    const error = cause(() => validatePhaseResult(result, { plan }));
    assert.equal(error.code, 'PHASE_RESULT_INVALID');
    assert.equal(error.reason, 'INVALID_PATH');
    assert.equal(error.path, path);
  }
});

test('rule 1: unknown key rejects with UNEXPECTED_KEYS and exact path', () => {
  const plan = validTwoPhasePlan();
  plan.extra_field = 'not_allowed';
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'UNEXPECTED_KEYS');
  assert.equal(c.path, '$');
  assert.deepEqual(c.keys, ['extra_field']);

  // Nested unknown key in phase
  const planNested = validTwoPhasePlan();
  planNested.phases[0].extra_note = 'bad';
  const cNested = cause(() => validatePhasedPlan(planNested));
  assert.equal(cNested.code, 'PHASED_PLAN_INVALID');
  assert.equal(cNested.reason, 'UNEXPECTED_KEYS');
  assert.equal(cNested.path, 'phases[0]');
  assert.deepEqual(cNested.keys, ['phases[0].extra_note']);
});

test('rule 2: dependency cycle rejects with DEPENDENCY_CYCLE and path phases', () => {
  const plan = validTwoPhasePlan();
  plan.phases[0].depends_on = ['frontend'];
  plan.phases[1].depends_on = ['backend'];
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'DEPENDENCY_CYCLE');
  assert.equal(c.path, 'phases');
});

test('rule 3: non-existent dependency rejects with MISSING_DEPENDENCY and exact path', () => {
  const plan = validTwoPhasePlan();
  plan.phases[0].depends_on = ['nonexistent-phase'];
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'MISSING_DEPENDENCY');
  assert.equal(c.path, 'phases[0].depends_on[0]');
  assert.equal(c.value, 'nonexistent-phase');
});

test('rule 4: cross-phase overlap without dependency rejects with CROSS_PHASE_OVERLAP', () => {
  const plan = validTwoPhasePlan();
  // frontend no longer depends on backend, but reuses src/api.js from backend
  plan.phases[1].depends_on = [];
  plan.phases[1].assignments[0].write_scope = ['src/api.js'];
  plan.phases[1].context.from_phases = [];
  // remove backend test objective so it doesn't fail on test scope first
  plan.phases[1].objectives.pop();

  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'CROSS_PHASE_OVERLAP');
  assert.equal(c.path, 'phases[1].assignments[0].write_scope[0]');
  assert.equal(c.file, 'src/api.js');
  assert.equal(c.phase, 'frontend');
  assert.equal(c.conflicting_phase, 'backend');
});

test('rule 5: objective validation rejects unverifiable types with UNVERIFIABLE_OBJECTIVE', () => {
  const plan = validTwoPhasePlan();
  plan.phases[0].objectives[0].verification = {
    kind: 'agent_word',
    path: 'src/api.js',
  };
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'UNVERIFIABLE_OBJECTIVE');
  assert.equal(c.path, 'phases[0].objectives[0].verification.kind');
  assert.equal(c.value, 'agent_word');
});

test('rule 6: test file out of scope rejects with TEST_OUT_OF_SCOPE', () => {
  const plan = validTwoPhasePlan();
  plan.phases[0].objectives[1].verification = {
    kind: 'test_file',
    path: 'tests/unauthorized.test.js',
  };
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'TEST_OUT_OF_SCOPE');
  assert.equal(c.path, 'phases[0].objectives[1].verification.path');
  assert.equal(c.value, 'tests/unauthorized.test.js');
});

test('rule 7: phase budget bounds reject invalid max_provider_invocations or max_repairs', () => {
  const plan = validTwoPhasePlan();
  // For backend phase: n=2 agents. min = invocationBudget(2,0) = 4, max = invocationBudget(2,1) = 7
  plan.phases[0].limits.max_provider_invocations = 2; // too low
  const cLow = cause(() => validatePhasedPlan(plan));
  assert.equal(cLow.code, 'PHASED_PLAN_INVALID');
  assert.equal(cLow.reason, 'MAX_PROVIDER_INVOCATIONS');
  assert.equal(cLow.path, 'phases[0].limits.max_provider_invocations');
  assert.equal(cLow.min, 4);

  // max_repairs exceeding MAX_REPAIRS (2)
  const planRepairs = validTwoPhasePlan();
  planRepairs.phases[0].limits.max_repairs = 3;
  const cRep = cause(() => validatePhasedPlan(planRepairs));
  assert.equal(cRep.code, 'PHASED_PLAN_INVALID');
  assert.equal(cRep.reason, 'MAX_REPAIRS');
  assert.equal(cRep.path, 'phases[0].limits.max_repairs');
});

test('rule 8: global sum exceeding max_total_invocations or max > 60 rejects with MAX_TOTAL_INVOCATIONS', () => {
  const plan = validTwoPhasePlan();
  // Phase 1 has 7, Phase 2 has 3. Total is 10. Set limit to 9.
  plan.limits.max_total_invocations = 9;
  const cSum = cause(() => validatePhasedPlan(plan));
  assert.equal(cSum.code, 'PHASED_PLAN_INVALID');
  assert.equal(cSum.reason, 'MAX_TOTAL_INVOCATIONS');
  assert.equal(cSum.path, 'limits.max_total_invocations');

  // Limit exceeding 60
  const planOver60 = validTwoPhasePlan();
  planOver60.limits.max_total_invocations = 61;
  const c60 = cause(() => validatePhasedPlan(planOver60));
  assert.equal(c60.code, 'PHASED_PLAN_INVALID');
  assert.equal(c60.reason, 'MAX_TOTAL_INVOCATIONS');
  assert.equal(c60.path, 'limits.max_total_invocations');
});

test('rule 9: from_phases without dependency rejects with CONTEXT_FROM_PHASES_WITHOUT_DEPENDENCY', () => {
  const plan = validTwoPhasePlan();
  // frontend only depends on backend, not on nonexistent or non-dependency
  plan.phases[1].context.from_phases = ['backend', 'other'];
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'CONTEXT_FROM_PHASES_WITHOUT_DEPENDENCY');
  assert.equal(c.path, 'phases[1].context.from_phases[1]');
  assert.equal(c.value, 'other');
});

test('rule 10: context max_bytes out of [1024, 16384] range rejects with CONTEXT_MAX_BYTES', () => {
  const planLow = validTwoPhasePlan();
  planLow.phases[0].context.max_bytes = 512;
  const cLow = cause(() => validatePhasedPlan(planLow));
  assert.equal(cLow.code, 'PHASED_PLAN_INVALID');
  assert.equal(cLow.reason, 'CONTEXT_MAX_BYTES');
  assert.equal(cLow.path, 'phases[0].context.max_bytes');

  const planHigh = validTwoPhasePlan();
  planHigh.phases[0].context.max_bytes = 20_000;
  const cHigh = cause(() => validatePhasedPlan(planHigh));
  assert.equal(cHigh.code, 'PHASED_PLAN_INVALID');
  assert.equal(cHigh.reason, 'CONTEXT_MAX_BYTES');
  assert.equal(cHigh.path, 'phases[0].context.max_bytes');
});

test('rule 11: unknown test_contract rejects with UNKNOWN_TEST_CONTRACT', () => {
  const plan = validTwoPhasePlan();
  plan.test_contract = 'cargo test';
  const c = cause(() => validatePhasedPlan(plan));
  assert.equal(c.code, 'PHASED_PLAN_INVALID');
  assert.equal(c.reason, 'UNKNOWN_TEST_CONTRACT');
  assert.equal(c.path, 'test_contract');
  assert.equal(c.value, 'cargo test');
});

test('plan header and metadata validation (objective, schema, phase count, title, timeout, agent scope)', () => {
  // Invalid schema
  const planSchema = validTwoPhasePlan();
  planSchema.schema = 'orchestor.phased-plan/v0';
  assert.equal(cause(() => validatePhasedPlan(planSchema)).reason, 'SCHEMA');

  // Objective too short (< 12 chars)
  const planObj = validTwoPhasePlan();
  planObj.objective = 'too short';
  assert.equal(cause(() => validatePhasedPlan(planObj)).reason, 'OBJECTIVE');

  // Phase count out of [1, 6]
  const planNoPhases = validTwoPhasePlan();
  planNoPhases.phases = [];
  assert.equal(cause(() => validatePhasedPlan(planNoPhases)).reason, 'PHASE_COUNT');

  // Title empty or too long
  const planTitle = validTwoPhasePlan();
  planTitle.phases[0].title = 'x'.repeat(121);
  assert.equal(cause(() => validatePhasedPlan(planTitle)).reason, 'TITLE');

  // Timeout out of bounds
  const planTimeout = validTwoPhasePlan();
  planTimeout.limits.timeout_per_invocation_ms = 10_000;
  assert.equal(cause(() => validatePhasedPlan(planTimeout)).reason, 'TIMEOUT');

  // Invalid agent in assignment
  const planAgent = validTwoPhasePlan();
  planAgent.phases[0].assignments[0].agent = 'unregistered-agent';
  assert.equal(cause(() => validatePhasedPlan(planAgent)).reason, 'INVALID_AGENT');

  // Duplicate agent in same phase
  const planDupAgent = validTwoPhasePlan();
  planDupAgent.phases[0].assignments[1].agent = 'codex';
  assert.equal(cause(() => validatePhasedPlan(planDupAgent)).reason, 'DUPLICATE_AGENT');

  // Intra-phase file overlap
  const planOverlap = validTwoPhasePlan();
  planOverlap.phases[0].assignments[1].write_scope = ['src/api.js'];
  assert.equal(cause(() => validatePhasedPlan(planOverlap)).reason, 'OVERLAP');

  // Context include invalid section
  const planInc = validTwoPhasePlan();
  planInc.phases[0].context.include = ['invalid_section'];
  assert.equal(cause(() => validatePhasedPlan(planInc)).reason, 'CONTEXT_INCLUDE');
});

test('validatePhaseResult accepts valid result and rejects VERIFIED with unverified objectives', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const result = validBackendResult(plan);
  const validated = validatePhaseResult(result, { plan });
  assert.equal(validated.status, 'VERIFIED');
  assert.ok(Object.isFrozen(validated));
  assert.ok(Object.isFrozen(validated.objectives));

  const unverified = validBackendResult(plan);
  unverified.objectives[1].verified = false;
  const c = cause(() => validatePhaseResult(unverified, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'UNVERIFIED_OBJECTIVES');
  assert.equal(c.path, 'objectives');
  assert.deepEqual(c.unverified, ['api-tests']);

  // But FAILED or BLOCKED status can have unverified objectives as long as all phase objectives are accounted for
  const failed = validBackendResult(plan);
  failed.status = 'FAILED';
  failed.objectives[1].verified = false;
  const validatedFailed = validatePhaseResult(failed, { plan });
  assert.equal(validatedFailed.status, 'FAILED');
});

test('validatePhaseResult enforces record limits', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());

  const result = validBackendResult(plan);
  result.changed_files = Array.from({ length: 201 }, (_, i) => ({ path: `src/f${i}.js`, sha256: '0'.repeat(64) }));
  const cFiles = cause(() => validatePhaseResult(result, { plan }));
  assert.equal(cFiles.code, 'PHASE_RESULT_INVALID');
  assert.equal(cFiles.reason, 'COUNT');
  assert.equal(cFiles.path, 'changed_files');

  const resultDec = validBackendResult(plan);
  resultDec.decisions = [{ text: 'x'.repeat(201), source: 'supervisor' }];
  const cDec = cause(() => validatePhaseResult(resultDec, { plan }));
  assert.equal(cDec.code, 'PHASE_RESULT_INVALID');
  assert.equal(cDec.reason, 'TOO_LONG');
  assert.equal(cDec.path, 'decisions[0].text');

  const resultFindings = validBackendResult(plan);
  resultFindings.open_findings = Array.from({ length: 21 }, (_, i) => ({ file: `src/finding_${i}.js`, problem: 'prob' }));
  const cFindings = cause(() => validatePhaseResult(resultFindings, { plan }));
  assert.equal(cFindings.code, 'PHASE_RESULT_INVALID');
  assert.equal(cFindings.reason, 'COUNT');
  assert.equal(cFindings.path, 'open_findings');
});

test('validatePhaseResult requires plan and rejects unknown phase_id', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);

  // Missing plan option
  const cNoPlan = cause(() => validatePhaseResult(res));
  assert.equal(cNoPlan.code, 'PHASE_RESULT_INVALID');
  assert.equal(cNoPlan.reason, 'PLAN_REQUIRED');
  assert.equal(cNoPlan.path, 'plan');

  // phase_id not in plan
  const resUnknown = validBackendResult(plan);
  resUnknown.phase_id = 'unknown-phase';
  const cUnknown = cause(() => validatePhaseResult(resUnknown, { plan }));
  assert.equal(cUnknown.code, 'PHASE_RESULT_INVALID');
  assert.equal(cUnknown.reason, 'UNKNOWN_PHASE');
  assert.equal(cUnknown.path, 'phase_id');
});

test('Requirement 1: validatePhaseResult and buildContextPack enforce validated plan via WeakSet', () => {
  const rawPlan = validTwoPhasePlan();
  const resWithRawHash = {
    ...validBackendResult(),
    plan_sha256: phasedPlanHash(rawPlan),
  };

  // validatePhaseResult rejects raw unvalidated plan
  const cRawRes = cause(() => validatePhaseResult(resWithRawHash, { plan: rawPlan }));
  assert.equal(cRawRes.code, 'PHASE_RESULT_INVALID');
  assert.equal(cRawRes.reason, 'PLAN_NOT_VALIDATED');
  assert.equal(cRawRes.path, 'plan');

  // buildContextPack rejects raw unvalidated plan
  const cRawPack = cause(() => buildContextPack({
    plan: rawPlan,
    phaseId: 'frontend',
    results: new Map(),
  }));
  assert.equal(cRawPack.code, 'BUILD_CONTEXT_PACK_INVALID');
  assert.equal(cRawPack.reason, 'PLAN_NOT_VALIDATED');
  assert.equal(cRawPack.path, 'plan');

  // structuredClone of a validated plan produces a new object NOT in the WeakSet
  const validatedPlan = validatePhasedPlan(validTwoPhasePlan());
  const clonedPlan = structuredClone(validatedPlan);

  const cCloneRes = cause(() => validatePhaseResult(validBackendResult(validatedPlan), { plan: clonedPlan }));
  assert.equal(cCloneRes.code, 'PHASE_RESULT_INVALID');
  assert.equal(cCloneRes.reason, 'PLAN_NOT_VALIDATED');
  assert.equal(cCloneRes.path, 'plan');

  const cClonePack = cause(() => buildContextPack({
    plan: clonedPlan,
    phaseId: 'frontend',
    results: new Map(),
  }));
  assert.equal(cClonePack.code, 'BUILD_CONTEXT_PACK_INVALID');
  assert.equal(cClonePack.reason, 'PLAN_NOT_VALIDATED');
  assert.equal(cClonePack.path, 'plan');

  // PLAN_REQUIRED when plan is omitted entirely
  const cNoPlanRes = cause(() => validatePhaseResult(validBackendResult(validatedPlan)));
  assert.equal(cNoPlanRes.code, 'PHASE_RESULT_INVALID');
  assert.equal(cNoPlanRes.reason, 'PLAN_REQUIRED');
  assert.equal(cNoPlanRes.path, 'plan');

  const cNoPlanPack = cause(() => buildContextPack({
    phaseId: 'frontend',
    results: new Map(),
  }));
  assert.equal(cNoPlanPack.code, 'BUILD_CONTEXT_PACK_INVALID');
  assert.equal(cNoPlanPack.reason, 'PLAN_REQUIRED');
  assert.equal(cNoPlanPack.path, 'plan');
});

test('Case 1: validatePhaseResult rejects VERIFIED result missing an objective from the plan', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  // Backend phase in plan defines ['api-file', 'api-tests']. Omit 'api-tests'.
  res.objectives = [res.objectives[0]];
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'OBJECTIVES_MISMATCH');
  assert.equal(c.path, 'objectives');
  assert.deepEqual(c.missing, ['api-tests']);
  assert.deepEqual(c.unexpected, []);
  assert.deepEqual(c.duplicate, []);
});

test('Case 2: validatePhaseResult rejects VERIFIED result with duplicate objective', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  // Repeat 'api-file' objective
  res.objectives = [res.objectives[0], res.objectives[0], res.objectives[1]];
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'OBJECTIVES_MISMATCH');
  assert.equal(c.path, 'objectives');
  assert.deepEqual(c.missing, []);
  assert.deepEqual(c.unexpected, []);
  assert.deepEqual(c.duplicate, ['api-file']);
});

test('Case 3: validatePhaseResult rejects VERIFIED result with objective not in plan', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  // Add objective 'extra-obj' which does not exist in backend phase
  res.objectives.push({
    id: 'extra-obj',
    verified: true,
    evidence: { kind: 'file_check', detail: 'found' },
  });
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'OBJECTIVES_MISMATCH');
  assert.equal(c.path, 'objectives');
  assert.deepEqual(c.missing, []);
  assert.deepEqual(c.unexpected, ['extra-obj']);
  assert.deepEqual(c.duplicate, []);
});

test('Case 4: validatePhaseResult rejects result with plan_sha256 mismatch', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  res.plan_sha256 = '0'.repeat(64);
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'PLAN_SHA_MISMATCH');
  assert.equal(c.path, 'plan_sha256');
  assert.equal(c.expected, phasedPlanHash(plan));
  assert.equal(c.actual, '0'.repeat(64));
});

test('Case 5: buildContextPack rejects raw unvalidated object { status: "VERIFIED" }', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const rawResult = { status: 'VERIFIED' };
  const c = cause(() => buildContextPack({
    plan,
    phaseId: 'frontend',
    results: { backend: rawResult },
  }));
  assert.equal(c.code, 'PHASE_CONTEXT_UNVERIFIED');
  assert.equal(c.phase, 'backend');
  assert.equal(c.reason, 'UNVERIFIED_PHASE');
  assert.equal(c.path, 'context.from_phases');
});

test('Case 6: buildContextPack rejects result of another phase under dependency key', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  // Create a result for 'frontend' phase and place it under key 'backend'
  const frontendResult = {
    phase_id: 'frontend',
    status: 'VERIFIED',
    candidate_sha: 'a'.repeat(40),
    plan_sha256: phasedPlanHash(plan),
    changed_files: [{ path: 'src/ui.js', sha256: '3'.repeat(64) }],
    interfaces: [],
    decisions: [],
    open_findings: [],
    objectives: [
      { id: 'ui-file', verified: true, evidence: { kind: 'file_check', detail: 'found' } },
      { id: 'backend-regression', verified: true, evidence: { kind: 'test_run', detail: 'pass' } },
    ],
  };
  const c = cause(() => buildContextPack({
    plan,
    phaseId: 'frontend',
    results: { backend: frontendResult },
  }));
  assert.equal(c.code, 'PHASE_CONTEXT_UNVERIFIED');
  assert.equal(c.phase, 'backend');
  assert.equal(c.reason, 'PHASE_ID_MISMATCH');
  assert.equal(c.path, 'context.from_phases');
  assert.equal(c.expected, 'backend');
  assert.equal(c.actual, 'frontend');
});

test('Case 7: buildContextPack rejects unexpected maxBytes parameter with UNEXPECTED_KEYS', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const backendRes = validatePhaseResult(validBackendResult(plan), { plan });
  const c = cause(() => buildContextPack({
    plan,
    phaseId: 'frontend',
    results: { backend: backendRes },
    maxBytes: 1100,
  }));
  assert.equal(c.code, 'BUILD_CONTEXT_PACK_INVALID');
  assert.equal(c.reason, 'UNEXPECTED_KEYS');
  assert.equal(c.path, '$');
  assert.deepEqual(c.keys, ['maxBytes']);
});

test('Rule 3.1: validatePhaseResult rejects open_findings with invalid path', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  res.open_findings = [{ file: '../../etc/passwd', problem: 'sensitive file leak' }];
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'INVALID_PATH');
  assert.equal(c.path, 'open_findings[0].file');
  assert.equal(c.value, '../../etc/passwd');
});

test('Rule 3.2: validatePhaseResult rejects duplicate path in changed_files', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  res.changed_files = [
    { path: 'src/api.js', sha256: '1'.repeat(64) },
    { path: 'src/api.js', sha256: '2'.repeat(64) },
  ];
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'DUPLICATE_PATH');
  assert.equal(c.path, 'changed_files[1].path');
  assert.equal(c.value, 'src/api.js');
});

test('Rule 3.3: validatePhaseResult rejects evidence.detail that is not a 1-500 char string without control characters', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());

  // Non-string
  const resNonString = validBackendResult(plan);
  resNonString.objectives[0].evidence.detail = 123;
  const cNonString = cause(() => validatePhaseResult(resNonString, { plan }));
  assert.equal(cNonString.code, 'PHASE_RESULT_INVALID');
  assert.equal(cNonString.reason, 'EVIDENCE_DETAIL');
  assert.equal(cNonString.path, 'objectives[0].evidence.detail');

  // Empty string
  const resEmpty = validBackendResult(plan);
  resEmpty.objectives[0].evidence.detail = '';
  const cEmpty = cause(() => validatePhaseResult(resEmpty, { plan }));
  assert.equal(cEmpty.code, 'PHASE_RESULT_INVALID');
  assert.equal(cEmpty.reason, 'EVIDENCE_DETAIL');
  assert.equal(cEmpty.path, 'objectives[0].evidence.detail');

  // Too long (> 500 chars)
  const resTooLong = validBackendResult(plan);
  resTooLong.objectives[0].evidence.detail = 'x'.repeat(501);
  const cTooLong = cause(() => validatePhaseResult(resTooLong, { plan }));
  assert.equal(cTooLong.code, 'PHASE_RESULT_INVALID');
  assert.equal(cTooLong.reason, 'EVIDENCE_DETAIL');
  assert.equal(cTooLong.path, 'objectives[0].evidence.detail');

  // Control characters
  const resCtrl = validBackendResult(plan);
  resCtrl.objectives[0].evidence.detail = 'valid\x00detail';
  const cCtrl = cause(() => validatePhaseResult(resCtrl, { plan }));
  assert.equal(cCtrl.code, 'PHASE_RESULT_INVALID');
  assert.equal(cCtrl.reason, 'EVIDENCE_DETAIL');
  assert.equal(cCtrl.path, 'objectives[0].evidence.detail');
});

test('Rule 3.4: validatePhaseResult rejects VERIFIED result with changed_files outside phase write_scope', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res = validBackendResult(plan);
  // Phase 'backend' write_scope has ['src/api.js', 'tests/api.test.js']. 'src/ui.js' is out of scope for backend.
  res.changed_files = [
    { path: 'src/api.js', sha256: '1'.repeat(64) },
    { path: 'src/ui.js', sha256: '2'.repeat(64) },
  ];
  const c = cause(() => validatePhaseResult(res, { plan }));
  assert.equal(c.code, 'PHASE_RESULT_INVALID');
  assert.equal(c.reason, 'OUT_OF_SCOPE');
  assert.equal(c.path, 'changed_files[1].path');
  assert.equal(c.file, 'src/ui.js');

  // But FAILED or BLOCKED status permits out-of-scope files
  res.status = 'FAILED';
  res.objectives[1].verified = false;
  const validatedFailed = validatePhaseResult(res, { plan });
  assert.equal(validatedFailed.status, 'FAILED');
});

test('buildContextPack: includes only requested phases and sections', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const backendRes = validatePhaseResult(validBackendResult(plan), { plan });
  const results = new Map([['backend', backendRes]]);

  const { pack } = buildContextPack({ plan, phaseId: 'frontend', results });
  assert.equal(pack.phase_id, 'frontend');
  assert.deepEqual(pack.from_phases, ['backend']);
  // Frontend requests include: ['changed_files', 'interfaces']
  assert.ok(Array.isArray(pack.changed_files));
  assert.ok(Array.isArray(pack.interfaces));
  assert.equal(pack.decisions, undefined);
  assert.equal(pack.open_findings, undefined);
  assert.equal(pack.changed_files.length, 2);
  assert.equal(pack.interfaces.length, 1);
});

test('buildContextPack: rejects unverified or missing phase with PHASE_CONTEXT_UNVERIFIED', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());

  // Missing result
  assert.throws(
    () => buildContextPack({ plan, phaseId: 'frontend', results: new Map() }),
    err => err.message === 'PHASE_CONTEXT_UNVERIFIED' && err.phase === 'backend'
  );

  // Result not VERIFIED (e.g. FAILED)
  const failedRes = validBackendResult(plan);
  failedRes.status = 'FAILED';
  failedRes.objectives[1].verified = false;
  const results = new Map([['backend', validatePhaseResult(failedRes, { plan })]]);

  assert.throws(
    () => buildContextPack({ plan, phaseId: 'frontend', results }),
    err => err.message === 'PHASE_CONTEXT_UNVERIFIED' && err.phase === 'backend'
  );
});

test('buildContextPack: is deterministic across permuted inputs', () => {
  const plan = validatePhasedPlan(validTwoPhasePlan());
  const res1 = validBackendResult(plan);
  const res2 = validBackendResult(plan);
  // Permute order of files and interfaces in res2
  res2.changed_files = [res1.changed_files[1], res1.changed_files[0]];
  res2.interfaces = [{ path: 'src/api.js', exports: ['login', 'getUser'] }]; // unsorted exports

  const r1 = buildContextPack({ plan, phaseId: 'frontend', results: { backend: validatePhaseResult(res1, { plan }) } });
  const r2 = buildContextPack({ plan, phaseId: 'frontend', results: new Map([['backend', validatePhaseResult(res2, { plan })]]) });

  assert.equal(r1.sha256, r2.sha256);
  assert.equal(r1.bytes, r2.bytes);
  assert.deepEqual(r1.pack, r2.pack);
});

test('buildContextPack: marks decisions as non-authoritative and engine provenance on files/interfaces', () => {
  const plan = validTwoPhasePlan();
  plan.phases[1].context.include = ['changed_files', 'interfaces', 'decisions'];
  const validatedPlan = validatePhasedPlan(plan);
  const backendRes = validatePhaseResult(validBackendResult(validatedPlan), { plan: validatedPlan });

  const { pack } = buildContextPack({ plan: validatedPlan, phaseId: 'frontend', results: { backend: backendRes } });

  assert.equal(pack.changed_files[0].provenance, 'engine');
  assert.equal(pack.interfaces[0].provenance, 'engine');
  assert.equal(pack.decisions[0].non_authoritative, true);
  assert.equal(pack.decisions[0].source, 'supervisor');
  assert.equal(pack.decisions[1].non_authoritative, true);
  assert.equal(pack.decisions[1].source, 'auditor');
});

test('buildContextPack: truncates in fixed cascade order without cutting items in half using valid plans', () => {
  const filePaths = Array.from({ length: 12 }, (_, i) => `src/file_${String(i).padStart(2, '0')}.js`);

  function makeTruncationPlan(maxBytes) {
    const raw = validTwoPhasePlan();
    raw.phases[0].assignments = [
      { id: 'backend-impl', agent: 'codex', write_scope: filePaths },
      { id: 'backend-tests', agent: 'antigravity', write_scope: ['tests/api.test.js'] },
    ];
    raw.phases[0].objectives = [
      { id: 'api-file', statement: 'API module exists in candidate', verification: { kind: 'file_in_candidate', path: filePaths[0] } },
      { id: 'api-tests', statement: 'API test file passes', verification: { kind: 'test_file', path: 'tests/api.test.js' } },
    ];
    raw.phases[1].context.include = ['changed_files', 'interfaces', 'decisions', 'open_findings'];
    raw.phases[1].context.max_bytes = maxBytes;
    return validatePhasedPlan(raw);
  }

  // Construct a large payload (12 items in each section)
  const changed_files = filePaths.map((path, i) => ({
    path,
    sha256: String(i % 10).repeat(64),
  }));
  const interfaces = Array.from({ length: 12 }, (_, i) => ({
    path: `src/interface_${String(i).padStart(2, '0')}.js`,
    exports: ['mutate', 'query', 'subscribe'],
  }));
  const open_findings = Array.from({ length: 12 }, (_, i) => ({
    file: `src/finding_${String(i).padStart(2, '0')}.js`,
    problem: `Unchecked edge case description ${i}: ${'w'.repeat(80)}`,
  }));
  const decisions = Array.from({ length: 12 }, (_, i) => ({
    text: `Architectural decision ${i}: ${'z'.repeat(120)}`,
    source: 'supervisor',
  }));

  const buildPayloadForPlan = plan => ({
    phase_id: 'backend',
    status: 'VERIFIED',
    candidate_sha: 'a'.repeat(40),
    plan_sha256: phasedPlanHash(plan),
    changed_files,
    interfaces,
    decisions,
    open_findings,
    objectives: [
      { id: 'api-file', verified: true, evidence: { kind: 'file_check', detail: 'found' } },
      { id: 'api-tests', verified: true, evidence: { kind: 'test_run', detail: 'pass 2/2' } },
    ],
  });

  // Scenario 1: Moderate size limit (6500) trims decisions only (decisions trimmed first)
  const plan6500 = makeTruncationPlan(6500);
  const res6500 = validatePhaseResult(buildPayloadForPlan(plan6500), { plan: plan6500 });
  const r1 = buildContextPack({ plan: plan6500, phaseId: 'frontend', results: { backend: res6500 } });

  assert.equal(r1.truncated, true);
  assert.equal(r1.pack.truncated, true);
  assert.ok(r1.bytes <= 6500);
  assert.ok(r1.pack.omitted.decisions > 0);
  assert.equal(r1.pack.omitted.open_findings, 0);
  assert.equal(r1.pack.omitted.interfaces, 0);
  assert.equal(r1.pack.omitted.changed_files, 0);

  // Verify elements are intact and not cut in half
  for (const d of r1.pack.decisions) {
    assert.ok(typeof d.text === 'string' && d.text.startsWith('Architectural decision'));
    assert.equal(d.non_authoritative, true);
  }

  // Scenario 2: Tighter limit (4200) trims all decisions and trims open_findings second
  const plan4200 = makeTruncationPlan(4200);
  const res4200 = validatePhaseResult(buildPayloadForPlan(plan4200), { plan: plan4200 });
  const r2 = buildContextPack({ plan: plan4200, phaseId: 'frontend', results: { backend: res4200 } });

  assert.equal(r2.truncated, true);
  assert.ok(r2.bytes <= 4200);
  assert.equal(r2.pack.omitted.decisions, 12); // all decisions trimmed
  assert.ok(r2.pack.omitted.open_findings > 0); // open findings trimmed next
  assert.equal(r2.pack.omitted.interfaces, 0);
  assert.equal(r2.pack.omitted.changed_files, 0);

  // Scenario 3: Extremely tight limit (2500) trims decisions, open_findings, and interfaces third
  const plan2500 = makeTruncationPlan(2500);
  const res2500 = validatePhaseResult(buildPayloadForPlan(plan2500), { plan: plan2500 });
  const r3 = buildContextPack({ plan: plan2500, phaseId: 'frontend', results: { backend: res2500 } });

  assert.equal(r3.truncated, true);
  assert.ok(r3.bytes <= 2500);
  assert.equal(r3.pack.omitted.decisions, 12);
  assert.equal(r3.pack.omitted.open_findings, 12);
  assert.ok(r3.pack.omitted.interfaces > 0); // interfaces trimmed third
  assert.equal(r3.pack.omitted.changed_files, 0);

  // Scenario 4: Minimum valid limit (1024) trims interfaces completely and trims changed_files last
  const plan1024 = makeTruncationPlan(1024);
  const res1024 = validatePhaseResult(buildPayloadForPlan(plan1024), { plan: plan1024 });
  const r4 = buildContextPack({ plan: plan1024, phaseId: 'frontend', results: { backend: res1024 } });

  assert.equal(r4.truncated, true);
  assert.ok(r4.bytes <= 1024);
  assert.equal(r4.pack.omitted.decisions, 12);
  assert.equal(r4.pack.omitted.open_findings, 12);
  assert.equal(r4.pack.omitted.interfaces, 12);
  assert.ok(r4.pack.omitted.changed_files > 0); // changed_files trimmed last
});
