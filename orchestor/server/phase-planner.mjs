// Phase planner module: converts a supervisor IA proposal into a strictly validated phased plan.
//
// Core rule: the supervisor proposes, the engine decides.
// The objective, test contract and global limits are set by the operator (policy), never by the IA.

import {
  MAX_REPAIRS,
  MISSION_IMPLEMENTERS,
  MISSION_TEST_CONTRACTS,
  TIMEOUT_BOUNDS,
  invocationBudget,
  validPhasedPath,
  validProjectRoot,
} from './mission-orchestration.mjs';
import {
  CONTEXT_SECTIONS,
  OBJECTIVE_VERIFICATION_KINDS,
  phasedPlanHash,
  validatePhasedPlan,
  requireExactKeys,
} from './phased-plan.mjs';
import { qualityLines } from './quality-bar.mjs';
import { modulePromptLines, resolveModuleSelection } from './catalogo.mjs';

export const MAX_PROPOSAL_BYTES = 65536;
export const MAX_PROMPT_FILES = 400;

// Module-level WeakSet recording policies that passed validatePlannerPolicy
const VALIDATED_POLICIES = new WeakSet();

function fail(code, detail) {
  const error = new Error(code);
  if (detail !== undefined) error.detail = detail;
  throw error;
}

function requireValidatedPolicy(policy, path = 'policy') {
  if (!policy || typeof policy !== 'object' || !VALIDATED_POLICIES.has(policy)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'POLICY_NOT_VALIDATED', path });
  }
}

const closedObject = properties => Object.freeze({
  type: 'object',
  properties: Object.freeze(properties),
  required: Object.freeze(Object.keys(properties)),
  additionalProperties: false,
});

function isPathAllowed(filePath, allowedPrefixes) {
  return validPhasedPath(filePath, allowedPrefixes);
}

/**
 * Validates and freezes an operator planner policy.
 * Exact keys required:
 *   { implementers, test_contract, max_total_invocations, timeout_per_invocation_ms, max_phases, max_repairs, allowed_prefixes, package_roots?, test_network?, phase_supervisor?, audit_context?, error_memory?, quality_bar? }
 */
export function validatePlannerPolicy(policy) {
  if (!policy || typeof policy !== 'object' || Array.isArray(policy)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'NOT_AN_OBJECT', path: '$' });
  }

  requireExactKeys(
    'PLANNER_POLICY_INVALID',
    policy,
    [
      'implementers',
      'test_contract',
      'max_total_invocations',
      'timeout_per_invocation_ms',
      'max_phases',
      'max_repairs',
      'allowed_prefixes',
      ...(Object.hasOwn(policy, 'package_roots') ? ['package_roots'] : []),
      ...(Object.hasOwn(policy, 'test_network') ? ['test_network'] : []),
      ...(Object.hasOwn(policy, 'phase_supervisor') ? ['phase_supervisor'] : []),
      ...(Object.hasOwn(policy, 'claude_profile') ? ['claude_profile'] : []),
      ...(Object.hasOwn(policy, 'audit_context') ? ['audit_context'] : []),
      ...(Object.hasOwn(policy, 'frontend_checks') ? ['frontend_checks'] : []),
      ...(Object.hasOwn(policy, 'error_memory') ? ['error_memory'] : []),
      ...(Object.hasOwn(policy, 'quality_bar') ? ['quality_bar'] : []),
      ...(Object.hasOwn(policy, 'spec_files') ? ['spec_files'] : []),
      ...(Object.hasOwn(policy, 'spec_context') ? ['spec_context'] : []),
    ],
    '$'
  );

  // implementers: non-empty array of strings from MISSION_IMPLEMENTERS without duplicates
  if (!Array.isArray(policy.implementers) || policy.implementers.length < 1) {
    fail('PLANNER_POLICY_INVALID', { reason: 'IMPLEMENTERS', path: 'implementers' });
  }
  const seenImplementers = new Set();
  for (let i = 0; i < policy.implementers.length; i++) {
    const imp = policy.implementers[i];
    if (typeof imp !== 'string' || !MISSION_IMPLEMENTERS.includes(imp)) {
      fail('PLANNER_POLICY_INVALID', {
        reason: 'UNKNOWN_IMPLEMENTER',
        path: `implementers[${i}]`,
        value: imp,
        allowed: MISSION_IMPLEMENTERS,
      });
    }
    if (seenImplementers.has(imp)) {
      fail('PLANNER_POLICY_INVALID', {
        reason: 'DUPLICATE_IMPLEMENTER',
        path: `implementers[${i}]`,
        value: imp,
      });
    }
    seenImplementers.add(imp);
  }

  // test_contract: must exist in MISSION_TEST_CONTRACTS
  if (typeof policy.test_contract !== 'string' || !Object.hasOwn(MISSION_TEST_CONTRACTS, policy.test_contract)) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'UNKNOWN_TEST_CONTRACT',
      path: 'test_contract',
      value: policy.test_contract ?? null,
      allowed: Object.keys(MISSION_TEST_CONTRACTS),
    });
  }

  // max_total_invocations: integer 1..60
  if (
    !Number.isInteger(policy.max_total_invocations) ||
    policy.max_total_invocations < 1 ||
    policy.max_total_invocations > 60
  ) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'MAX_TOTAL_INVOCATIONS',
      path: 'max_total_invocations',
      value: policy.max_total_invocations ?? null,
      min: 1,
      max: 60,
    });
  }

  // timeout_per_invocation_ms: integer within TIMEOUT_BOUNDS
  if (
    !Number.isInteger(policy.timeout_per_invocation_ms) ||
    policy.timeout_per_invocation_ms < TIMEOUT_BOUNDS.min ||
    policy.timeout_per_invocation_ms > TIMEOUT_BOUNDS.max
  ) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'TIMEOUT',
      path: 'timeout_per_invocation_ms',
      value: policy.timeout_per_invocation_ms ?? null,
      min: TIMEOUT_BOUNDS.min,
      max: TIMEOUT_BOUNDS.max,
    });
  }

  // max_phases: integer 1..6
  if (
    !Number.isInteger(policy.max_phases) ||
    policy.max_phases < 1 ||
    policy.max_phases > 6
  ) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'MAX_PHASES',
      path: 'max_phases',
      value: policy.max_phases ?? null,
      min: 1,
      max: 6,
    });
  }

  // max_repairs: integer 0..MAX_REPAIRS
  if (
    !Number.isInteger(policy.max_repairs) ||
    policy.max_repairs < 0 ||
    policy.max_repairs > MAX_REPAIRS
  ) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'MAX_REPAIRS',
      path: 'max_repairs',
      value: policy.max_repairs ?? null,
      min: 0,
      max: MAX_REPAIRS,
    });
  }

  // allowed_prefixes: non-empty array of valid prefix strings without traversal
  if (!Array.isArray(policy.allowed_prefixes) || policy.allowed_prefixes.length < 1 || policy.allowed_prefixes.length > 12) {
    fail('PLANNER_POLICY_INVALID', {
      reason: 'ALLOWED_PREFIXES',
      path: 'allowed_prefixes',
    });
  }
  for (let i = 0; i < policy.allowed_prefixes.length; i++) {
    const p = policy.allowed_prefixes[i];
    if (!validProjectRoot(p)) {
      fail('PLANNER_POLICY_INVALID', {
        reason: 'INVALID_PREFIX',
        path: `allowed_prefixes[${i}]`,
        value: p,
      });
    }
    if (policy.allowed_prefixes.slice(0, i).some(other => p.toLowerCase().startsWith(other.toLowerCase()) || other.toLowerCase().startsWith(p.toLowerCase()))) {
      fail('PLANNER_POLICY_INVALID', { reason: 'OVERLAPPING_PREFIX', path: `allowed_prefixes[${i}]`, value: p });
    }
  }

  const packageRoots = policy.package_roots;
  const frontendChecks = policy.frontend_checks;
  let auditContext;
  if (policy.audit_context !== undefined) {
    requireExactKeys('PLANNER_POLICY_INVALID', policy.audit_context, ['max_file_bytes', 'max_total_bytes'], 'audit_context');
    if (!Number.isInteger(policy.audit_context.max_file_bytes) || policy.audit_context.max_file_bytes < 1 || policy.audit_context.max_file_bytes > 1024 * 1024 ||
        !Number.isInteger(policy.audit_context.max_total_bytes) || policy.audit_context.max_total_bytes < 1 || policy.audit_context.max_total_bytes > 4 * 1024 * 1024) {
      fail('PLANNER_POLICY_INVALID', { reason: 'AUDIT_CONTEXT', path: 'audit_context', max_file_bytes: policy.audit_context.max_file_bytes ?? null, max_total_bytes: policy.audit_context.max_total_bytes ?? null });
    }
    auditContext = Object.freeze({ ...policy.audit_context });
  }
  if (policy.error_memory !== undefined) {
    requireExactKeys('PLANNER_POLICY_INVALID', policy.error_memory, ['allow_imported'], 'error_memory');
    if (typeof policy.error_memory.allow_imported !== 'boolean') fail('PLANNER_POLICY_INVALID', { reason: 'ERROR_MEMORY', path: 'error_memory.allow_imported' });
  }
  if (policy.test_network !== undefined && !['none', 'unix'].includes(policy.test_network)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'TEST_NETWORK', path: 'test_network', value: policy.test_network });
  }
  if (policy.phase_supervisor !== undefined && !['model', 'derived'].includes(policy.phase_supervisor)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'PHASE_SUPERVISOR', path: 'phase_supervisor', value: policy.phase_supervisor });
  }
  if (packageRoots !== undefined && (!Array.isArray(packageRoots) || packageRoots.length > 12)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'PACKAGE_ROOTS', path: 'package_roots' });
  }
  const seenPackageRoots = new Set();
  for (const [index, root] of (packageRoots ?? []).entries()) {
    const normalized = root === './' ? '' : root;
    if (typeof normalized !== 'string' || normalized !== '' && !validProjectRoot(normalized) ||
      normalized !== '' && !policy.allowed_prefixes.some(prefix => prefix.toLowerCase() === normalized.toLowerCase()) ||
      seenPackageRoots.has(normalized.toLowerCase())) {
      fail('PLANNER_POLICY_INVALID', { reason: 'PACKAGE_ROOT', path: `package_roots[${index}]`, value: root });
    }
    seenPackageRoots.add(normalized.toLowerCase());
  }
  if (frontendChecks !== undefined) {
    requireExactKeys('PLANNER_POLICY_INVALID', frontendChecks, ['package_root', 'build', 'vitest'], 'frontend_checks');
    if (typeof frontendChecks.package_root !== 'string' || !validProjectRoot(frontendChecks.package_root) ||
      !packageRoots?.includes(frontendChecks.package_root) || frontendChecks.build !== true || frontendChecks.vitest !== true) {
      fail('PLANNER_POLICY_INVALID', { reason: 'FRONTEND_CHECKS', path: 'frontend_checks' });
    }
  }
  if (policy.quality_bar !== undefined && policy.quality_bar !== 'required') {
    fail('PLANNER_POLICY_INVALID', { reason: 'QUALITY_BAR', path: 'quality_bar', value: policy.quality_bar });
  }
  if (policy.claude_profile !== undefined && !['standard', 'lean'].includes(policy.claude_profile)) {
    fail('PLANNER_POLICY_INVALID', { reason: 'CLAUDE_PROFILE', path: 'claude_profile', value: policy.claude_profile });
  }
  if (policy.spec_files !== undefined && !['off', 'advisory', 'required'].includes(policy.spec_files)) fail('PLANNER_POLICY_INVALID', { reason: 'SPEC_FILES', path: 'spec_files', value: policy.spec_files });
  let specContext = { max_spec_bytes: 4096, max_total_bytes: 32 * 1024 };
  if (policy.spec_context !== undefined) {
    requireExactKeys('PLANNER_POLICY_INVALID', policy.spec_context, ['max_spec_bytes', 'max_total_bytes'], 'spec_context');
    if (!Number.isInteger(policy.spec_context.max_spec_bytes) || policy.spec_context.max_spec_bytes < 1 || policy.spec_context.max_spec_bytes > 4096 ||
      !Number.isInteger(policy.spec_context.max_total_bytes) || policy.spec_context.max_total_bytes < 1 || policy.spec_context.max_total_bytes > 32 * 1024) fail('PLANNER_POLICY_INVALID', { reason: 'SPEC_CONTEXT', path: 'spec_context' });
    specContext = { ...policy.spec_context };
  }

  const frozenPolicy = Object.freeze({
    implementers: Object.freeze([...policy.implementers]),
    test_contract: policy.test_contract,
    max_total_invocations: policy.max_total_invocations,
    timeout_per_invocation_ms: policy.timeout_per_invocation_ms,
    max_phases: policy.max_phases,
    max_repairs: policy.max_repairs,
    allowed_prefixes: Object.freeze([...policy.allowed_prefixes]),
    ...(packageRoots === undefined ? {} : { package_roots: Object.freeze(packageRoots.map(root => root === './' ? '' : root)) }),
    test_network: policy.test_network ?? 'none',
    phase_supervisor: policy.phase_supervisor ?? 'model',
    claude_profile: policy.claude_profile ?? 'standard',
    audit_context: auditContext ?? Object.freeze({ max_file_bytes: 24 * 1024, max_total_bytes: 96 * 1024 }),
    ...(frontendChecks === undefined ? {} : { frontend_checks: Object.freeze({ ...frontendChecks }) }),
    ...(policy.error_memory === undefined ? {} : { error_memory: Object.freeze({ allow_imported: policy.error_memory.allow_imported }) }),
    ...(policy.quality_bar === undefined ? {} : { quality_bar: 'required' }),
    spec_files: policy.spec_files ?? 'off',
    spec_context: Object.freeze(specContext),
  });

  VALIDATED_POLICIES.add(frozenPolicy);
  return frozenPolicy;
}

/**
 * Returns a deeply closed JSON Schema (additionalProperties: false at all levels)
 * for the supervisor reply: { phases: [...] }.
 * Does not include schema, objective, test_contract or global limits.
 * The 'agent' field is an enum matching policy.implementers.
 * Requires policy to have passed validatePlannerPolicy.
 */
export function phasedPlannerSchema(policy, { quality = null, catalog = null } = {}) {
  requireValidatedPolicy(policy, 'policy');
  const implementersEnum = [...policy.implementers];
  const id = { type: 'string', minLength: 2, maxLength: 41, pattern: '^[a-z0-9][a-z0-9-]{1,40}$' };
  const text = maxLength => ({ type: 'string', minLength: 1, maxLength, pattern: '^(?=.*\\S)[^\\x00-\\x1f\\x7f]+$' });
  const segment = String.raw`(?!\.)(?![nN][oO][dD][eE]_[mM][oO][dD][uU][lL][eE][sS](?:/|$))[^/\x00-\x1f*?\[\]{}\\"'\x60$]+`;
  const escapeRegex = value => value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const prefixes = policy.allowed_prefixes.flatMap(root => [escapeRegex(root), [...root].map(char => /[a-z]/i.test(char) ? `[${char.toLowerCase()}${char.toUpperCase()}]` : escapeRegex(char)).join('')]).join('|');
  const path = {
    type: 'string', minLength: 1, maxLength: 200,
    pattern: `^(?:${prefixes})(?:${segment}/)*${segment}$`,
  };
  const protectedName = String.raw`(?:\.[eE][nN][vV](?:\.[^/]*)?|[pP][aA][cC][kK][aA][gG][eE](?:-[lL][oO][cC][kK])?\.[jJ][sS][oO][nN]|[^/]*\.(?:[pP][eE][mM]|[kK][eE][yY]))`;
  const writePath = { ...path, pattern: `^(?:${prefixes})(?:${segment}/)*(?!${protectedName}$)${segment}$` };

  return closedObject({
    phases: {
      type: 'array',
      minItems: 1,
      maxItems: policy.max_phases,
      items: closedObject({
        id,
        title: text(120),
        depends_on: {
          type: 'array',
          maxItems: policy.max_phases - 1,
          uniqueItems: true,
          items: id,
        },
        assignments: {
          type: 'array',
          minItems: 1,
          maxItems: policy.implementers.length,
          items: {
            type: 'object',
            properties: {
            id,
            agent: { type: 'string', enum: implementersEnum },
            write_scope: {
              type: 'array',
              minItems: 1,
              maxItems: 12,
              uniqueItems: true,
              items: writePath,
            },
            ...(quality || policy.phase_supervisor === 'derived' ? { instructions: { ...text(600), minLength: 12 } } : {}),
            },
            required: ['id', 'agent', 'write_scope', ...(quality ? ['instructions'] : [])],
            additionalProperties: false,
          },
        },
        objectives: {
          type: 'array',
          minItems: 1,
          maxItems: 8,
          items: closedObject({
            id,
            statement: text(300),
            verification: closedObject({
              kind: { type: 'string', enum: [...OBJECTIVE_VERIFICATION_KINDS] },
              path,
            }),
          }),
        },
        limits: closedObject({ max_repairs: { type: 'integer', minimum: 0, maximum: policy.max_repairs } }),
        context: closedObject({
          from_phases: {
            type: 'array',
            maxItems: policy.max_phases - 1,
            uniqueItems: true,
            items: id,
          },
          include: {
            type: 'array',
            minItems: 1,
            maxItems: CONTEXT_SECTIONS.length,
            uniqueItems: true,
            items: {
              type: 'string',
              enum: [...CONTEXT_SECTIONS],
            },
          },
          max_bytes: { type: 'integer', minimum: 1024, maximum: 16384 },
        }),
      }),
    },
    modulos: { type: 'array', maxItems: 12, uniqueItems: true, items: { type: 'string', enum: catalog?.modules.map(module => module.id) ?? [] } },
  });
}

/**
 * Constructs the deterministic supervisor prompt for phased planning.
 * Truncates repository files to at most MAX_PROMPT_FILES (400) and indicates omitted count.
 * Requires policy to have passed validatePlannerPolicy.
 */
export function phasedPlannerPrompt({ objective, files, policy, quality = null, catalog = null, specContext = '' }) {
  requireValidatedPolicy(policy, 'policy');

  if (typeof objective !== 'string' || !objective.trim()) {
    fail('PLANNER_PROMPT_INVALID', { reason: 'OBJECTIVE_REQUIRED', path: 'objective' });
  }
  if (!Array.isArray(files)) {
    fail('PLANNER_PROMPT_INVALID', { reason: 'FILES_ARRAY_REQUIRED', path: 'files' });
  }

  const normalizedObjective = objective.trim();
  const maxFiles = MAX_PROMPT_FILES;
  const shownFiles = files.slice(0, maxFiles);
  const omitted = files.length - shownFiles.length;

  const fileLines = shownFiles.map(f => `- ${f}`).join('\n');
  const filesBlock = omitted > 0
    ? `Repository files (${shownFiles.length} listed, ${omitted} omitted):\n${fileLines}`
    : `Repository files (${shownFiles.length} listed):\n${fileLines}`;

  const implementersStr = policy.implementers.join(', ');
  const prefixesStr = policy.allowed_prefixes.join(', ');

  const lines = [
    'You are the Supervisor for ORCHESTOR phased planning. Propose a multi-phase plan for the mission.',
    '',
    `Mission Objective: ${normalizedObjective}`,
    `Test Acceptance Contract: ${policy.test_contract}`,
    `Maximum Phases Allowed: ${policy.max_phases}`,
    `Allowed Implementer Agents: ${implementersStr}`,
    `Allowed File Path Prefixes: ${prefixesStr}`,
    `Maximum Repairs Per Phase: ${policy.max_repairs}`,
    `Maximum Provider Invocations Across Phases: ${policy.max_total_invocations} (the engine computes each phase budget; do not include max_provider_invocations)`,
    ...(catalog ? [`Módulos disponibles (${catalog.catalog_sha256}):\n${modulePromptLines(catalog).join('\n')}`, 'Choose modules that cover the requested needs; assign implementers only missing work and adjustments. Installed module files are already tested.'] : []),
    ...(specContext ? [specContext, 'All the context you need is in this prompt. You have no tools.'] : []),
    ...(quality ? [`Quality bar (file SHA-256 ${quality.sha256}; ${quality.rules.length} rules):\n${qualityLines(quality.rules)}`] : []),
    '',
    filesBlock,
    '',
    'Instructions:',
    `1. Decompose the mission into sequential or parallel phases (at most ${policy.max_phases} phases).`,
    '2. Each phase must define verifiable objectives, assignments to authorized implementers, isolated write scopes, budget limits, and context dependencies.',
    `3. All file paths in write_scope and verification.path MUST start with an allowed prefix (${prefixesStr}).`,
    ...(policy.spec_files !== 'off' ? ['For every phase that touches an area, include that area’s SPEC.md in exactly one assignment write_scope, owned by the assignment touching the most files in that area.'] : []),
    '4. Output format: Return EXACTLY a single valid JSON object satisfying the phased planner schema: { "phases": [...], "modulos": [] }.',
    '5. Do NOT include markdown code blocks (no ``` or ```json), explanations, notes, or any text before or after the JSON object.',
    '6. Do NOT include root schema, objective, test_contract, or global limits in your JSON reply (these are operator-controlled and will be attached by the engine).',
    '7. Phase IDs must be unique across the plan; assignment IDs and objective IDs must be unique within each phase. A phase depends_on only existing phase IDs; dependencies must form a cycle-free graph.',
    '8. Each objective statement must be one verifiable sentence of at most 300 characters, with no control characters. Titles are nonblank, at most 120 characters, with no control characters.',
    '9. File paths are explicit relative files, at most 200 characters: no traversal, hidden segments, node_modules segments, globs, control characters, or directory-only paths. Never write .env or .env.*, *.pem, *.key, package.json or package-lock.json in any allowed root. Write scopes cannot overlap within a phase. A later phase may reuse a file only if it depends on the earlier phase.',
    '10. For test_file verification, use a path under tests/ (including backend/tests/ or frontend/tests/) in this phase write_scope or a dependency write_scope. context.from_phases may name only dependencies; context.include has no duplicates.',
    '11. Choose max_repairs within the policy. The engine computes max_provider_invocations deterministically from assignments and repairs, and enforces the global budget. Agents cannot repeat within a phase.',
    '12. Prefer layers: data → API → interface → integration. State the interface contract between phases: the exported file, function or data shape that the next phase will consume.',
    ...(quality ? ['For each assignment add "instructions" (12–600 characters) describing the missing work required by its applicable quality rules. Include rule IDs, cover needed capabilities across phases, and keep all files within write_scope. The user objective remains unchanged.'] : []),
    ...(policy.phase_supervisor === 'derived' ? ['For phase_supervisor=derived, provide 12–600 character instructions for each assignment; ORCHESTOR may use them directly without a planning call. If any assignment lacks instructions, ORCHESTOR falls back to the model for that phase.'] : []),
    ...(policy.package_roots?.length ? [`13. Operator-committed npm lockfiles are installed by the engine in ${policy.package_roots.map(root => root || './').join(', ')}. Agents must not run npm install or edit package.json/package-lock.json. Request new dependencies for operator approval.`] : []),
    'If the objective requires reusing or extending an existing file and that file lacks the needed behavior, put it in an implementer write_scope. For example, extending src/services/api.js requires that file in scope even when the objective omits the frontend/ prefix.',
    'Frontend convention: pure logic uses node:test in *-lib.test.js; React components use Vitest in *.test.jsx. Keep the runners from collecting one another\'s files.',
    ...(catalog ? ['12. Do not rewrite installed module files outside their listed puntos de ajuste. Extend modules from app-owned files and leave reusable module code intact unless a listed adjustment requires a change.'] : []),
  ];
  if (policy.claude_profile === 'lean') {
    const filesAt = lines.indexOf(filesBlock);
    return [...lines.slice(0, 2), ...lines.slice(3, filesAt), lines[2], ...lines.slice(filesAt)].join('\n');
  }
  return lines.join('\n');
}

/**
 * Parses and validates the supervisor phased plan proposal against the operator policy and schema,
 * attaches engine-controlled properties, validates via validatePhasedPlan, and computes stable hash.
 * Returns { plan, plan_sha256 }.
 * Requires policy to have passed validatePlannerPolicy.
 */
export function parsePhasedPlanProposal(text, { objective, policy, quality = null, catalog = null }) {
  requireValidatedPolicy(policy, 'policy');

  if (typeof text !== 'string') {
    fail('PHASED_PROPOSAL_INVALID', { reason: 'NOT_JSON', path: '$' });
  }

  const byteLength = Buffer.byteLength(text, 'utf8');
  if (byteLength < 1 || byteLength > MAX_PROPOSAL_BYTES) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: byteLength > MAX_PROPOSAL_BYTES ? 'PAYLOAD_LIMIT' : 'NOT_JSON',
      path: '$',
      bytes: byteLength,
      max_bytes: MAX_PROPOSAL_BYTES,
    });
  }

  // Must be EXACTLY a JSON object with optional whitespace around
  const trimmed = text.trim();
  if (!trimmed.startsWith('{') || !trimmed.endsWith('}') || trimmed.includes('```')) {
    fail('PHASED_PROPOSAL_INVALID', { reason: 'NOT_JSON', path: '$' });
  }

  let parsed;
  try {
    parsed = JSON.parse(trimmed);
  } catch (err) {
    fail('PHASED_PROPOSAL_INVALID', { reason: 'NOT_JSON', path: '$', cause: err.message });
  }

  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    fail('PHASED_PROPOSAL_INVALID', { reason: 'NOT_JSON', path: '$' });
  }

  // `modulos` is optional for older supervisors; omitted means no catalog modules.
  const presentKeys = Object.keys(parsed);
  const unexpectedKeys = presentKeys.filter(k => !['phases', 'modulos'].includes(k)).sort();
  if (unexpectedKeys.length > 0) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: 'UNEXPECTED_KEYS',
      path: '$',
      keys: unexpectedKeys,
    });
  }

  if (!presentKeys.includes('phases')) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: 'MISSING_KEYS',
      path: '$',
      keys: ['phases'],
    });
  }

  if (!Array.isArray(parsed.phases)) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: 'NOT_AN_ARRAY',
      path: 'phases',
    });
  }
  const requestedModules = parsed.modulos ?? [];
  const catalogIds = new Set(catalog?.modules.map(module => module.id) ?? []);
  if (!Array.isArray(requestedModules) || requestedModules.length > 12 || new Set(requestedModules).size !== requestedModules.length || requestedModules.some(id => typeof id !== 'string' || !catalogIds.has(id))) {
    fail('PHASED_PROPOSAL_INVALID', { reason: 'UNKNOWN_MODULE', path: 'modulos', value: requestedModules });
  }

  // Policy check: number of phases <= policy.max_phases
  if (parsed.phases.length > policy.max_phases) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: 'TOO_MANY_PHASES',
      path: 'phases',
      max: policy.max_phases,
      actual: parsed.phases.length,
    });
  }

  // Policy check for each phase
  for (let i = 0; i < parsed.phases.length; i++) {
    const phase = parsed.phases[i];

    // max_repairs of each phase <= policy.max_repairs
    if (phase?.limits?.max_repairs !== undefined && phase.limits.max_repairs > policy.max_repairs) {
      fail('PHASED_PROPOSAL_INVALID', {
        reason: 'REPAIRS_OVER_POLICY',
        path: `phases[${i}].limits.max_repairs`,
        max: policy.max_repairs,
        actual: phase.limits.max_repairs,
      });
    }

    // Assignments checks
    if (Array.isArray(phase?.assignments)) {
      for (let j = 0; j < phase.assignments.length; j++) {
        const assignment = phase.assignments[j];
        // Agent check
        if (assignment?.agent !== undefined && !policy.implementers.includes(assignment.agent)) {
          fail('PHASED_PROPOSAL_INVALID', {
            reason: 'AGENT_NOT_ALLOWED',
            path: `phases[${i}].assignments[${j}].agent`,
            agent: assignment.agent,
            allowed: policy.implementers,
          });
        }
        if ((quality && typeof assignment?.instructions !== 'string') || (assignment?.instructions !== undefined &&
            (typeof assignment.instructions !== 'string' || assignment.instructions.length < 12 || assignment.instructions.length > 600))) {
          fail('PHASED_PROPOSAL_INVALID', { reason: 'QUALITY_INSTRUCTIONS', path: `phases[${i}].assignments[${j}].instructions` });
        }
        if (!quality && policy.phase_supervisor !== 'derived' && Object.hasOwn(assignment ?? {}, 'instructions')) {
          fail('PHASED_PROPOSAL_INVALID', { reason: 'UNEXPECTED_KEYS', path: `phases[${i}].assignments[${j}]`, keys: ['instructions'] });
        }
        // Write scope check
        if (Array.isArray(assignment?.write_scope)) {
          for (let k = 0; k < assignment.write_scope.length; k++) {
            const filePath = assignment.write_scope[k];
            if (!isPathAllowed(filePath, policy.allowed_prefixes)) {
              fail('PHASED_PROPOSAL_INVALID', {
                reason: 'PATH_NOT_ALLOWED',
                path: `phases[${i}].assignments[${j}].write_scope[${k}]`,
                file: filePath,
                allowed_prefixes: policy.allowed_prefixes,
              });
            }
          }
        }
      }
    }

    // Objectives verification.path check
    if (Array.isArray(phase?.objectives)) {
      for (let o = 0; o < phase.objectives.length; o++) {
        const obj = phase.objectives[o];
        const vPath = obj?.verification?.path;
        if (vPath !== undefined) {
          if (!isPathAllowed(vPath, policy.allowed_prefixes)) {
            fail('PHASED_PROPOSAL_INVALID', {
              reason: 'PATH_NOT_ALLOWED',
              path: `phases[${i}].objectives[${o}].verification.path`,
              file: vPath,
              allowed_prefixes: policy.allowed_prefixes,
            });
          }
        }
      }
    }
  }

  // Engine completes schema, objective (from user), test_contract and limits (from policy)
  const phases = parsed.phases.map((phase, index) => {
    if (!phase || typeof phase !== 'object' || !phase.limits || typeof phase.limits !== 'object') return phase;
    const unknown = Object.keys(phase.limits).filter(key => !['max_repairs', 'max_provider_invocations'].includes(key));
    if (unknown.length) fail('PHASED_PROPOSAL_INVALID', { reason: 'UNEXPECTED_KEYS', path: `phases[${index}].limits`, keys: unknown });
    return { ...phase, limits: { ...phase.limits } };
  });
  const specScope = [];
  if (policy.spec_files !== 'off') {
    const selected = catalog ? resolveModuleSelection(catalog, requestedModules) : [];
    const areaFor = path => path.startsWith('docs/') || path.endsWith('/SPEC.md') || path === 'SPEC.md' ? null :
      selected.find(id => catalog?.modules.find(module => module.id === id)?.files.some(file => file.path === path) ||
        path.startsWith(`backend/src/modulos/${id}/`) || path.startsWith(`frontend/src/modulos/${id}/`)) ?? 'app';
    for (let i = 0; i < phases.length; i++) {
      const phase = phases[i], areas = [...new Set(phase.assignments.flatMap(assignment => assignment.write_scope.map(areaFor)).filter(Boolean))];
      for (const area of areas) {
        const path = area === 'app' ? 'backend/SPEC.md' : `backend/src/modulos/${area}/SPEC.md`;
        if (phase.assignments.some(assignment => assignment.write_scope.includes(path))) continue;
        const owner = phase.assignments.map((assignment, order) => ({ assignment, order,
          count: assignment.write_scope.filter(file => areaFor(file) === area).length })).filter(entry => entry.count).sort((a, b) => b.count - a.count || a.order - b.order)[0];
        const earlier = phases.slice(0, i).some(previous => previous.assignments.some(assignment => assignment.write_scope.includes(path)));
        if (earlier && !phase.depends_on.some(id => phases.slice(0, i).find(previous => previous.id === id)?.assignments.some(assignment => assignment.write_scope.includes(path)))) {
          specScope.push({ phase_id: phase.id, path, reason: 'PARALLEL_OVERLAP' });
          continue;
        }
        owner.assignment.write_scope.push(path);
        specScope.push({ phase_id: phase.id, assignment_id: owner.assignment.id, path });
      }
    }
  }
  const proposedBudgets = phases.map(phase => phase?.limits?.max_provider_invocations ?? null);
  for (const phase of phases) {
    if (!phase?.limits || !Array.isArray(phase.assignments) || phase.assignments.length < 1 || phase.assignments.length > policy.implementers.length || !Number.isInteger(phase.limits.max_repairs)) continue;
    const derived = policy.phase_supervisor === 'derived' && phase.assignments.every(assignment => typeof assignment.instructions === 'string');
    phase.limits.max_provider_invocations = invocationBudget(phase.assignments.length, phase.limits.max_repairs) - Number(derived);
  }
  while (phases.reduce((sum, phase) => sum + (phase?.limits?.max_provider_invocations ?? 0), 0) > policy.max_total_invocations) {
    const last = phases.at(-1);
    if (!last?.limits || last.limits.max_repairs <= 0) fail('PLAN_BUDGET_EXHAUSTED', { reason: 'PLAN_BUDGET_EXHAUSTED', limit: policy.max_total_invocations });
    last.limits.max_repairs--;
    const derived = policy.phase_supervisor === 'derived' && last.assignments.every(assignment => typeof assignment.instructions === 'string');
    last.limits.max_provider_invocations = invocationBudget(last.assignments.length, last.limits.max_repairs) - Number(derived);
  }
  const candidatePlan = {
    schema: 'orchestor.phased-plan/v1',
    objective,
    test_contract: policy.test_contract,
    limits: {
      max_total_invocations: policy.max_total_invocations,
      timeout_per_invocation_ms: policy.timeout_per_invocation_ms,
    },
    phases,
    ...(catalog ? { modulos: resolveModuleSelection(catalog, requestedModules) } : {}),
  };

  let plan;
  try {
    plan = validatePhasedPlan(candidatePlan, { implementers: policy.implementers, allowedPrefixes: policy.allowed_prefixes, packageRoots: policy.package_roots ?? [], phaseSupervisor: policy.phase_supervisor });
  } catch (err) {
    fail('PHASED_PROPOSAL_INVALID', {
      reason: 'PLAN_INVALID',
      path: err.detail?.path ?? '$',
      cause: err.detail ?? err.message,
    });
  }

  const plan_sha256 = phasedPlanHash(plan);

  return Object.freeze({
    plan,
    plan_sha256,
    proposedBudgets: Object.freeze(proposedBudgets),
    computedBudgets: Object.freeze(plan.phases.map(phase => phase.limits.max_provider_invocations)),
    requestedModules: Object.freeze([...requestedModules]),
    resolvedModules: plan.modulos ?? Object.freeze([]),
    spec_scope: Object.freeze(specScope),
  });
}
