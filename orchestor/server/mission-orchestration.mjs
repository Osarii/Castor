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
const at = (path, key) => path ? `${path}.${key}` : key;
/**
 * Exact-key rule with a precise cause. Unknown keys are never dropped: they reject the reply with
 * UNEXPECTED_KEYS and their full property paths (e.g. assignments[0].write_scope_note).
 */
function requireExactKeys(code, value, keys, path) {
  if (!object(value)) fail(code, { reason: 'NOT_AN_OBJECT', path: path || '$' });
  const present = Object.keys(value);
  const unexpected = present.filter(key => !keys.includes(key)).sort(), missing = keys.filter(key => !present.includes(key));
  if (unexpected.length) fail(code, { reason: 'UNEXPECTED_KEYS', path: path || '$', keys: unexpected.map(key => at(path, key)), missing: missing.map(key => at(path, key)) });
  if (missing.length) fail(code, { reason: 'MISSING_KEYS', path: path || '$', keys: missing.map(key => at(path, key)) });
}
const requireString = (code, value, path, limit) => {
  if (typeof value !== 'string') fail(code, { reason: 'WRONG_TYPE', path, expected: 'string' });
  if (!value.trim()) fail(code, { reason: 'EMPTY', path });
  if (value.length > limit) fail(code, { reason: 'TOO_LONG', path, limit, length: value.length });
};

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

/** Shape-only example embedded in the Supervisor prompt; it is itself a valid plan for the given implementers. */
export function supervisorExample(implementers) {
  const paths = implementers.length === 1 ? [['src/module.js', 'tests/module.test.js']] : implementers.map((_, index) => [index ? `tests/module-${index}.test.js` : 'src/module.js']);
  return { assignments: implementers.map((agent, index) => ({ agent, write_scope: paths[index], instructions: 'What this implementer must build, including the exports other files rely on.' })), integration_notes: 'Any explanation, rationale or note about the plan.' };
}

export function supervisorPrompt({ objective, implementers, files }) {
  return [
    'You are Claude Supervisor for ORCHESTOR. Plan one small programming mission; do not edit anything.',
    `Objective: ${objective}`,
    `Implementers available: ${implementers.join(', ')}. Assign each implementer exactly one disjoint set of files.`,
    `Existing repository files: ${JSON.stringify(files.slice(0, 200))}.`,
    'Rules: every path is an explicit relative file under src/ or tests/ (no globs, no directories); no file may appear twice; each implementer must receive a self-contained instruction that names the exports or behaviour the other implementer relies on; the project test command is `npm test` (node --test).',
    'Output contract (strict: ORCHESTOR rejects the plan if any key is missing or any other key appears, at any level):',
    '- top level: exactly the keys "assignments" (array) and "integration_notes" (string, at most 4000 characters);',
    `- each element of "assignments": exactly the keys "agent" (one of: ${implementers.map(agent => JSON.stringify(agent)).join(', ')}), "write_scope" (array of 1 to 12 explicit file paths) and "instructions" (string, at most 6000 characters);`,
    '- no other property anywhere (no notes, comments, rationale, ids or metadata fields): write every explanation inside "integration_notes".',
    `Minimal valid example (shape only; use the files your plan needs): ${JSON.stringify(supervisorExample(implementers))}`,
    'Reply with the JSON object only: no prose before or after it and no Markdown fence.',
  ].join('\n');
}

/** Validates the Supervisor plan against the enabled implementers. Returns a frozen plan or throws with a precise cause. */
export function parseSupervisorPlan(text, { implementers }) {
  const value = extractJsonObject(text);
  requireExactKeys('SUPERVISOR_PLAN_INVALID', value, ['assignments', 'integration_notes'], '');
  if (!Array.isArray(value.assignments)) fail('SUPERVISOR_PLAN_INVALID', { reason: 'NOT_AN_ARRAY', path: 'assignments' });
  if (typeof value.integration_notes !== 'string') fail('SUPERVISOR_PLAN_INVALID', { reason: 'WRONG_TYPE', path: 'integration_notes', expected: 'string' });
  if (value.integration_notes.length > 4000) fail('SUPERVISOR_PLAN_INVALID', { reason: 'TOO_LONG', path: 'integration_notes', limit: 4000, length: value.integration_notes.length });
  if (value.assignments.length !== implementers.length) fail('SUPERVISOR_PLAN_ASSIGNMENTS', { reason: 'COUNT', path: 'assignments', expected: implementers, got: value.assignments.length });
  const seenAgents = new Set(), seenPaths = new Set();
  const assignments = value.assignments.map((entry, index) => {
    const path = `assignments[${index}]`;
    requireExactKeys('SUPERVISOR_PLAN_INVALID', entry, ['agent', 'write_scope', 'instructions'], path);
    if (!implementers.includes(entry.agent)) fail('SUPERVISOR_PLAN_AGENT', { reason: 'INVALID_VALUE', path: `${path}.agent`, value: entry.agent, allowed: implementers });
    if (seenAgents.has(entry.agent)) fail('SUPERVISOR_PLAN_AGENT', { reason: 'DUPLICATE', path: `${path}.agent`, value: entry.agent }); seenAgents.add(entry.agent);
    requireString('SUPERVISOR_PLAN_INSTRUCTIONS', entry.instructions, `${path}.instructions`, 6000);
    if (!Array.isArray(entry.write_scope)) fail('SUPERVISOR_PLAN_SCOPE', { reason: 'NOT_AN_ARRAY', path: `${path}.write_scope` });
    if (entry.write_scope.length < 1 || entry.write_scope.length > 12) fail('SUPERVISOR_PLAN_SCOPE', { reason: 'COUNT', path: `${path}.write_scope`, min: 1, max: 12, got: entry.write_scope.length });
    entry.write_scope.forEach((file, position) => {
      if (!validMissionPath(file)) fail('SUPERVISOR_PLAN_PATH', { reason: 'INVALID_PATH', path: `${path}.write_scope[${position}]`, value: file });
      if (seenPaths.has(file)) fail('SUPERVISOR_PLAN_OVERLAP', { reason: 'OVERLAP', path: `${path}.write_scope[${position}]`, value: file }); seenPaths.add(file);
    });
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
    'Output contract (strict: ORCHESTOR rejects the audit if any key is missing or any other key appears, at any level):',
    '- top level: exactly the keys "verdict" (one of "PASS", "REPAIR", "BLOCK") and "findings" (array of at most 50 findings);',
    '- each finding: exactly the keys "file" (a file of the contract), "problem" (string) and "fix" (string);',
    '- PASS requires an empty findings array; REPAIR requires at least one finding naming a contract file; BLOCK means the work cannot be accepted safely;',
    '- no other property anywhere (no summary, score, notes or metadata fields).',
    'Minimal valid examples (shape only): {"verdict":"PASS","findings":[]} and {"verdict":"REPAIR","findings":[{"file":"src/module.js","problem":"What is wrong.","fix":"What to change."}]}',
    'Reply with the JSON object only: no prose before or after it and no Markdown fence.',
  ].join('\n');
}

export function parseAuditVerdict(text) {
  const value = extractJsonObject(text);
  requireExactKeys('AUDIT_JSON_INVALID', value, ['verdict', 'findings'], '');
  if (!AUDIT_VERDICTS.includes(value.verdict)) fail('AUDIT_JSON_INVALID', { reason: 'INVALID_VALUE', path: 'verdict', value: value.verdict, allowed: AUDIT_VERDICTS });
  if (!Array.isArray(value.findings)) fail('AUDIT_JSON_INVALID', { reason: 'NOT_AN_ARRAY', path: 'findings' });
  if (value.findings.length > 50) fail('AUDIT_JSON_INVALID', { reason: 'TOO_LONG', path: 'findings', limit: 50, length: value.findings.length });
  const findings = value.findings.map((entry, index) => {
    requireExactKeys('AUDIT_JSON_INVALID', entry, ['file', 'problem', 'fix'], `findings[${index}]`);
    for (const key of ['file', 'problem', 'fix']) if (typeof entry[key] !== 'string') fail('AUDIT_JSON_INVALID', { reason: 'WRONG_TYPE', path: `findings[${index}].${key}`, expected: 'string' });
    return { file: entry.file.slice(0, 200), problem: entry.problem.slice(0, 2000), fix: entry.fix.slice(0, 2000) };
  });
  if (value.verdict === 'PASS' && findings.length) fail('AUDIT_PASS_WITH_FINDINGS', { reason: 'PASS_WITH_FINDINGS', path: 'findings' });
  if (value.verdict === 'REPAIR' && !findings.length) fail('AUDIT_REPAIR_WITHOUT_FINDINGS', { reason: 'REPAIR_WITHOUT_FINDINGS', path: 'findings' });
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
