// Phased plan contract and context pack builder for multi-phase ORCHESTOR missions.
//
// Every phase defines verifiable objectives, isolated assignments and bounded provider invocation budgets.
// Context flowing between phases is strictly limited to verified outputs of dependency phases.
import { createHash } from 'node:crypto';
import { canonicalJson } from '../src/contracts.mjs';
import { planAcceptsObjective } from './objective-rule.mjs';
import { validateDependencyRequests } from './dependency-install.mjs';
import {
  MAX_REPAIRS,
  MISSION_IMPLEMENTERS,
  MISSION_ROOTS,
  MISSION_TEST_CONTRACTS,
  TIMEOUT_BOUNDS,
  invocationBudget,
  normalizeObjective,
  validPhasedPath,
  validProjectRoot,
} from './mission-orchestration.mjs';

export const PHASED_PLAN_SCHEMA = 'orchestor.phased-plan/v1';
export const CONTEXT_SECTIONS = Object.freeze(['changed_files', 'interfaces', 'decisions', 'open_findings']);
export const OBJECTIVE_VERIFICATION_KINDS = Object.freeze(['test_file', 'file_in_candidate']);
export const PHASE_STATUSES = Object.freeze(['VERIFIED', 'FAILED', 'BLOCKED']);
export const DECISION_SOURCES = Object.freeze(['supervisor', 'auditor']);

const sha256 = value => createHash('sha256').update(value).digest('hex');
const fail = (code, detail) => {
  const error = new Error(code);
  if (detail !== undefined) error.detail = detail;
  throw error;
};
const object = value => value && typeof value === 'object' && !Array.isArray(value);
const at = (path, key) => (path && path !== '$' ? `${path}.${key}` : key);

const ASSIGNMENT_ID = /^[a-z0-9][a-z0-9-]{1,40}$/;
const GIT_SHA_40 = /^[0-9a-f]{40}$/;
const SHA_256_64 = /^[0-9a-f]{64}$/;

// Module-level registry of plans that have passed validatePhasedPlan
const VALIDATED_PLANS = new WeakSet();
const PLAN_ALLOWED_ROOTS = new WeakMap();
const PLAN_PACKAGE_ROOTS = new WeakMap();
const protectedWritePath = path => typeof path === 'string' && /^(?:\.env(?:\..*)?|package(?:-lock)?\.json)$|\.(?:pem|key)$/i.test(path.split('/').at(-1));
const pathKey = path => path.toLowerCase();

export function requireExactKeys(code, value, keys, path = '$') {
  if (!object(value)) fail(code, { reason: 'NOT_AN_OBJECT', path });
  const present = Object.keys(value);
  const unexpected = present.filter(key => !keys.includes(key)).sort();
  const missing = keys.filter(key => !present.includes(key));
  if (unexpected.length) {
    fail(code, {
      reason: 'UNEXPECTED_KEYS',
      path,
      keys: unexpected.map(key => at(path, key)),
      missing: missing.map(key => at(path, key)),
    });
  }
  if (missing.length) {
    fail(code, {
      reason: 'MISSING_KEYS',
      path,
      keys: missing.map(key => at(path, key)),
    });
  }
}

/**
 * Validates a phased plan according to the orchestor.phased-plan/v1 contract.
 * Returns a deeply frozen, normalized plan with computed waves, or throws PHASED_PLAN_INVALID with { reason, path }.
 */
export function validatePhasedPlan(input, { implementers = MISSION_IMPLEMENTERS, allowedPrefixes = MISSION_ROOTS, packageRoots = [], phaseSupervisor = 'model' } = {}) {
  if (!Array.isArray(allowedPrefixes) || !allowedPrefixes.length || allowedPrefixes.length > 12 || allowedPrefixes.some((root, i) => !validProjectRoot(root) || allowedPrefixes.slice(0, i).some(other => pathKey(root).startsWith(pathKey(other)) || pathKey(other).startsWith(pathKey(root))))) {
    fail('PHASED_PLAN_INVALID', { reason: 'ALLOWED_PREFIXES', path: 'allowedPrefixes' });
  }
  if (!object(input)) fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_OBJECT', path: '$' });
  requireExactKeys('PHASED_PLAN_INVALID', input, ['schema', 'objective', 'test_contract', 'limits', 'phases', ...(Object.hasOwn(input, 'modulos') ? ['modulos'] : [])], '$');

  if (input.schema !== PHASED_PLAN_SCHEMA) {
    fail('PHASED_PLAN_INVALID', { reason: 'SCHEMA', path: 'schema' });
  }

  const normalizedObjective = normalizeObjective(input.objective);
  if (!planAcceptsObjective(normalizedObjective)) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'OBJECTIVE',
      path: 'objective',
      rule: 'plan contract (validatePlan): 12-1200 characters, trimmed, no control characters',
    });
  }

  if (typeof input.test_contract !== 'string' || !Object.hasOwn(MISSION_TEST_CONTRACTS, input.test_contract)) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'UNKNOWN_TEST_CONTRACT',
      path: 'test_contract',
      value: input.test_contract ?? null,
      allowed: Object.keys(MISSION_TEST_CONTRACTS),
    });
  }

  if (!object(input.limits)) fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_OBJECT', path: 'limits' });
  requireExactKeys('PHASED_PLAN_INVALID', input.limits, ['max_total_invocations', 'timeout_per_invocation_ms'], 'limits');

  if (
    !Number.isInteger(input.limits.timeout_per_invocation_ms) ||
    input.limits.timeout_per_invocation_ms < TIMEOUT_BOUNDS.min ||
    input.limits.timeout_per_invocation_ms > TIMEOUT_BOUNDS.max
  ) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'TIMEOUT',
      path: 'limits.timeout_per_invocation_ms',
      value: input.limits?.timeout_per_invocation_ms ?? null,
      min: TIMEOUT_BOUNDS.min,
      max: TIMEOUT_BOUNDS.max,
    });
  }

  if (
    !Number.isInteger(input.limits.max_total_invocations) ||
    input.limits.max_total_invocations < 1 ||
    input.limits.max_total_invocations > 60
  ) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'MAX_TOTAL_INVOCATIONS',
      path: 'limits.max_total_invocations',
      value: input.limits?.max_total_invocations ?? null,
      max: 60,
    });
  }

  if (!Array.isArray(input.phases) || input.phases.length < 1 || input.phases.length > 6) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'PHASE_COUNT',
      path: 'phases',
      length: Array.isArray(input.phases) ? input.phases.length : null,
    });
  }

  const phaseIds = new Set();
  for (let i = 0; i < input.phases.length; i++) {
    const phase = input.phases[i];
    const pPath = `phases[${i}]`;
    requireExactKeys('PHASED_PLAN_INVALID', phase, ['id', 'title', 'depends_on', 'assignments', 'objectives', 'limits', 'context'], pPath);

    if (typeof phase.id !== 'string' || !ASSIGNMENT_ID.test(phase.id)) {
      fail('PHASED_PLAN_INVALID', { reason: 'INVALID_ID', path: `${pPath}.id`, value: phase.id });
    }
    if (phaseIds.has(phase.id)) {
      fail('PHASED_PLAN_INVALID', { reason: 'DUPLICATE_ID', path: `${pPath}.id`, value: phase.id });
    }
    phaseIds.add(phase.id);

    if (
      typeof phase.title !== 'string' ||
      !phase.title.trim() ||
      phase.title.length > 120 ||
      /[\x00-\x1f\x7f]/.test(phase.title)
    ) {
      fail('PHASED_PLAN_INVALID', { reason: 'TITLE', path: `${pPath}.title` });
    }

    if (!Array.isArray(phase.depends_on)) {
      fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_ARRAY', path: `${pPath}.depends_on` });
    }
    const depSet = new Set();
    for (let d = 0; d < phase.depends_on.length; d++) {
      const dep = phase.depends_on[d];
      if (typeof dep !== 'string' || !input.phases.some(p => p?.id === dep)) {
        fail('PHASED_PLAN_INVALID', { reason: 'MISSING_DEPENDENCY', path: `${pPath}.depends_on[${d}]`, value: dep });
      }
      if (depSet.has(dep)) {
        fail('PHASED_PLAN_INVALID', { reason: 'DUPLICATE_DEPENDENCY', path: `${pPath}.depends_on` });
      }
      if (dep === phase.id) {
        fail('PHASED_PLAN_INVALID', { reason: 'DEPENDENCY_CYCLE', path: 'phases' });
      }
      depSet.add(dep);
    }
  }

  // Calculate DAG waves and detect cycles (like validateDag)
  const remaining = new Map(input.phases.map(p => [p.id, p]));
  const complete = new Set();
  const waves = [];
  while (remaining.size) {
    const wave = [...remaining.values()].filter(p => p.depends_on.every(id => complete.has(id)));
    if (!wave.length) {
      fail('PHASED_PLAN_INVALID', { reason: 'DEPENDENCY_CYCLE', path: 'phases' });
    }
    waves.push(wave.map(p => p.id).sort());
    for (const p of wave) {
      remaining.delete(p.id);
      complete.add(p.id);
    }
  }

  // Compute transitive dependencies along waves
  const transitiveDeps = new Map();
  for (const phase of input.phases) {
    transitiveDeps.set(phase.id, new Set());
  }
  for (const wave of waves) {
    for (const id of wave) {
      const p = input.phases.find(x => x.id === id);
      const deps = transitiveDeps.get(id);
      for (const direct of p.depends_on) {
        deps.add(direct);
        for (const indirect of transitiveDeps.get(direct)) {
          deps.add(indirect);
        }
      }
    }
  }

  // Validate assignments, cross-phase scope overlap, objectives, limits, and context
  const phaseFiles = new Map();
  const normalizedPhases = [];

  for (let i = 0; i < input.phases.length; i++) {
    const phase = input.phases[i];
    const pPath = `phases[${i}]`;

    // Assignments
    if (!Array.isArray(phase.assignments) || phase.assignments.length < 1 || phase.assignments.length > implementers.length) {
      fail('PHASED_PLAN_INVALID', { reason: 'COUNT', path: `${pPath}.assignments` });
    }
    const assignIds = new Set();
    const assignAgents = new Set();
    const phaseFileSet = new Set();
    const normalizedAssignments = [];

    for (let j = 0; j < phase.assignments.length; j++) {
      const a = phase.assignments[j];
      const aPath = `${pPath}.assignments[${j}]`;
      requireExactKeys('PHASED_PLAN_INVALID', a, ['id', 'agent', 'write_scope', ...(Object.hasOwn(a ?? {}, 'instructions') ? ['instructions'] : [])], aPath);
      if (a.instructions !== undefined && (typeof a.instructions !== 'string' || a.instructions.length < 12 || a.instructions.length > 600 || a.instructions !== a.instructions.trim() || /[\x00-\x1f\x7f]/.test(a.instructions))) {
        fail('PHASED_PLAN_INVALID', { reason: 'INSTRUCTIONS', path: `${aPath}.instructions` });
      }

      if (typeof a.id !== 'string' || !ASSIGNMENT_ID.test(a.id) || assignIds.has(a.id)) {
        fail('PHASED_PLAN_INVALID', { reason: assignIds.has(a.id) ? 'DUPLICATE_ID' : 'INVALID_ID', path: `${aPath}.id`, value: a.id });
      }
      assignIds.add(a.id);

      if (!implementers.includes(a.agent) || assignAgents.has(a.agent)) {
        fail('PHASED_PLAN_INVALID', { reason: assignAgents.has(a.agent) ? 'DUPLICATE_AGENT' : 'INVALID_AGENT', path: `${aPath}.agent`, value: a.agent, allowed: implementers });
      }
      assignAgents.add(a.agent);

      if (!Array.isArray(a.write_scope) || a.write_scope.length < 1 || a.write_scope.length > 12) {
        fail('PHASED_PLAN_INVALID', { reason: 'COUNT', path: `${aPath}.write_scope` });
      }

      for (let k = 0; k < a.write_scope.length; k++) {
        const file = a.write_scope[k];
        const fPath = `${aPath}.write_scope[${k}]`;
        if (protectedWritePath(file)) {
          fail('PHASED_PLAN_INVALID', { reason: 'PROTECTED_PATH', path: fPath, value: file });
        }
        if (!validPhasedPath(file, allowedPrefixes)) {
          fail('PHASED_PLAN_INVALID', { reason: 'INVALID_PATH', path: fPath, value: file });
        }
        if (phaseFileSet.has(pathKey(file))) {
          fail('PHASED_PLAN_INVALID', { reason: 'OVERLAP', path: fPath, value: file });
        }
        phaseFileSet.add(pathKey(file));

        // Cross-phase overlap check:
        // Only allowed to reuse a file from another phase if this phase depends (transitively) on it.
        for (let otherIdx = 0; otherIdx < i; otherIdx++) {
          const prevPhase = input.phases[otherIdx];
          const prevFiles = phaseFiles.get(prevPhase.id) || new Set();
          if (prevFiles.has(pathKey(file))) {
            const dependsOnPrev = transitiveDeps.get(phase.id).has(prevPhase.id);
            if (!dependsOnPrev) {
              fail('PHASED_PLAN_INVALID', {
                reason: 'CROSS_PHASE_OVERLAP',
                path: fPath,
                file,
                phase: phase.id,
                conflicting_phase: prevPhase.id,
              });
            }
          }
        }
      }

      normalizedAssignments.push(Object.freeze({
        id: a.id,
        agent: a.agent,
        write_scope: Object.freeze([...a.write_scope].sort()),
        ...(a.instructions === undefined ? {} : { instructions: a.instructions }),
      }));
    }
    phaseFiles.set(phase.id, phaseFileSet);

    // Objectives: 1 to 8 objectives
    if (!Array.isArray(phase.objectives) || phase.objectives.length < 1 || phase.objectives.length > 8) {
      fail('PHASED_PLAN_INVALID', { reason: 'COUNT', path: `${pPath}.objectives` });
    }

    // Accessible test files: write_scope of this phase OR transitive dependency phases
      const accessibleScope = new Set(phaseFileSet);
    for (const depId of transitiveDeps.get(phase.id)) {
      const depFiles = phaseFiles.get(depId);
      if (depFiles) {
        for (const f of depFiles) accessibleScope.add(f);
      }
    }

    const objIds = new Set();
    const normalizedObjectives = [];

    for (let o = 0; o < phase.objectives.length; o++) {
      const obj = phase.objectives[o];
      const oPath = `${pPath}.objectives[${o}]`;
      requireExactKeys('PHASED_PLAN_INVALID', obj, ['id', 'statement', 'verification'], oPath);

      if (typeof obj.id !== 'string' || !ASSIGNMENT_ID.test(obj.id) || objIds.has(obj.id)) {
        fail('PHASED_PLAN_INVALID', { reason: objIds.has(obj.id) ? 'DUPLICATE_ID' : 'INVALID_ID', path: `${oPath}.id`, value: obj.id });
      }
      objIds.add(obj.id);

      if (
        typeof obj.statement !== 'string' ||
        !obj.statement.trim() ||
        obj.statement.length > 300 ||
        /[\x00-\x1f\x7f]/.test(obj.statement)
      ) {
        fail('PHASED_PLAN_INVALID', { reason: 'STATEMENT', path: `${oPath}.statement` });
      }

      const vPath = `${oPath}.verification`;
      if (!object(obj.verification)) {
        fail('PHASED_PLAN_INVALID', { reason: 'UNVERIFIABLE_OBJECTIVE', path: vPath });
      }
      requireExactKeys('PHASED_PLAN_INVALID', obj.verification, ['kind', 'path'], vPath);

      if (obj.verification.kind !== 'test_file' && obj.verification.kind !== 'file_in_candidate') {
        fail('PHASED_PLAN_INVALID', { reason: 'UNVERIFIABLE_OBJECTIVE', path: `${vPath}.kind`, value: obj.verification.kind });
      }

      if (typeof obj.verification.path !== 'string' || !validPhasedPath(obj.verification.path, allowedPrefixes)) {
        fail('PHASED_PLAN_INVALID', { reason: 'INVALID_PATH', path: `${vPath}.path`, value: obj.verification.path });
      }

      if (obj.verification.kind === 'test_file') {
        if (!/(^|\/)tests\//i.test(obj.verification.path) || !accessibleScope.has(pathKey(obj.verification.path))) {
          fail('PHASED_PLAN_INVALID', { reason: 'TEST_OUT_OF_SCOPE', path: `${vPath}.path`, value: obj.verification.path });
        }
      }

      normalizedObjectives.push(Object.freeze({
        id: obj.id,
        statement: obj.statement.trim(),
        verification: Object.freeze({
          kind: obj.verification.kind,
          path: obj.verification.path,
        }),
      }));
    }

    // Limits
    const lPath = `${pPath}.limits`;
    if (!object(phase.limits)) fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_OBJECT', path: lPath });
    requireExactKeys('PHASED_PLAN_INVALID', phase.limits, ['max_repairs', 'max_provider_invocations'], lPath);

    if (!Number.isInteger(phase.limits.max_repairs) || phase.limits.max_repairs < 0 || phase.limits.max_repairs > MAX_REPAIRS) {
      fail('PHASED_PLAN_INVALID', { reason: 'MAX_REPAIRS', path: `${lPath}.max_repairs`, value: phase.limits?.max_repairs ?? null, max: MAX_REPAIRS });
    }

    const n = normalizedAssignments.length;
    const derivedSupervisor = phaseSupervisor === 'derived' && phase.assignments.every(assignment => typeof assignment.instructions === 'string');
    const supervisorInvocations = Number(derivedSupervisor);
    const minInv = invocationBudget(n, 0) - supervisorInvocations;
    const maxInv = invocationBudget(n, phase.limits.max_repairs) - supervisorInvocations;

    if (
      !Number.isInteger(phase.limits.max_provider_invocations) ||
      phase.limits.max_provider_invocations < minInv ||
      phase.limits.max_provider_invocations > maxInv
    ) {
      fail('PHASED_PLAN_INVALID', {
        reason: 'MAX_PROVIDER_INVOCATIONS',
        path: `${lPath}.max_provider_invocations`,
        value: phase.limits?.max_provider_invocations ?? null,
        min: minInv,
        max: maxInv,
      });
    }

    // Context
    const cPath = `${pPath}.context`;
    if (!object(phase.context)) fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_OBJECT', path: cPath });
    requireExactKeys('PHASED_PLAN_INVALID', phase.context, ['from_phases', 'include', 'max_bytes'], cPath);

    if (!Array.isArray(phase.context.from_phases)) {
      fail('PHASED_PLAN_INVALID', { reason: 'NOT_AN_ARRAY', path: `${cPath}.from_phases` });
    }
    const ctxFromSet = new Set();
    for (let f = 0; f < phase.context.from_phases.length; f++) {
      const dep = phase.context.from_phases[f];
      const fPath = `${cPath}.from_phases[${f}]`;
      if (typeof dep !== 'string' || ctxFromSet.has(dep) || !transitiveDeps.get(phase.id).has(dep)) {
        fail('PHASED_PLAN_INVALID', { reason: 'CONTEXT_FROM_PHASES_WITHOUT_DEPENDENCY', path: fPath, value: dep });
      }
      ctxFromSet.add(dep);
    }

    if (!Array.isArray(phase.context.include) || !phase.context.include.length) {
      fail('PHASED_PLAN_INVALID', { reason: 'CONTEXT_INCLUDE', path: `${cPath}.include` });
    }
    const incSet = new Set();
    for (let incIdx = 0; incIdx < phase.context.include.length; incIdx++) {
      const section = phase.context.include[incIdx];
      if (!CONTEXT_SECTIONS.includes(section) || incSet.has(section)) {
        fail('PHASED_PLAN_INVALID', { reason: 'CONTEXT_INCLUDE', path: `${cPath}.include` });
      }
      incSet.add(section);
    }

    if (
      !Number.isInteger(phase.context.max_bytes) ||
      phase.context.max_bytes < 1024 ||
      phase.context.max_bytes > 16384
    ) {
      fail('PHASED_PLAN_INVALID', {
        reason: 'CONTEXT_MAX_BYTES',
        path: `${cPath}.max_bytes`,
        value: phase.context?.max_bytes ?? null,
        min: 1024,
        max: 16384,
      });
    }

    normalizedPhases.push(Object.freeze({
      id: phase.id,
      title: phase.title.trim(),
      depends_on: Object.freeze([...phase.depends_on].sort()),
      assignments: Object.freeze([...normalizedAssignments].sort((a, b) => a.id.localeCompare(b.id))),
      objectives: Object.freeze([...normalizedObjectives].sort((a, b) => a.id.localeCompare(b.id))),
      limits: Object.freeze({
        max_repairs: phase.limits.max_repairs,
        max_provider_invocations: phase.limits.max_provider_invocations,
      }),
      context: Object.freeze({
        from_phases: Object.freeze([...phase.context.from_phases].sort()),
        include: Object.freeze([...phase.context.include].sort()),
        max_bytes: phase.context.max_bytes,
      }),
    }));
  }

  // Global total invocations limit check
  const totalProviderInvocations = input.phases.reduce((sum, p) => sum + (p.limits?.max_provider_invocations ?? 0), 0);
  if (totalProviderInvocations > input.limits.max_total_invocations) {
    fail('PHASED_PLAN_INVALID', {
      reason: 'MAX_TOTAL_INVOCATIONS',
      path: 'limits.max_total_invocations',
      total: totalProviderInvocations,
      limit: input.limits.max_total_invocations,
    });
  }

  const modules = input.modulos ?? [];
  if (!Array.isArray(modules) || modules.length > 12 || modules.some(id => typeof id !== 'string' || !/^[a-z][a-z0-9-]{1,40}$/.test(id)) || new Set(modules).size !== modules.length) fail('PHASED_PLAN_INVALID', { reason: 'MODULES', path: 'modulos' });
  const plan = Object.freeze({
    schema: PHASED_PLAN_SCHEMA,
    objective: normalizedObjective,
    test_contract: input.test_contract,
    limits: Object.freeze({
      max_total_invocations: input.limits.max_total_invocations,
      timeout_per_invocation_ms: input.limits.timeout_per_invocation_ms,
    }),
    waves: Object.freeze(waves.map(w => Object.freeze([...w]))),
    phases: Object.freeze(normalizedPhases),
    ...(Object.hasOwn(input, 'modulos') ? { modulos: Object.freeze([...modules]) } : {}),
  });

  VALIDATED_PLANS.add(plan);
  PLAN_ALLOWED_ROOTS.set(plan, Object.freeze([...allowedPrefixes]));
  PLAN_PACKAGE_ROOTS.set(plan, Object.freeze([...packageRoots]));
  return plan;
}

/**
 * Computes sha256 of "orchestor.phased-plan/v1\n" + canonicalJson(plan) + "\n".
 */
export function phasedPlanHash(plan) {
  return sha256(`${PHASED_PLAN_SCHEMA}\n${canonicalJson(plan)}\n`);
}

/**
 * Validates a phase execution result according to the motor record contract and cross-references against validated plan.
 * Returns a deeply frozen normalized result, or throws PHASE_RESULT_INVALID.
 * VERIFIED status requires all objectives to have verified: true and all changed files within phase write_scope.
 */
export function validatePhaseResult(input, options) {
  if (!options || typeof options !== 'object' || options.plan === undefined) {
    fail('PHASE_RESULT_INVALID', { reason: 'PLAN_REQUIRED', path: 'plan' });
  }
  const { plan } = options;
  if (!plan) {
    fail('PHASE_RESULT_INVALID', { reason: 'PLAN_REQUIRED', path: 'plan' });
  }
  if (!VALIDATED_PLANS.has(plan)) {
    fail('PHASE_RESULT_INVALID', { reason: 'PLAN_NOT_VALIDATED', path: 'plan' });
  }
  const allowedPrefixes = PLAN_ALLOWED_ROOTS.get(plan);

  if (!object(input)) fail('PHASE_RESULT_INVALID', { reason: 'NOT_AN_OBJECT', path: '$' });
  requireExactKeys(
    'PHASE_RESULT_INVALID',
    input,
    ['phase_id', 'status', 'candidate_sha', 'plan_sha256', 'changed_files', 'interfaces', 'decisions', 'open_findings', 'objectives', ...(Object.hasOwn(input, 'dependency_requests') ? ['dependency_requests'] : [])],
    '$'
  );

  if (typeof input.phase_id !== 'string' || !ASSIGNMENT_ID.test(input.phase_id)) {
    fail('PHASE_RESULT_INVALID', { reason: 'INVALID_ID', path: 'phase_id', value: input.phase_id });
  }

  const phase = plan.phases.find(p => p.id === input.phase_id);
  if (!phase) {
    fail('PHASE_RESULT_INVALID', {
      reason: 'UNKNOWN_PHASE',
      path: 'phase_id',
      value: input.phase_id,
      allowed: plan.phases.map(p => p.id),
    });
  }

  if (!PHASE_STATUSES.includes(input.status)) {
    fail('PHASE_RESULT_INVALID', { reason: 'INVALID_STATUS', path: 'status', value: input.status, allowed: PHASE_STATUSES });
  }

  if (typeof input.candidate_sha !== 'string' || !GIT_SHA_40.test(input.candidate_sha)) {
    fail('PHASE_RESULT_INVALID', { reason: 'INVALID_CANDIDATE_SHA', path: 'candidate_sha', value: input.candidate_sha });
  }

  if (typeof input.plan_sha256 !== 'string' || !SHA_256_64.test(input.plan_sha256)) {
    fail('PHASE_RESULT_INVALID', { reason: 'INVALID_PLAN_SHA', path: 'plan_sha256', value: input.plan_sha256 });
  }

  const expectedPlanHash = phasedPlanHash(plan);
  if (input.plan_sha256 !== expectedPlanHash) {
    fail('PHASE_RESULT_INVALID', {
      reason: 'PLAN_SHA_MISMATCH',
      path: 'plan_sha256',
      expected: expectedPlanHash,
      actual: input.plan_sha256,
    });
  }

  // changed_files: up to 200, no duplicates
  if (!Array.isArray(input.changed_files) || input.changed_files.length > 200) {
    fail('PHASE_RESULT_INVALID', { reason: 'COUNT', path: 'changed_files', limit: 200 });
  }
  const seenPaths = new Set();
  const normalizedChangedFiles = input.changed_files.map((cf, idx) => {
    const cfPath = `changed_files[${idx}]`;
    requireExactKeys('PHASE_RESULT_INVALID', cf, ['path', 'sha256'], cfPath);
    if (!validPhasedPath(cf.path, allowedPrefixes) || protectedWritePath(cf.path)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_PATH', path: `${cfPath}.path`, value: cf.path });
    }
    if (seenPaths.has(pathKey(cf.path))) {
      fail('PHASE_RESULT_INVALID', { reason: 'DUPLICATE_PATH', path: `${cfPath}.path`, value: cf.path });
    }
    seenPaths.add(pathKey(cf.path));
    if (typeof cf.sha256 !== 'string' || !SHA_256_64.test(cf.sha256)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_SHA', path: `${cfPath}.sha256`, value: cf.sha256 });
    }
    return Object.freeze({ path: cf.path, sha256: cf.sha256 });
  });

  // If status === 'VERIFIED', every changed file must be in the phase write_scope union
  if (input.status === 'VERIFIED') {
    const phaseWriteScope = new Set(phase.assignments.flatMap(a => a.write_scope).map(pathKey));
    for (let idx = 0; idx < normalizedChangedFiles.length; idx++) {
      const cf = normalizedChangedFiles[idx];
      if (!phaseWriteScope.has(pathKey(cf.path))) {
        fail('PHASE_RESULT_INVALID', {
          reason: 'OUT_OF_SCOPE',
          path: `changed_files[${idx}].path`,
          file: cf.path,
          allowed: [...phaseWriteScope].sort(),
        });
      }
    }
  }

  // interfaces: up to 50
  if (!Array.isArray(input.interfaces) || input.interfaces.length > 50) {
    fail('PHASE_RESULT_INVALID', { reason: 'COUNT', path: 'interfaces', limit: 50 });
  }
  const normalizedInterfaces = input.interfaces.map((iface, idx) => {
    const iPath = `interfaces[${idx}]`;
    requireExactKeys('PHASE_RESULT_INVALID', iface, ['path', 'exports'], iPath);
    if (!validPhasedPath(iface.path, allowedPrefixes)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_PATH', path: `${iPath}.path`, value: iface.path });
    }
    if (!Array.isArray(iface.exports) || !iface.exports.length) {
      fail('PHASE_RESULT_INVALID', { reason: 'EMPTY_EXPORTS', path: `${iPath}.exports` });
    }
    const expSet = new Set();
    for (const exp of iface.exports) {
      if (typeof exp !== 'string' || !exp.trim() || expSet.has(exp)) {
        fail('PHASE_RESULT_INVALID', { reason: expSet.has(exp) ? 'DUPLICATE_EXPORT' : 'INVALID_EXPORT', path: `${iPath}.exports` });
      }
      expSet.add(exp);
    }
    return Object.freeze({ path: iface.path, exports: Object.freeze([...iface.exports].sort()) });
  });

  // decisions: up to 20
  if (!Array.isArray(input.decisions) || input.decisions.length > 20) {
    fail('PHASE_RESULT_INVALID', { reason: 'COUNT', path: 'decisions', limit: 20 });
  }
  const normalizedDecisions = input.decisions.map((d, idx) => {
    const dPath = `decisions[${idx}]`;
    requireExactKeys('PHASE_RESULT_INVALID', d, ['text', 'source'], dPath);
    if (typeof d.text !== 'string' || !d.text.trim() || d.text.length > 200 || /[\x00-\x1f\x7f]/.test(d.text)) {
      fail('PHASE_RESULT_INVALID', { reason: 'TOO_LONG', path: `${dPath}.text`, limit: 200, length: d.text?.length ?? 0 });
    }
    if (!DECISION_SOURCES.includes(d.source)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_SOURCE', path: `${dPath}.source`, value: d.source, allowed: DECISION_SOURCES });
    }
    return Object.freeze({ text: d.text.trim(), source: d.source });
  });

  // open_findings: up to 20, validMissionPath on file
  if (!Array.isArray(input.open_findings) || input.open_findings.length > 20) {
    fail('PHASE_RESULT_INVALID', { reason: 'COUNT', path: 'open_findings', limit: 20 });
  }
  const normalizedFindings = input.open_findings.map((f, idx) => {
    const fPath = `open_findings[${idx}]`;
    requireExactKeys('PHASE_RESULT_INVALID', f, ['file', 'problem'], fPath);
    if (typeof f.file !== 'string' || !validPhasedPath(f.file, allowedPrefixes)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_PATH', path: `${fPath}.file`, value: f.file });
    }
    if (typeof f.problem !== 'string' || !f.problem.trim()) {
      fail('PHASE_RESULT_INVALID', { reason: 'EMPTY', path: `${fPath}.problem` });
    }
    return Object.freeze({ file: f.file.trim(), problem: f.problem.trim() });
  });

  // objectives: array of objective outcome records
  if (!Array.isArray(input.objectives)) {
    fail('PHASE_RESULT_INVALID', { reason: 'NOT_AN_ARRAY', path: 'objectives' });
  }
  const normalizedObjectives = input.objectives.map((o, idx) => {
    const oPath = `objectives[${idx}]`;
    requireExactKeys('PHASE_RESULT_INVALID', o, ['id', 'verified', 'evidence'], oPath);
    if (typeof o.id !== 'string' || !ASSIGNMENT_ID.test(o.id)) {
      fail('PHASE_RESULT_INVALID', { reason: 'INVALID_ID', path: `${oPath}.id`, value: o.id });
    }
    if (typeof o.verified !== 'boolean') {
      fail('PHASE_RESULT_INVALID', { reason: 'WRONG_TYPE', path: `${oPath}.verified`, expected: 'boolean' });
    }
    if (!object(o.evidence)) {
      fail('PHASE_RESULT_INVALID', { reason: 'NOT_AN_OBJECT', path: `${oPath}.evidence` });
    }
    requireExactKeys('PHASE_RESULT_INVALID', o.evidence, ['kind', 'detail'], `${oPath}.evidence`);
    if (typeof o.evidence.kind !== 'string') {
      fail('PHASE_RESULT_INVALID', { reason: 'WRONG_TYPE', path: `${oPath}.evidence.kind`, expected: 'string' });
    }
    if (
      typeof o.evidence.detail !== 'string' ||
      o.evidence.detail.length < 1 ||
      o.evidence.detail.length > 500 ||
      /[\x00-\x1f\x7f]/.test(o.evidence.detail)
    ) {
      fail('PHASE_RESULT_INVALID', {
        reason: 'EVIDENCE_DETAIL',
        path: `${oPath}.evidence.detail`,
        value: o.evidence.detail,
        min: 1,
        max: 500,
      });
    }
    return Object.freeze({
      id: o.id,
      verified: o.verified,
      evidence: Object.freeze({ kind: o.evidence.kind, detail: o.evidence.detail }),
    });
  });

  // Check objectives match phase exactly: neither missing, unexpected, nor duplicate
  const phaseObjIds = phase.objectives.map(o => o.id);
  const seenIds = new Set();
  const duplicate = [];
  for (const o of normalizedObjectives) {
    if (seenIds.has(o.id)) {
      if (!duplicate.includes(o.id)) duplicate.push(o.id);
    } else {
      seenIds.add(o.id);
    }
  }
  const missing = phaseObjIds.filter(id => !seenIds.has(id));
  const unexpected = [...seenIds].filter(id => !phaseObjIds.includes(id));

  if (missing.length > 0 || unexpected.length > 0 || duplicate.length > 0) {
    fail('PHASE_RESULT_INVALID', {
      reason: 'OBJECTIVES_MISMATCH',
      path: 'objectives',
      missing,
      unexpected,
      duplicate,
    });
  }

  // VERIFIED rule: all objectives must have verified: true
  if (input.status === 'VERIFIED') {
    const unverified = normalizedObjectives.filter(o => o.verified !== true);
    if (unverified.length > 0) {
      fail('PHASE_RESULT_INVALID', {
        reason: 'UNVERIFIED_OBJECTIVES',
        path: 'objectives',
        unverified: unverified.map(o => o.id),
      });
    }
  }

  return Object.freeze({
    phase_id: input.phase_id,
    status: input.status,
    candidate_sha: input.candidate_sha,
    plan_sha256: input.plan_sha256,
    changed_files: Object.freeze(normalizedChangedFiles),
    interfaces: Object.freeze(normalizedInterfaces),
    decisions: Object.freeze(normalizedDecisions),
    open_findings: Object.freeze(normalizedFindings),
    objectives: Object.freeze(normalizedObjectives),
    ...(Object.hasOwn(input, 'dependency_requests') ? { dependency_requests: validateDependencyRequests(input.dependency_requests, PLAN_PACKAGE_ROOTS.get(plan)) } : {}),
  });
}

/**
 * Builds the deterministic context package passed from dependency phases to a target phase.
 * Re-validates each dependency result against plan and requires result.phase_id === depId.
 * Size limit is strictly determined by phase.context.max_bytes.
 * Signature accepts exactly { plan, phaseId, results }. Any other key throws UNEXPECTED_KEYS.
 * Returns { pack, sha256, bytes, truncated }.
 */
export function buildContextPack(input) {
  if (!object(input)) fail('BUILD_CONTEXT_PACK_INVALID', { reason: 'NOT_AN_OBJECT', path: '$' });

  const allowed = ['plan', 'phaseId', 'results'];
  const present = Object.keys(input);
  const unexpected = present.filter(k => !allowed.includes(k)).sort();
  if (unexpected.length) {
    fail('BUILD_CONTEXT_PACK_INVALID', {
      reason: 'UNEXPECTED_KEYS',
      path: '$',
      keys: unexpected,
    });
  }

  if (input.plan === undefined || input.plan === null) {
    fail('BUILD_CONTEXT_PACK_INVALID', { reason: 'PLAN_REQUIRED', path: 'plan' });
  }
  if (!VALIDATED_PLANS.has(input.plan)) {
    fail('BUILD_CONTEXT_PACK_INVALID', { reason: 'PLAN_NOT_VALIDATED', path: 'plan' });
  }

  const { plan, phaseId, results } = input;
  const phase = plan.phases.find(p => p.id === phaseId);
  if (!phase) {
    fail('PHASE_NOT_FOUND', { reason: 'UNKNOWN_PHASE', phase: phaseId });
  }

  const { from_phases, include } = phase.context;
  const max_bytes = phase.context.max_bytes;
  const phaseOrder = new Map(plan.phases.map((p, idx) => [p.id, idx]));
  const orderedFromPhases = [...from_phases].sort((a, b) => (phaseOrder.get(a) ?? 0) - (phaseOrder.get(b) ?? 0));

  const getResult = id => (results instanceof Map ? results.get(id) : results?.[id]);

  const validatedResults = new Map();

  // Validate every from_phase result against the plan and verify status and matching phase_id
  for (const depId of orderedFromPhases) {
    const raw = getResult(depId);
    let validated;
    try {
      validated = validatePhaseResult(raw, { plan });
    } catch (cause) {
      const err = new Error('PHASE_CONTEXT_UNVERIFIED');
      err.phase = depId;
      err.detail = {
        reason: 'UNVERIFIED_PHASE',
        phase: depId,
        path: 'context.from_phases',
        cause: cause.detail ?? cause.message,
      };
      throw err;
    }

    if (validated.phase_id !== depId) {
      const err = new Error('PHASE_CONTEXT_UNVERIFIED');
      err.phase = depId;
      err.detail = {
        reason: 'PHASE_ID_MISMATCH',
        phase: depId,
        path: 'context.from_phases',
        expected: depId,
        actual: validated.phase_id,
      };
      throw err;
    }

    if (validated.status !== 'VERIFIED') {
      const err = new Error('PHASE_CONTEXT_UNVERIFIED');
      err.phase = depId;
      err.detail = {
        reason: 'STATUS_NOT_VERIFIED',
        phase: depId,
        path: 'context.from_phases',
        status: validated.status,
      };
      throw err;
    }

    validatedResults.set(depId, validated);
  }

  // Build items deterministically in fixed phase order and then by path/file/text
  const changedFiles = [];
  const interfaces = [];
  const decisions = [];
  const openFindings = [];

  for (const depId of orderedFromPhases) {
    const res = validatedResults.get(depId);

    if (include.includes('changed_files') && Array.isArray(res.changed_files)) {
      const sorted = [...res.changed_files].sort((a, b) => a.path.localeCompare(b.path));
      for (const item of sorted) {
        changedFiles.push({
          phase_id: depId,
          path: item.path,
          sha256: item.sha256,
          provenance: 'engine',
        });
      }
    }

    if (include.includes('interfaces') && Array.isArray(res.interfaces)) {
      const sorted = [...res.interfaces].sort((a, b) => a.path.localeCompare(b.path));
      for (const item of sorted) {
        interfaces.push({
          phase_id: depId,
          path: item.path,
          exports: [...item.exports].sort(),
          provenance: 'engine',
        });
      }
    }

    if (include.includes('decisions') && Array.isArray(res.decisions)) {
      const sorted = [...res.decisions].sort((a, b) => a.text.localeCompare(b.text));
      for (const item of sorted) {
        decisions.push({
          phase_id: depId,
          text: item.text,
          source: item.source,
          non_authoritative: true,
        });
      }
    }

    if (include.includes('open_findings') && Array.isArray(res.open_findings)) {
      const sorted = [...res.open_findings].sort((a, b) => a.file.localeCompare(b.file) || a.problem.localeCompare(b.problem));
      for (const item of sorted) {
        openFindings.push({
          phase_id: depId,
          file: item.file,
          problem: item.problem,
        });
      }
    }
  }

  const pack = {
    phase_id: phaseId,
    from_phases: orderedFromPhases,
    truncated: false,
    omitted: {
      decisions: 0,
      open_findings: 0,
      interfaces: 0,
      changed_files: 0,
    },
  };

  if (include.includes('changed_files')) pack.changed_files = changedFiles;
  if (include.includes('interfaces')) pack.interfaces = interfaces;
  if (include.includes('decisions')) pack.decisions = decisions;
  if (include.includes('open_findings')) pack.open_findings = openFindings;

  const packBytes = () => Buffer.byteLength(canonicalJson(pack), 'utf8');

  if (packBytes() > max_bytes) {
    pack.truncated = true;
    // Order of truncation:
    // 1. decisions (from the end)
    while (packBytes() > max_bytes && pack.decisions?.length > 0) {
      pack.decisions.pop();
      pack.omitted.decisions++;
    }
    // 2. open_findings (from the end)
    while (packBytes() > max_bytes && pack.open_findings?.length > 0) {
      pack.open_findings.pop();
      pack.omitted.open_findings++;
    }
    // 3. interfaces (from the end)
    while (packBytes() > max_bytes && pack.interfaces?.length > 0) {
      pack.interfaces.pop();
      pack.omitted.interfaces++;
    }
    // 4. changed_files (from the end)
    while (packBytes() > max_bytes && pack.changed_files?.length > 0) {
      pack.changed_files.pop();
      pack.omitted.changed_files++;
    }
  }

  const serialized = canonicalJson(pack);
  const bytes = Buffer.byteLength(serialized, 'utf8');
  const hash = sha256(serialized);

  return {
    pack: Object.freeze(pack),
    sha256: hash,
    bytes,
    truncated: pack.truncated,
  };
}
