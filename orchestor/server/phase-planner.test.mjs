import test from 'node:test';
import assert from 'node:assert/strict';
import {
  validatePlannerPolicy,
  phasedPlannerSchema,
  phasedPlannerPrompt,
  parsePhasedPlanProposal,
  MAX_PROPOSAL_BYTES,
  MAX_PROMPT_FILES,
} from './phase-planner.mjs';
import { buildContextPack, phasedPlanHash, validatePhasedPlan } from './phased-plan.mjs';
import { validPhasedPath } from './mission-orchestration.mjs';

function makeValidPolicy() {
  return {
    implementers: ['codex', 'antigravity'],
    test_contract: 'npm test (node --test)',
    max_total_invocations: 20,
    timeout_per_invocation_ms: 120_000,
    max_phases: 4,
    max_repairs: 1,
    allowed_prefixes: ['src/', 'tests/'],
  };
}

function makeValidProposal() {
  return {
    modulos: [],
    phases: [
      {
        id: 'phase-backend',
        title: 'Backend Database Core',
        depends_on: [],
        assignments: [
          {
            id: 'assign-backend',
            agent: 'codex',
            write_scope: ['src/db.js', 'tests/db.test.js'],
          },
        ],
        objectives: [
          {
            id: 'obj-backend-tests',
            statement: 'All database unit tests must pass',
            verification: {
              kind: 'test_file',
              path: 'tests/db.test.js',
            },
          },
        ],
        limits: {
          max_repairs: 1,
        },
        context: {
          from_phases: [],
          include: ['changed_files', 'interfaces'],
          max_bytes: 4096,
        },
      },
      {
        id: 'phase-frontend',
        title: 'Frontend Client Interfaces',
        depends_on: ['phase-backend'],
        assignments: [
          {
            id: 'assign-frontend',
            agent: 'antigravity',
            write_scope: ['src/ui.js'],
          },
        ],
        objectives: [
          {
            id: 'obj-ui-exists',
            statement: 'Frontend UI file exists in candidate',
            verification: {
              kind: 'file_in_candidate',
              path: 'src/ui.js',
            },
          },
        ],
        limits: {
          max_repairs: 1,
        },
        context: {
          from_phases: ['phase-backend'],
          include: ['changed_files', 'interfaces', 'decisions'],
          max_bytes: 4096,
        },
      },
    ],
  };
}

/** Schema helpers matching mission-orchestration test patterns */
function closedObjects(schema, path = '$') {
  if (schema.type === 'object') {
    const isClosed = schema.additionalProperties === false &&
      [...schema.required].sort().join() === Object.keys(schema.properties).sort().join();
    return [
      [path, isClosed],
      ...Object.entries(schema.properties).flatMap(([key, item]) => closedObjects(item, `${path}.${key}`)),
    ];
  }
  if (schema.type === 'array') {
    return closedObjects(schema.items, `${path}[]`);
  }
  return [];
}

function typeOf(val) {
  if (val === null) return 'null';
  if (Array.isArray(val)) return 'array';
  return typeof val;
}

function schemaViolations(schema, value, path = '$') {
  if (schema.type === 'integer') {
    if (!Number.isInteger(value)) return [`${path}: expected integer`];
  } else if (schema.type && typeOf(value) !== schema.type) {
    return [`${path}: expected ${schema.type}`];
  }
  if (schema.enum && !schema.enum.includes(value)) return [`${path}: not in enum`];
  if (schema.minLength !== undefined && value.length < schema.minLength) return [`${path}: too short`];
  if (schema.maxLength !== undefined && value.length > schema.maxLength) return [`${path}: too long`];
  if (schema.pattern && !new RegExp(schema.pattern).test(value)) return [`${path}: pattern`];
  if (schema.minimum !== undefined && value < schema.minimum) return [`${path}: too small`];
  if (schema.maximum !== undefined && value > schema.maximum) return [`${path}: too large`];
  if (schema.type === 'array') {
    if (schema.minItems !== undefined && value.length < schema.minItems) return [`${path}: too few`];
    if (schema.maxItems !== undefined && value.length > schema.maxItems) return [`${path}: too many`];
    if (schema.uniqueItems && new Set(value.map(item => JSON.stringify(item))).size !== value.length) return [`${path}: duplicates`];
    return value.flatMap((item, index) => schemaViolations(schema.items, item, `${path}[${index}]`));
  }
  if (schema.type !== 'object') return [];
  const out = (schema.required ?? []).filter(key => !Object.hasOwn(value, key)).map(key => `${path}.${key}: required`);
  for (const [key, item] of Object.entries(value)) {
    if (schema.properties?.[key]) out.push(...schemaViolations(schema.properties[key], item, `${path}.${key}`));
    else if (schema.additionalProperties === false) out.push(`${path}.${key}: unexpected key`);
  }
  return out;
}

// ---------------------------------------------------------------------------
// 1. Marca de política validada (WeakSet)
// ---------------------------------------------------------------------------

test('1. Policy validation brand: phasedPlannerSchema, phasedPlannerPrompt, parsePhasedPlanProposal reject raw policy, structuredClone, and Proxy with POLICY_NOT_VALIDATED', () => {
  const rawPolicy = makeValidPolicy();
  const validPolicy = validatePlannerPolicy(rawPolicy);
  const clonedPolicy = structuredClone(validPolicy);
  const proxiedPolicy = new Proxy(validPolicy, {});
  const validProposalJson = JSON.stringify(makeValidProposal());
  const objective = 'Valid operator objective';
  const files = ['src/app.js'];

  const testPolicyRejection = (policyVariant, description) => {
    // 1. phasedPlannerSchema
    assert.throws(
      () => phasedPlannerSchema(policyVariant),
      err => {
        assert.equal(err.message, 'PLANNER_POLICY_INVALID', `phasedPlannerSchema should reject ${description}`);
        assert.equal(err.detail.reason, 'POLICY_NOT_VALIDATED');
        assert.equal(err.detail.path, 'policy');
        return true;
      }
    );

    // 2. phasedPlannerPrompt
    assert.throws(
      () => phasedPlannerPrompt({ objective, files, policy: policyVariant }),
      err => {
        assert.equal(err.message, 'PLANNER_POLICY_INVALID', `phasedPlannerPrompt should reject ${description}`);
        assert.equal(err.detail.reason, 'POLICY_NOT_VALIDATED');
        assert.equal(err.detail.path, 'policy');
        return true;
      }
    );

    // 3. parsePhasedPlanProposal
    assert.throws(
      () => parsePhasedPlanProposal(validProposalJson, { objective, policy: policyVariant }),
      err => {
        assert.equal(err.message, 'PLANNER_POLICY_INVALID', `parsePhasedPlanProposal should reject ${description}`);
        assert.equal(err.detail.reason, 'POLICY_NOT_VALIDATED');
        assert.equal(err.detail.path, 'policy');
        return true;
      }
    );
  };

  testPolicyRejection(rawPolicy, 'raw policy');
  testPolicyRejection(clonedPolicy, 'structuredClone of valid policy');
  testPolicyRejection(proxiedPolicy, 'Proxy of valid policy');
  testPolicyRejection(null, 'null policy');
  testPolicyRejection(undefined, 'undefined policy');
});

// ---------------------------------------------------------------------------
// 2. validatePlannerPolicy tests
// ---------------------------------------------------------------------------

test('validatePlannerPolicy accepts valid operator policy and freezes result', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  assert.deepEqual(policy.implementers, ['codex', 'antigravity']);
  assert.equal(policy.test_contract, 'npm test (node --test)');
  assert.equal(policy.max_total_invocations, 20);
  assert.equal(policy.timeout_per_invocation_ms, 120_000);
  assert.equal(policy.max_phases, 4);
  assert.equal(policy.max_repairs, 1);
  assert.deepEqual(policy.allowed_prefixes, ['src/', 'tests/']);
  assert.ok(Object.isFrozen(policy));
  assert.ok(Object.isFrozen(policy.implementers));
  assert.ok(Object.isFrozen(policy.allowed_prefixes));
});

test('phase supervisor and audit context policy are validated with stable defaults', () => {
  const defaults = validatePlannerPolicy(makeValidPolicy());
  assert.equal(defaults.phase_supervisor, 'model');
  assert.deepEqual(defaults.audit_context, { max_file_bytes: 24 * 1024, max_total_bytes: 96 * 1024 });
  const derived = validatePlannerPolicy({ ...makeValidPolicy(), phase_supervisor: 'derived', audit_context: { max_file_bytes: 4096, max_total_bytes: 8192 } });
  assert.equal(derived.phase_supervisor, 'derived');
  assert.deepEqual(derived.audit_context, { max_file_bytes: 4096, max_total_bytes: 8192 });
  assert.ok(Object.isFrozen(derived.audit_context));
  for (const phase_supervisor of ['other', null]) assert.throws(() => validatePlannerPolicy({ ...makeValidPolicy(), phase_supervisor }), { message: 'PLANNER_POLICY_INVALID' });
  for (const audit_context of [{ max_file_bytes: 0, max_total_bytes: 2 }, { max_file_bytes: 1, max_total_bytes: 4 * 1024 * 1024 + 1 }, { max_file_bytes: 1 }, { max_file_bytes: 1, max_total_bytes: 2, extra: true }])
    assert.throws(() => validatePlannerPolicy({ ...makeValidPolicy(), audit_context }), { message: 'PLANNER_POLICY_INVALID' });
});

test('validatePlannerPolicy rejects missing or unexpected keys', () => {
  const missing = makeValidPolicy();
  delete missing.max_repairs;
  assert.throws(
    () => validatePlannerPolicy(missing),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'MISSING_KEYS');
      assert.deepEqual(err.detail.keys, ['max_repairs']);
      return true;
    }
  );

  const unexpected = makeValidPolicy();
  unexpected.extra_setting = true;
  assert.throws(
    () => validatePlannerPolicy(unexpected),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'UNEXPECTED_KEYS');
      assert.deepEqual(err.detail.keys, ['extra_setting']);
      return true;
    }
  );
});

test('validatePlannerPolicy validates implementers', () => {
  const empty = makeValidPolicy();
  empty.implementers = [];
  assert.throws(
    () => validatePlannerPolicy(empty),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'IMPLEMENTERS');
      assert.equal(err.detail.path, 'implementers');
      return true;
    }
  );

  const unknown = makeValidPolicy();
  unknown.implementers = ['codex', 'rogue-bot'];
  assert.throws(
    () => validatePlannerPolicy(unknown),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'UNKNOWN_IMPLEMENTER');
      assert.equal(err.detail.path, 'implementers[1]');
      return true;
    }
  );

  const duplicate = makeValidPolicy();
  duplicate.implementers = ['codex', 'codex'];
  assert.throws(
    () => validatePlannerPolicy(duplicate),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'DUPLICATE_IMPLEMENTER');
      assert.equal(err.detail.path, 'implementers[1]');
      return true;
    }
  );
});

test('validatePlannerPolicy validates test_contract, invocations, timeout, phases and repairs bounds', () => {
  const badContract = makeValidPolicy();
  badContract.test_contract = 'custom-runner';
  assert.throws(
    () => validatePlannerPolicy(badContract),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'UNKNOWN_TEST_CONTRACT');
      assert.equal(err.detail.path, 'test_contract');
      return true;
    }
  );

  const badInvocations = makeValidPolicy();
  badInvocations.max_total_invocations = 61;
  assert.throws(
    () => validatePlannerPolicy(badInvocations),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'MAX_TOTAL_INVOCATIONS');
      assert.equal(err.detail.path, 'max_total_invocations');
      return true;
    }
  );

  const badTimeout = makeValidPolicy();
  badTimeout.timeout_per_invocation_ms = 50_000;
  assert.throws(
    () => validatePlannerPolicy(badTimeout),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'TIMEOUT');
      assert.equal(err.detail.path, 'timeout_per_invocation_ms');
      return true;
    }
  );

  const badPhases = makeValidPolicy();
  badPhases.max_phases = 7;
  assert.throws(
    () => validatePlannerPolicy(badPhases),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'MAX_PHASES');
      assert.equal(err.detail.path, 'max_phases');
      return true;
    }
  );

  const badRepairs = makeValidPolicy();
  badRepairs.max_repairs = 3; // MAX_REPAIRS is 2
  assert.throws(
    () => validatePlannerPolicy(badRepairs),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'MAX_REPAIRS');
      assert.equal(err.detail.path, 'max_repairs');
      return true;
    }
  );
});

test('validatePlannerPolicy validates allowed_prefixes', () => {
  const emptyPrefixes = makeValidPolicy();
  emptyPrefixes.allowed_prefixes = [];
  assert.throws(
    () => validatePlannerPolicy(emptyPrefixes),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'ALLOWED_PREFIXES');
      assert.equal(err.detail.path, 'allowed_prefixes');
      return true;
    }
  );

  const traversalPrefix = makeValidPolicy();
  traversalPrefix.allowed_prefixes = ['src/', '../secret/'];
  assert.throws(
    () => validatePlannerPolicy(traversalPrefix),
    err => {
      assert.equal(err.message, 'PLANNER_POLICY_INVALID');
      assert.equal(err.detail.reason, 'INVALID_PREFIX');
      assert.equal(err.detail.path, 'allowed_prefixes[1]');
      return true;
    }
  );
});

test('validatePlannerPolicy accepts only explicit boolean imported error-memory policy', () => {
  assert.equal(validatePlannerPolicy({ ...makeValidPolicy(), error_memory: { allow_imported: true } }).error_memory.allow_imported, true);
  for (const error_memory of [{ allow_imported: 'true' }, {}, { allow_imported: false, extra: true }, true]) {
    assert.throws(() => validatePlannerPolicy({ ...makeValidPolicy(), error_memory }), { message: 'PLANNER_POLICY_INVALID' });
  }
});

// ---------------------------------------------------------------------------
// 6.a: Valid 2-phase proposal -> plan accepted by buildContextPack, stable hash
// ---------------------------------------------------------------------------

test('6.a: valid 2-phase proposal parses into validated plan accepted by buildContextPack with stable hash across formatting', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Implement deterministic database and UI phases';
  const proposalObj = makeValidProposal();

  const compactJson = JSON.stringify(proposalObj);
  const spacedJson = `  \n  ${JSON.stringify(proposalObj, null, 2)}  \n  `;

  const parsed1 = parsePhasedPlanProposal(compactJson, { objective, policy });
  const parsed2 = parsePhasedPlanProposal(spacedJson, { objective, policy });

  assert.equal(parsed1.plan_sha256, parsed2.plan_sha256);
  assert.equal(parsed1.plan.phases.length, 2);
  assert.equal(parsed1.plan.objective, objective);
  assert.equal(parsed1.plan.test_contract, policy.test_contract);
  assert.equal(parsed1.plan.limits.max_total_invocations, policy.max_total_invocations);

  // Verification that buildContextPack accepts the validated plan
  const backendResult = {
    phase_id: 'phase-backend',
    status: 'VERIFIED',
    candidate_sha: '1'.repeat(40),
    plan_sha256: parsed1.plan_sha256,
    changed_files: [{ path: 'src/db.js', sha256: 'a'.repeat(64) }],
    interfaces: [],
    decisions: [],
    open_findings: [],
    objectives: [
      {
        id: 'obj-backend-tests',
        verified: true,
        evidence: {
          kind: 'test_file',
          detail: 'all tests pass',
        },
      },
    ],
  };

  const packResult = buildContextPack({
    plan: parsed1.plan,
    phaseId: 'phase-frontend',
    results: { 'phase-backend': backendResult },
  });

  assert.equal(packResult.pack.phase_id, 'phase-frontend');
  assert.deepEqual(packResult.pack.from_phases, ['phase-backend']);
  assert.equal(packResult.truncated, false);
});

// ---------------------------------------------------------------------------
// 6.b: Supervisor attempts to set objective, limits, or test_contract -> UNEXPECTED_KEYS
// ---------------------------------------------------------------------------

test('6.b: supervisor attempt to set objective, limits or test_contract throws UNEXPECTED_KEYS', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Valid operator objective';

  const withObjective = { ...makeValidProposal(), objective: 'Malicious supervisor objective' };
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(withObjective), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'UNEXPECTED_KEYS');
      assert.equal(err.detail.path, '$');
      assert.deepEqual(err.detail.keys, ['objective']);
      return true;
    }
  );

  const withLimits = { ...makeValidProposal(), limits: { max_total_invocations: 10 } };
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(withLimits), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'UNEXPECTED_KEYS');
      assert.equal(err.detail.path, '$');
      assert.deepEqual(err.detail.keys, ['limits']);
      return true;
    }
  );

  const withContract = { ...makeValidProposal(), test_contract: 'node --test' };
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(withContract), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'UNEXPECTED_KEYS');
      assert.equal(err.detail.path, '$');
      assert.deepEqual(err.detail.keys, ['test_contract']);
      return true;
    }
  );

  const withSchema = { ...makeValidProposal(), schema: 'orchestor.phased-plan/v1' };
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(withSchema), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'UNEXPECTED_KEYS');
      assert.equal(err.detail.path, '$');
      assert.deepEqual(err.detail.keys, ['schema']);
      return true;
    }
  );
});

// ---------------------------------------------------------------------------
// 6.c & Requirement 2: Path outside allowed prefixes or escaping prefix ('src/../package.json')
// ---------------------------------------------------------------------------

test('6.c & Requirement 2: path starting with allowed prefix but escaping it via traversal is rejected with PATH_NOT_ALLOWED in write_scope and verification.path', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Valid operator objective';

  // Escaping prefix via traversal in write_scope: 'src/../package.json' starts with 'src/' but escapes it
  const propEscapeWriteScope = makeValidProposal();
  propEscapeWriteScope.phases[0].assignments[0].write_scope = ['src/../package.json'];
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propEscapeWriteScope), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PATH_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].assignments[0].write_scope[0]');
      assert.equal(err.detail.file, 'src/../package.json');
      return true;
    }
  );

  // Escaping prefix via traversal in verification.path: 'src/../package.json'
  const propEscapeVerification = makeValidProposal();
  propEscapeVerification.phases[0].objectives[0].verification.path = 'src/../package.json';
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propEscapeVerification), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PATH_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].objectives[0].verification.path');
      assert.equal(err.detail.file, 'src/../package.json');
      return true;
    }
  );

  // write_scope with direct traversal '../etc/passwd'
  const propTraversal = makeValidProposal();
  propTraversal.phases[0].assignments[0].write_scope = ['../etc/passwd'];
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propTraversal), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PATH_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].assignments[0].write_scope[0]');
      assert.equal(err.detail.file, '../etc/passwd');
      return true;
    }
  );

  // write_scope outside allowed prefixes
  const propOutside = makeValidProposal();
  propOutside.phases[0].assignments[0].write_scope = ['docs/architecture.md'];
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propOutside), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PATH_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].assignments[0].write_scope[0]');
      assert.equal(err.detail.file, 'docs/architecture.md');
      return true;
    }
  );

  // verification.path outside allowed prefixes
  const propBadVerification = makeValidProposal();
  propBadVerification.phases[0].objectives[0].verification.path = 'config/test.json';
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propBadVerification), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PATH_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].objectives[0].verification.path');
      assert.equal(err.detail.file, 'config/test.json');
      return true;
    }
  );
});

// ---------------------------------------------------------------------------
// 6.d: Disallowed agent, too many phases, repairs over policy
// ---------------------------------------------------------------------------

test('6.d: disallowed agent, too many phases, and repairs over policy are rejected', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Valid operator objective';

  // Disallowed agent
  const propBadAgent = makeValidProposal();
  propBadAgent.phases[0].assignments[0].agent = 'unauthorized-agent';
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propBadAgent), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'AGENT_NOT_ALLOWED');
      assert.equal(err.detail.path, 'phases[0].assignments[0].agent');
      assert.equal(err.detail.agent, 'unauthorized-agent');
      return true;
    }
  );

  // Too many phases (policy allows max 4)
  const propTooManyPhases = makeValidProposal();
  while (propTooManyPhases.phases.length < 5) {
    const idx = propTooManyPhases.phases.length + 1;
    propTooManyPhases.phases.push({
      id: `phase-${idx}`,
      title: `Phase ${idx}`,
      depends_on: ['phase-backend'],
      assignments: [{ id: `assign-${idx}`, agent: 'codex', write_scope: [`src/f${idx}.js`] }],
      objectives: [{ id: `obj-${idx}`, statement: 'test ok', verification: { kind: 'file_in_candidate', path: `src/f${idx}.js` } }],
      limits: { max_repairs: 1 },
      context: { from_phases: ['phase-backend'], include: ['changed_files'], max_bytes: 2048 },
    });
  }
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propTooManyPhases), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'TOO_MANY_PHASES');
      assert.equal(err.detail.path, 'phases');
      assert.equal(err.detail.max, 4);
      assert.equal(err.detail.actual, 5);
      return true;
    }
  );

  // Phase repairs exceeding policy (policy.max_repairs is 1, phase sets 2)
  const propRepairsOverPolicy = makeValidProposal();
  propRepairsOverPolicy.phases[0].limits.max_repairs = 2;
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propRepairsOverPolicy), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'REPAIRS_OVER_POLICY');
      assert.equal(err.detail.path, 'phases[0].limits.max_repairs');
      assert.equal(err.detail.max, 1);
      assert.equal(err.detail.actual, 2);
      return true;
    }
  );
});

// ---------------------------------------------------------------------------
// 6.e: Text formatting, code blocks, multiple objects, and byte limit
// ---------------------------------------------------------------------------

test('6.e: rejects markdown code blocks, multiple objects, text wrapping and text > 65536 bytes', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Valid operator objective';
  const validJson = JSON.stringify(makeValidProposal());

  // Markdown code block
  const markdownText = `\`\`\`json\n${validJson}\n\`\`\``;
  assert.throws(
    () => parsePhasedPlanProposal(markdownText, { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'NOT_JSON');
      assert.equal(err.detail.path, '$');
      return true;
    }
  );

  // Text before
  const textBefore = `Here is your requested plan:\n${validJson}`;
  assert.throws(
    () => parsePhasedPlanProposal(textBefore, { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'NOT_JSON');
      assert.equal(err.detail.path, '$');
      return true;
    }
  );

  // Text after
  const textAfter = `${validJson}\nI hope this meets requirements!`;
  assert.throws(
    () => parsePhasedPlanProposal(textAfter, { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'NOT_JSON');
      assert.equal(err.detail.path, '$');
      return true;
    }
  );

  // Multiple objects
  const multipleObjects = `${validJson} ${validJson}`;
  assert.throws(
    () => parsePhasedPlanProposal(multipleObjects, { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'NOT_JSON');
      assert.equal(err.detail.path, '$');
      return true;
    }
  );

  // Text exceeding 65536 bytes
  const oversizedText = ' '.repeat(MAX_PROPOSAL_BYTES + 1);
  assert.throws(
    () => parsePhasedPlanProposal(oversizedText, { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PAYLOAD_LIMIT');
      assert.equal(err.detail.path, '$');
      return true;
    }
  );
});

// ---------------------------------------------------------------------------
// 6.f: Proposal meeting schema but rejected by validatePhasedPlan -> PLAN_INVALID with cause
// ---------------------------------------------------------------------------

test('6.f: proposal meeting schema but rejected by validatePhasedPlan throws PLAN_INVALID with cause', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Valid operator objective';

  // Dependency cycle
  const propCycle = makeValidProposal();
  propCycle.phases[0].depends_on = ['phase-frontend']; // backend depends on frontend which depends on backend
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propCycle), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PLAN_INVALID');
      assert.equal(err.detail.path, 'phases');
      assert.equal(err.detail.cause?.reason, 'DEPENDENCY_CYCLE');
      return true;
    }
  );

  // Test out of scope
  const propTestOutOfScope = makeValidProposal();
  propTestOutOfScope.phases[0].objectives[0].verification.path = 'tests/unassigned.test.js';
  assert.throws(
    () => parsePhasedPlanProposal(JSON.stringify(propTestOutOfScope), { objective, policy }),
    err => {
      assert.equal(err.message, 'PHASED_PROPOSAL_INVALID');
      assert.equal(err.detail.reason, 'PLAN_INVALID');
      assert.equal(err.detail.cause?.reason, 'TEST_OUT_OF_SCOPE');
      return true;
    }
  );
});

// ---------------------------------------------------------------------------
// 6.g: Schema consistency and closed objects check
// ---------------------------------------------------------------------------

test('6.g: phasedPlannerSchema is closed at all levels, rejects extra keys, and validates proposal', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const schema = phasedPlannerSchema(policy);

  // 1. All object levels must be closed (additionalProperties: false and all properties required)
  const objectChecks = closedObjects(schema);
  assert.ok(objectChecks.length >= 6, 'expected schema to have at least 6 object levels');
  for (const [nodePath, isClosed] of objectChecks) {
    assert.ok(isClosed, `schema node at ${nodePath} must be closed`);
  }

  // 2. Proposal matches schema without violations
  const validProposal = makeValidProposal();
  const violations = schemaViolations(schema, validProposal);
  assert.deepEqual(violations, []);

  // 3. Extra key at any level violates schema
  const badRoot = { ...validProposal, rogue_root: 1 };
  assert.deepEqual(schemaViolations(schema, badRoot), ['$.rogue_root: unexpected key']);

  const badPhase = JSON.parse(JSON.stringify(validProposal));
  badPhase.phases[0].rogue_phase_prop = 'bad';
  assert.deepEqual(schemaViolations(schema, badPhase), ['$.phases[0].rogue_phase_prop: unexpected key']);

  const badAssignment = JSON.parse(JSON.stringify(validProposal));
  badAssignment.phases[0].assignments[0].rogue_assign = 123;
  assert.deepEqual(schemaViolations(schema, badAssignment), ['$.phases[0].assignments[0].rogue_assign: unexpected key']);

  const badLimits = JSON.parse(JSON.stringify(validProposal));
  badLimits.phases[0].limits.rogue_limit = 999;
  assert.deepEqual(schemaViolations(schema, badLimits), ['$.phases[0].limits.rogue_limit: unexpected key']);

  const badContext = JSON.parse(JSON.stringify(validProposal));
  badContext.phases[0].context.rogue_context = true;
  assert.deepEqual(schemaViolations(schema, badContext), ['$.phases[0].context.rogue_context: unexpected key']);

  // 4. Verifying agent enum adheres to policy implementers
  const badAgent = JSON.parse(JSON.stringify(validProposal));
  badAgent.phases[0].assignments[0].agent = 'not-in-enum';
  assert.deepEqual(schemaViolations(schema, badAgent), ['$.phases[0].assignments[0].agent: not in enum']);
});

// ---------------------------------------------------------------------------
// 6.h: phasedPlannerPrompt determinism and 400 files truncation
// ---------------------------------------------------------------------------

test('6.h: phasedPlannerPrompt is deterministic and truncates files list to 400', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const objective = 'Build deterministic planning orchestrator';
  const files500 = Array.from({ length: 500 }, (_, i) => `src/file-${String(i).padStart(3, '0')}.js`);

  const prompt1 = phasedPlannerPrompt({ objective, files: files500, policy });
  const prompt2 = phasedPlannerPrompt({ objective, files: files500, policy });

  // Determinism
  assert.equal(prompt1, prompt2);

  // Truncation check
  assert.ok(prompt1.includes('Repository files (400 listed, 100 omitted):'));
  assert.ok(prompt1.includes('- src/file-000.js'));
  assert.ok(prompt1.includes('- src/file-399.js'));
  assert.ok(!prompt1.includes('- src/file-400.js'));

  // Under limit (no omission note)
  const files50 = files500.slice(0, 50);
  const promptSmall = phasedPlannerPrompt({ objective, files: files50, policy });
  assert.ok(promptSmall.includes('Repository files (50 listed):'));
  assert.ok(!promptSmall.includes('omitted'));

  // Content requirements
  assert.ok(prompt1.includes(objective));
  assert.ok(prompt1.includes(policy.test_contract));
  assert.ok(prompt1.includes(`Maximum Phases Allowed: ${policy.max_phases}`));
  assert.ok(prompt1.includes('codex, antigravity'));
  assert.ok(prompt1.includes('src/, tests/'));
});

test('F8C: every local plan bound rejects one step over and is present in the planner schema', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const schema = phasedPlannerSchema(policy);
  const objective = 'Valid operator objective';
  const cases = [
    ['phase count lower', p => { p.phases = []; }],
    ['phase count upper', p => { p.phases = Array.from({ length: 5 }, () => p.phases[0]); }],
    ['phase id length', p => { p.phases[0].id = 'a'.repeat(42); }],
    ['phase id pattern', p => { p.phases[0].id = 'bad_id'; }],
    ['title length', p => { p.phases[0].title = 'x'.repeat(121); }],
    ['title control', p => { p.phases[0].title = 'bad\n title'; }],
    ['title blank', p => { p.phases[0].title = ' '; }],
    ['dependency duplicates', p => { p.phases[1].depends_on.push('phase-backend'); }],
    ['dependency count upper', p => { p.phases[1].depends_on = Array(4).fill('phase-backend'); }],
    ['assignment count lower', p => { p.phases[0].assignments = []; }],
    ['assignment count upper', p => { p.phases[0].assignments = Array.from({ length: 3 }, () => p.phases[0].assignments[0]); }],
    ['assignment id pattern', p => { p.phases[0].assignments[0].id = 'bad_id'; }],
    ['agent policy', p => { p.phases[0].assignments[0].agent = 'claude'; }],
    ['write scope count lower', p => { p.phases[0].assignments[0].write_scope = []; }],
    ['write scope count upper', p => { p.phases[0].assignments[0].write_scope = Array.from({ length: 13 }, (_, i) => `src/f${i}.js`); }],
    ['path length', p => { p.phases[0].assignments[0].write_scope[0] = `src/${'a'.repeat(197)}`; }],
    ['path traversal', p => { p.phases[0].assignments[0].write_scope[0] = 'src/../docs/file.md'; }],
    ['hidden path segment', p => { p.phases[0].assignments[0].write_scope[0] = 'src/.secret'; }],
    ['glob path', p => { p.phases[0].assignments[0].write_scope[0] = 'src/*.js'; }],
    ['path prefix', p => { p.phases[0].assignments[0].write_scope[0] = 'docs/file.md'; }],
    ['objective count lower', p => { p.phases[0].objectives = []; }],
    ['objective count upper', p => { p.phases[0].objectives = Array.from({ length: 9 }, () => p.phases[0].objectives[0]); }],
    ['objective id pattern', p => { p.phases[0].objectives[0].id = 'bad_id'; }],
    ['statement length', p => { p.phases[0].objectives[0].statement = 'x'.repeat(301); }],
    ['statement blank', p => { p.phases[0].objectives[0].statement = ' '; }],
    ['statement control', p => { p.phases[0].objectives[0].statement = 'bad\n statement'; }],
    ['verification kind', p => { p.phases[0].objectives[0].verification.kind = 'manual'; }],
    ['verification path prefix', p => { p.phases[0].objectives[0].verification.path = 'docs/check.md'; }],
    ['repairs lower', p => { p.phases[0].limits.max_repairs = -1; }],
    ['repairs policy upper', p => { p.phases[0].limits.max_repairs = 2; }],
    ['context include lower', p => { p.phases[0].context.include = []; }],
    ['context include duplicates', p => { p.phases[0].context.include.push('changed_files'); }],
    ['context include upper', p => { p.phases[0].context.include = Array(5).fill('changed_files'); }],
    ['context include enum', p => { p.phases[0].context.include = ['unknown']; }],
    ['context source count upper', p => { p.phases[1].context.from_phases = Array(4).fill('phase-backend'); }],
    ['context bytes lower', p => { p.phases[0].context.max_bytes = 1023; }],
    ['context bytes upper', p => { p.phases[0].context.max_bytes = 16385; }],
  ];
  for (const [name, mutate] of cases) {
    const proposal = makeValidProposal();
    mutate(proposal);
    assert.throws(() => parsePhasedPlanProposal(JSON.stringify(proposal), { objective, policy }), { message: 'PHASED_PROPOSAL_INVALID' }, `${name}: validator`);
    assert.ok(schemaViolations(schema, proposal).length, `${name}: schema`);
  }
});

test('F8C: global policy budget and allowed prefixes appear in schema or prompt', () => {
  const policy = validatePlannerPolicy({ ...makeValidPolicy(), max_total_invocations: 8 });
  const proposal = makeValidProposal();
  const accepted = parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Valid operator objective', policy });
  assert.deepEqual(accepted.computedBudgets, [5, 3]);
  const prompt = phasedPlannerPrompt({ objective: 'Valid operator objective', files: [], policy });
  assert.match(prompt, /engine computes each phase budget/);
  assert.equal(phasedPlannerSchema(policy).properties.phases.maxItems, policy.max_phases);
  assert.ok(phasedPlannerSchema(policy).properties.phases.items.properties.assignments.items.properties.write_scope.items.pattern.includes('src/'));
});

test('F8C: cross-phase rules rejected by validator are explicit in prompt', () => {
  const policy = validatePlannerPolicy({ ...makeValidPolicy(), max_repairs: 2 });
  const prompt = phasedPlannerPrompt({ objective: 'Valid operator objective', files: [], policy });
  const cases = [
    ['unknown dependency', p => { p.phases[1].depends_on = ['phase-unknown']; }, 'existing phase IDs'],
    ['dependency cycle', p => { p.phases[0].depends_on = ['phase-frontend']; }, 'cycle-free graph'],
    ['duplicate phase id', p => { p.phases[1].id = 'phase-backend'; }, 'Phase IDs must be unique'],
    ['agent repeated in phase', p => { p.phases[0].assignments.push({ id: 'assign-other', agent: 'codex', write_scope: ['src/other.js'] }); }, 'Agents cannot repeat'],
    ['scope overlap in phase', p => { p.phases[0].assignments.push({ id: 'assign-other', agent: 'antigravity', write_scope: ['src/db.js'] }); }, 'Write scopes cannot overlap'],
    ['scope overlap across independent phases', p => { p.phases[1].depends_on = []; p.phases[1].assignments[0].write_scope = ['src/db.js']; }, 'reuse a file only if it depends'],
    ['test outside scope', p => { p.phases[0].objectives[0].verification.path = 'tests/other.test.js'; }, 'dependency write_scope'],
    ['context without dependency', p => { p.phases[1].context.from_phases = []; p.phases[0].context.from_phases = ['phase-frontend']; }, 'only dependencies'],
  ];
  for (const [name, mutate, rule] of cases) {
    const proposal = makeValidProposal();
    mutate(proposal);
    assert.throws(() => parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Valid operator objective', policy }), { message: 'PHASED_PROPOSAL_INVALID' }, name);
    assert.ok(prompt.includes(rule), `${name}: prompt rule`);
  }
});

test('F15: engine computes phase budgets and ignores legacy proposed values', () => {
  const policy = validatePlannerPolicy({ ...makeValidPolicy(), max_repairs: 2 });
  const proposal = makeValidProposal();
  proposal.phases[0].limits.max_provider_invocations = 99;
  proposal.phases[1].limits.max_provider_invocations = 99;
  const accepted = parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Valid operator objective', policy });
  assert.deepEqual(accepted.proposedBudgets, [99, 99]);
  assert.deepEqual(accepted.computedBudgets, [5, 5]);
  assert.deepEqual(accepted.plan.phases.map(phase => phase.limits.max_provider_invocations), [5, 5]);
  const hashWithoutLegacyValues = parsePhasedPlanProposal(JSON.stringify(makeValidProposal()), { objective: 'Valid operator objective', policy });
  assert.equal(accepted.plan_sha256, hashWithoutLegacyValues.plan_sha256);
  const twoAssignments = makeValidProposal();
  twoAssignments.phases[0].limits.max_repairs = 2;
  twoAssignments.phases[0].assignments.push({ id: 'assign-second', agent: 'antigravity', write_scope: ['src/other.js'] });
  const two = parsePhasedPlanProposal(JSON.stringify(twoAssignments), { objective: 'Valid operator objective', policy });
  assert.equal(two.computedBudgets[0], 10);
});

test('F8C: real-run shaped 351-character objective remains rejected by validator and schema', () => {
  const policy = validatePlannerPolicy(makeValidPolicy());
  const proposal = makeValidProposal();
  proposal.phases[0].objectives[0].statement = 'Implementar la fase de facturación con reglas verificables. '.padEnd(351, 'x');
  assert.equal(proposal.phases[0].objectives[0].statement.length, 351);
  assert.throws(() => parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Valid operator objective', policy }), error => {
    assert.equal(error.detail?.path, 'phases[0].objectives[0].statement');
    assert.equal(error.detail?.cause?.reason, 'STATEMENT');
    return true;
  });
  assert.ok(schemaViolations(phasedPlannerSchema(policy), proposal).some(v => v.includes('statement: too long')));
});

test('F9: operator policy accepts project roots and rejects unsafe or overlapping roots', () => {
  const valid = validatePlannerPolicy({ ...makeValidPolicy(), allowed_prefixes: ['backend/', 'frontend/', 'db/', 'shared/'] });
  assert.deepEqual(valid.allowed_prefixes, ['backend/', 'frontend/', 'db/', 'shared/']);
  assert.equal(validatePlannerPolicy({ ...makeValidPolicy(), allowed_prefixes: Array.from({ length: 12 }, (_, i) => `layer-${i}/`) }).allowed_prefixes.length, 12);
  for (const roots of [
    ['.git/'], ['.github/'], ['node_modules/'], ['NODE_MODULES/'], ['backend/node_modules/'], ['Backend/Node_Modules/'], ['backend/.env/'], ['backend/.ENV.data/'],
    ['../backend/'], ['/backend/'], ['backend'], ['backend//api/'], ['backend/.hidden/'], ['backend/*/'], ['backend/!(tmp)/'], ['backend/../db/'],
    ['backend/', 'backend/api/'], ['backend/', 'backend/'], ['Backend/', 'backend/'], Array.from({ length: 13 }, (_, i) => `layer-${i}/`),
  ]) assert.throws(() => validatePlannerPolicy({ ...makeValidPolicy(), allowed_prefixes: roots }), { message: 'PLANNER_POLICY_INVALID' }, roots.join(','));
});

const fullstackPolicy = () => validatePlannerPolicy({ ...makeValidPolicy(), allowed_prefixes: ['backend/', 'frontend/'] });
const fullstackProposal = () => {
  const proposal = makeValidProposal();
  proposal.phases[0].assignments[0].write_scope = ['backend/src/db.js', 'backend/tests/db.test.js'];
  proposal.phases[0].objectives[0].verification.path = 'backend/tests/db.test.js';
  proposal.phases[1].assignments[0].write_scope = ['frontend/src/ui.js'];
  proposal.phases[1].objectives[0].verification.path = 'frontend/src/ui.js';
  return proposal;
};
const fullstackRaw = (proposal, policy) => ({ schema: 'orchestor.phased-plan/v1', objective: 'Build a full stack project', test_contract: policy.test_contract,
  limits: { max_total_invocations: policy.max_total_invocations, timeout_per_invocation_ms: policy.timeout_per_invocation_ms },
  phases: proposal.phases.map(phase => ({ ...phase, limits: { ...phase.limits, max_provider_invocations: 2 + phase.assignments.length + phase.limits.max_repairs * (phase.assignments.length + 1) } })), modulos: proposal.modulos ?? [] });

test('F9: backend and frontend paths validate against the operator roots, with nested test files', () => {
  const policy = fullstackPolicy();
  const proposal = fullstackProposal();
  const accepted = parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Build a full stack project', policy });
  assert.equal(accepted.plan.phases.length, 2);
  assert.deepEqual(schemaViolations(phasedPlannerSchema(policy), proposal), []);
  const raw = fullstackRaw(proposal, policy);
  assert.equal(validatePhasedPlan(raw, { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }).phases.length, 2);
  proposal.phases[1].assignments[0].write_scope = ['outside/ui.js'];
  assert.throws(() => validatePhasedPlan(raw, { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }), { message: 'PHASED_PLAN_INVALID' });
  assert.ok(schemaViolations(phasedPlannerSchema(policy), proposal).length);
});

test('F9: protected files fail in the plan validator and planner schema even within allowed roots', () => {
  const policy = fullstackPolicy();
  const schema = phasedPlannerSchema(policy);
  const base = fullstackProposal();
  assert.deepEqual(schemaViolations(schema, base), []);
  assert.equal(validatePhasedPlan(fullstackRaw(base, policy), { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }).phases.length, 2);
  assert.equal(parsePhasedPlanProposal(JSON.stringify(base), { objective: 'Build a full stack project', policy }).plan.phases.length, 2);
  for (const file of ['backend/.env', 'backend/.env.local', 'Backend/.ENV.local', 'backend/secret.pem', 'backend/secret.KEY', 'backend/package-lock.json', 'backend/package.json', 'Backend/Package.JSON', 'frontend/package.json']) {
    const proposal = fullstackProposal();
    proposal.phases[0].assignments[0].write_scope[0] = file;
    assert.deepEqual(schemaViolations(schema, proposal), ['$.phases[0].assignments[0].write_scope[0]: pattern'], `${file}: schema`);
    assert.throws(() => validatePhasedPlan(fullstackRaw(proposal, policy), { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }), error => {
      assert.equal(error.message, 'PHASED_PLAN_INVALID');
      assert.equal(error.detail.reason, 'PROTECTED_PATH');
      return true;
    }, file);
    assert.throws(() => parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Build a full stack project', policy }), error => {
      assert.equal(error.message, 'PHASED_PROPOSAL_INVALID');
      return true;
    }, file);
  }
  const prompt = phasedPlannerPrompt({ objective: 'Build a full stack project', files: [], policy });
  for (const rule of ['backend/', 'frontend/', '.env.*', '*.pem', '*.key', 'package-lock.json', 'data → API → interface → integration', 'interface contract']) assert.ok(prompt.includes(rule), rule);
});

test('F9: phased paths and schema reject node_modules at every depth and case', () => {
  const policy = fullstackPolicy();
  const schema = phasedPlannerSchema(policy);
  for (const file of ['backend/node_modules/x.js', 'Backend/Node_Modules/x.js']) {
    assert.equal(validPhasedPath(file, policy.allowed_prefixes), false);
    const scope = fullstackProposal();
    scope.phases[0].assignments[0].write_scope[0] = file;
    assert.deepEqual(schemaViolations(schema, scope), ['$.phases[0].assignments[0].write_scope[0]: pattern']);
    assert.throws(() => validatePhasedPlan(fullstackRaw(scope, policy), { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }), error => {
      assert.equal(error.detail.reason, 'INVALID_PATH');
      return true;
    });
    const verification = fullstackProposal();
    verification.phases[0].objectives[0].verification.path = file;
    assert.deepEqual(schemaViolations(schema, verification), ['$.phases[0].objectives[0].verification.path: pattern']);
    assert.throws(() => validatePhasedPlan(fullstackRaw(verification, policy), { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes }), error => {
      assert.equal(error.detail.reason, 'INVALID_PATH');
      return true;
    });
  }
});

test('F9: direct phased validation rejects case-insensitive overlapping roots', () => {
  const policy = fullstackPolicy();
  const proposal = fullstackProposal();
  proposal.phases[1].assignments[0].write_scope = ['backend/src/ui.js'];
  proposal.phases[1].objectives[0].verification.path = 'backend/src/ui.js';
  assert.equal(validatePhasedPlan(fullstackRaw(proposal, policy), { implementers: policy.implementers, allowedPrefixes: ['Backend/', 'other/'] }).phases.length, 2);
  assert.throws(() => validatePhasedPlan(fullstackRaw(proposal, policy), { implementers: policy.implementers, allowedPrefixes: ['Backend/', 'backend/'] }), error => {
    assert.equal(error.message, 'PHASED_PLAN_INVALID');
    assert.equal(error.detail.reason, 'ALLOWED_PREFIXES');
    return true;
  });
});

test('Claude profile is validated, defaults to standard, and puts stable planner policy before the objective only in lean', () => {
  const base = makeValidPolicy();
  const standard = validatePlannerPolicy(base);
  const lean = validatePlannerPolicy({ ...base, claude_profile: 'lean' });
  assert.equal(standard.claude_profile, 'standard');
  assert.equal(lean.claude_profile, 'lean');
  assert.throws(() => validatePlannerPolicy({ ...base, claude_profile: 'fast' }), error => error.message === 'PLANNER_POLICY_INVALID' && error.detail.reason === 'CLAUDE_PROFILE');
  const files = ['src/api.js'];
  const standardPrompt = phasedPlannerPrompt({ objective: 'First objective', files, policy: standard });
  const leanFirst = phasedPlannerPrompt({ objective: 'First objective', files, policy: lean });
  const leanSecond = phasedPlannerPrompt({ objective: 'Second objective', files, policy: lean });
  assert.ok(standardPrompt.indexOf('Mission Objective:') < standardPrompt.indexOf('Test Acceptance Contract:'));
  assert.ok(leanFirst.indexOf('Test Acceptance Contract:') < leanFirst.indexOf('Mission Objective:'));
  const prefix = leanFirst.slice(0, leanFirst.indexOf('Mission Objective:'));
  assert.ok(Buffer.byteLength(prefix) > 300);
  assert.equal(prefix, leanSecond.slice(0, leanSecond.indexOf('Mission Objective:')));
});

test('active spec policy adds one app SPEC to write_scope before hashing the plan', () => {
  const active = validatePlannerPolicy({ ...makeValidPolicy(), allowed_prefixes: ['src/', 'tests/', 'backend/'], spec_files: 'advisory' });
  const proposal = makeValidProposal();
  const parsed = parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Implement the planned application changes', policy: active });
  assert.deepEqual(parsed.spec_scope.map(({ phase_id, assignment_id, path }) => [phase_id, assignment_id, path]), [
    ['phase-backend', 'assign-backend', 'backend/SPEC.md'], ['phase-frontend', 'assign-frontend', 'backend/SPEC.md'],
  ]);
  assert.equal(parsed.plan.phases[0].assignments.filter(item => item.write_scope.includes('backend/SPEC.md')).length, 1);
  for (const phase of proposal.phases) phase.assignments[0].write_scope.push('backend/SPEC.md');
  const explicit = parsePhasedPlanProposal(JSON.stringify(proposal), { objective: 'Implement the planned application changes', policy: active });
  assert.equal(parsed.plan_sha256, explicit.plan_sha256);
});
