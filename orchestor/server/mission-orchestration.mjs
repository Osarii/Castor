// Mission contracts between Claude Supervisor, the implementers (Codex CLI, Antigravity CLI) and Claude Auditor.
//
// Every model output crossing a boundary is parsed here and validated deterministically:
//  - the Supervisor may only split the objective into explicit, disjoint file scopes under src/ and tests/;
//  - an implementer's result is accepted only through the engine's own scope audit of its worktree;
//  - the Auditor judges one immutable candidate commit and answers PASS, REPAIR or BLOCK;
//  - the engine, never the Supervisor, decides VERIFIED.
import { createHash } from 'node:crypto';

export const MISSION_SCHEMA = 'orchestor.mission/v1';
export const MISSION_IMPLEMENTERS = Object.freeze(['codex', 'antigravity']);
export const MISSION_ROOTS = Object.freeze(['src/', 'tests/']);
export const MAX_REPAIRS = 2;
export const AUDIT_VERDICTS = Object.freeze(['PASS', 'REPAIR', 'BLOCK']);

const sha256 = value => createHash('sha256').update(value).digest('hex');
const fail = (code, detail) => { const error = new Error(code); if (detail !== undefined) error.detail = detail; throw error; };
const object = value => value && typeof value === 'object' && !Array.isArray(value);
const exactKeys = (value, keys) => object(value) && Object.keys(value).sort().join(',') === [...keys].sort().join(',');

/** Upper bound of provider invocations: supervisor + implementers + audit, plus per repair cycle every implementer and one audit. */
export function invocationBudget(implementers, maxRepairs = MAX_REPAIRS) {
  if (!Number.isInteger(implementers) || implementers < 1 || implementers > MISSION_IMPLEMENTERS.length) fail('MISSION_IMPLEMENTERS');
  return 1 + implementers + 1 + maxRepairs * (implementers + 1);
}

const JSON_FENCE = /```json[ \t]*\n([\s\S]*?)\n```/g;
const invalidJson = (reason, extra = {}) => fail('MISSION_JSON_INVALID', { reason, ...extra });
/** A '{' right after `":`, `[`, `{` or `,` is a value inside an outer JSON, never the start of a reply object. */
const inValuePosition = (body, start) => /("\s*:|[[{,])$/.test(body.slice(0, start).trimEnd());
const parseObject = text => { try { const value = JSON.parse(text); return object(value) ? value : null; } catch { return null; } };
/** True when `text` contains a complete, non-empty JSON object (brace-balanced segment that parses), e.g. a second plan in a preamble. */
function containsJsonObject(text) {
  for (let start = text.indexOf('{'); start !== -1; start = text.indexOf('{', start + 1)) {
    let depth = 0;
    for (let index = start; index < text.length; index++) {
      if (text[index] === '{') depth++;
      else if (text[index] === '}' && --depth === 0) { const value = parseObject(text.slice(start, index + 1)); if (value && Object.keys(value).length) return true; break; }
    }
  }
  return false;
}

/**
 * Extracts exactly one JSON object from a model reply and names the shape it had:
 *  - `json`          the whole reply is one JSON object;
 *  - `fenced_json`   exactly one complete ```json block, optionally after a preamble, with nothing after it;
 *  - `preamble_json` a preamble followed by one JSON object that ends the reply.
 * Everything else is refused with a precise reason: EMPTY, TOO_LARGE, NO_JSON, INCOMPLETE_JSON, NOT_AN_OBJECT,
 * TRAILING_TEXT, MULTIPLE_FENCED_BLOCKS, UNCLOSED_FENCE, AMBIGUOUS_OBJECTS. A preamble may contain prose with braces
 * but never another complete JSON object: the parser never picks one plan among several.
 */
export function extractJsonObjectWithShape(text) {
  if (typeof text !== 'string' || !text.trim()) invalidJson('EMPTY');
  if (text.length > 200_000) invalidJson('TOO_LARGE', { length: text.length });
  const body = text.replace(/\r\n?/g, '\n').trim();
  const fences = [...body.matchAll(JSON_FENCE)];
  if (fences.length > 1) invalidJson('MULTIPLE_FENCED_BLOCKS', { blocks: fences.length });
  if (fences.length === 1) {
    const fence = fences[0], preamble = body.slice(0, fence.index), after = body.slice(fence.index + fence[0].length);
    if (after.trim()) invalidJson('TRAILING_TEXT', { after_length: after.trim().length });
    if (containsJsonObject(preamble)) invalidJson('AMBIGUOUS_OBJECTS');
    const value = parseObject(fence[1]);
    if (!value) invalidJson(/^\s*\[/.test(fence[1]) ? 'NOT_AN_OBJECT' : 'INCOMPLETE_JSON');
    return { value, shape: 'fenced_json' };
  }
  if (/```/.test(body)) invalidJson('UNCLOSED_FENCE');
  if (body.startsWith('[')) invalidJson(parseObject(`{"v":${body}}`) ? 'NOT_AN_OBJECT' : 'INCOMPLETE_JSON');
  if (!body.includes('{')) invalidJson('NO_JSON');
  const whole = parseObject(body);
  if (whole) return { value: whole, shape: 'json' };
  if (!body.endsWith('}')) {
    const last = body.lastIndexOf('}');
    for (let start = body.indexOf('{'); last !== -1 && start !== -1 && start < last; start = body.indexOf('{', start + 1)) if (!inValuePosition(body, start) && parseObject(body.slice(start, last + 1))) invalidJson('TRAILING_TEXT', { after_length: body.length - last - 1 });
    invalidJson('INCOMPLETE_JSON');
  }
  // The leftmost '{' whose remainder is one complete object is the final object; the rest is preamble.
  for (let start = body.indexOf('{'); start !== -1; start = body.indexOf('{', start + 1)) {
    const value = parseObject(body.slice(start));
    if (!value) continue;
    // An object in a JSON value position belongs to an unfinished outer JSON, not to a prose preamble.
    if (inValuePosition(body, start)) invalidJson('INCOMPLETE_JSON');
    if (containsJsonObject(body.slice(0, start))) invalidJson('AMBIGUOUS_OBJECTS');
    return { value, shape: start === 0 ? 'json' : 'preamble_json' };
  }
  invalidJson('INCOMPLETE_JSON');
}
export const extractJsonObject = text => extractJsonObjectWithShape(text).value;

/** A Supervisor scope entry: one explicit relative file under src/ or tests/; no globs, no traversal. */
export function validMissionPath(path) {
  return typeof path === 'string' && path.length <= 200 && MISSION_ROOTS.some(root => path.startsWith(root)) && !path.endsWith('/')
    && !/[\x00-\x1f*?[\]{}\\"'`$]/.test(path) && path.split('/').every(part => part && part !== '.' && part !== '..' && !part.startsWith('.'));
}

export function supervisorPrompt({ objective, implementers, files }) {
  return [
    'You are Claude Supervisor for ORCHESTOR. Plan one small programming mission; do not edit anything.',
    `Objective: ${objective}`,
    `Implementers available: ${implementers.join(', ')}. Assign each implementer exactly one disjoint set of files.`,
    `Existing repository files: ${JSON.stringify(files.slice(0, 200))}.`,
    'Rules: every path is an explicit relative file under src/ or tests/ (no globs, no directories); no file may appear twice; each implementer must receive a self-contained instruction that names the exports or behaviour the other implementer relies on; the project test command is `npm test` (node --test).',
    'Return ONLY one JSON object: {"assignments":[{"agent":"codex"|"antigravity","write_scope":["src/..."],"instructions":"..."}],"integration_notes":"..."}',
    'Reply with the JSON object only: no prose before or after it and no Markdown fence.',
  ].join('\n');
}

/** Validates the Supervisor plan against the enabled implementers. Returns a frozen plan or throws. */
export function parseSupervisorPlan(text, { implementers }) {
  const value = extractJsonObject(text);
  if (!exactKeys(value, ['assignments', 'integration_notes']) || !Array.isArray(value.assignments) || typeof value.integration_notes !== 'string' || value.integration_notes.length > 4000) fail('SUPERVISOR_PLAN_INVALID');
  if (value.assignments.length !== implementers.length) fail('SUPERVISOR_PLAN_ASSIGNMENTS', { expected: implementers, got: value.assignments.length });
  const seenAgents = new Set(), seenPaths = new Set();
  const assignments = value.assignments.map(entry => {
    if (!exactKeys(entry, ['agent', 'write_scope', 'instructions'])) fail('SUPERVISOR_PLAN_INVALID');
    if (!implementers.includes(entry.agent) || seenAgents.has(entry.agent)) fail('SUPERVISOR_PLAN_AGENT', entry.agent); seenAgents.add(entry.agent);
    if (typeof entry.instructions !== 'string' || !entry.instructions.trim() || entry.instructions.length > 6000) fail('SUPERVISOR_PLAN_INSTRUCTIONS', entry.agent);
    if (!Array.isArray(entry.write_scope) || entry.write_scope.length < 1 || entry.write_scope.length > 12) fail('SUPERVISOR_PLAN_SCOPE', entry.agent);
    for (const path of entry.write_scope) {
      if (!validMissionPath(path)) fail('SUPERVISOR_PLAN_PATH', path);
      if (seenPaths.has(path)) fail('SUPERVISOR_PLAN_OVERLAP', path); seenPaths.add(path);
    }
    return Object.freeze({ agent: entry.agent, write_scope: Object.freeze([...entry.write_scope].sort()), instructions: entry.instructions.trim() });
  });
  return Object.freeze({ schema: MISSION_SCHEMA, assignments: Object.freeze(assignments), integration_notes: value.integration_notes.trim(), plan_sha256: sha256(JSON.stringify(assignments)) });
}

export function implementerPrompt({ objective, assignment, worktree }) {
  return [
    `You are the ${assignment.agent} implementer of an ORCHESTOR mission, working in the isolated Git worktree ${worktree}.`,
    `Mission objective: ${objective}`,
    `Your instructions from the Supervisor: ${assignment.instructions}`,
    `You may create or modify ONLY these files: ${assignment.write_scope.join(', ')}. Do not touch any other path, do not delete files, do not commit, do not install packages.`,
    'Other files of the mission are written by another implementer in a separate worktree; rely only on the interfaces named in your instructions.',
  ].join('\n');
}

export function repairPrompt({ objective, assignment, findings, testReport }) {
  return [
    `Repair your part of the ORCHESTOR mission. Objective: ${objective}`,
    `You may modify ONLY: ${assignment.write_scope.join(', ')}. Do not commit.`,
    `Independent audit findings for your files: ${JSON.stringify(findings)}`,
    `Deterministic test result of the integrated candidate: exit ${testReport?.exit_code ?? 'n/a'}, ${testReport?.passed ?? 'n/a'}/${testReport?.total ?? 'n/a'} passed.`,
    testReport?.output ? `Test output tail:\n${String(testReport.output).slice(-3000)}` : '',
  ].filter(Boolean).join('\n');
}

export function auditorPrompt({ objective, plan, candidate, tests }) {
  return [
    'You are Claude Auditor for ORCHESTOR, in a fresh session with read-only tools. You did not write this code. Do not edit anything.',
    `Mission objective: ${objective}`,
    `Approved assignments (contract): ${JSON.stringify(plan.assignments.map(({ agent, write_scope }) => ({ agent, write_scope })))}`,
    `Candidate commit ${candidate.candidate_sha} on base ${candidate.base_sha}; file SHA-256: ${JSON.stringify(candidate.files.map(({ path, sha256: hash, agent }) => ({ path, sha256: hash, agent })))}`,
    `Engine scope audit: ${candidate.scope_ok ? 'clean' : `violations ${JSON.stringify(candidate.scope_violations)}`}. Deterministic tests: exit ${tests.exit_code}, ${tests.passed}/${tests.total} passed.`,
    `Diff (sha256 ${candidate.diff_sha256}):\n${candidate.diff.slice(0, 40_000)}`,
    'Check that the change implements the objective, respects the contract scopes, and that the tests are meaningful.',
    'Return ONLY one JSON object: {"verdict":"PASS"|"REPAIR"|"BLOCK","findings":[{"file":"src/...","problem":"...","fix":"..."}]}. PASS requires an empty findings array; REPAIR requires findings that name files of the contract; BLOCK means the work cannot be accepted safely.',
    'Reply with the JSON object only: no prose before or after it and no Markdown fence.',
  ].join('\n');
}

export function parseAuditVerdict(text) {
  const value = extractJsonObject(text);
  if (!exactKeys(value, ['verdict', 'findings']) || !AUDIT_VERDICTS.includes(value.verdict) || !Array.isArray(value.findings) || value.findings.length > 50) fail('AUDIT_JSON_INVALID');
  const findings = value.findings.map(entry => {
    if (!object(entry) || typeof entry.file !== 'string' || typeof entry.problem !== 'string' || typeof entry.fix !== 'string') fail('AUDIT_JSON_INVALID');
    return { file: entry.file.slice(0, 200), problem: entry.problem.slice(0, 2000), fix: entry.fix.slice(0, 2000) };
  });
  if (value.verdict === 'PASS' && findings.length) fail('AUDIT_PASS_WITH_FINDINGS');
  if (value.verdict === 'REPAIR' && !findings.length) fail('AUDIT_REPAIR_WITHOUT_FINDINGS');
  return Object.freeze({ verdict: value.verdict, findings });
}

/** Routes REPAIR findings to the implementer that owns each file; a finding outside every scope forces BLOCK. */
export function routeRepairs(findings, plan) {
  const owner = new Map(plan.assignments.flatMap(assignment => assignment.write_scope.map(path => [path, assignment.agent])));
  const routes = new Map(); const unroutable = [];
  for (const finding of findings) {
    const agent = owner.get(finding.file);
    if (!agent) { unroutable.push(finding); continue; }
    if (!routes.has(agent)) routes.set(agent, []); routes.get(agent).push(finding);
  }
  return { routes: Object.fromEntries(routes), unroutable };
}

/** Engine decision. The Supervisor has no input here. */
export function missionVerdict({ tests, candidate, audit, immutable }) {
  if (!candidate || !immutable) return { status: 'BLOCKED', reason: 'CANDIDATE_NOT_IMMUTABLE' };
  if (!candidate.scope_ok) return { status: 'BLOCKED', reason: 'SCOPE_VIOLATION' };
  if (!audit) return { status: 'BLOCKED', reason: 'AUDIT_UNAVAILABLE' };
  if (audit.verdict === 'BLOCK') return { status: 'BLOCKED', reason: 'AUDIT_BLOCK' };
  if (audit.verdict !== 'PASS') return { status: 'FAILED', reason: 'AUDIT_NOT_PASSED' };
  if (!(tests?.exit_code === 0 && tests.total > 0 && tests.failed === 0)) return { status: 'FAILED', reason: 'TESTS_FAILED' };
  return { status: 'VERIFIED', reason: 'TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED' };
}

export const manifestSha256 = files => sha256(files.map(({ path, sha256: hash }) => `${path}\0${hash}`).join('\n'));
