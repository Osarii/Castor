// Mission contracts and the LiveRunner mission flow. Provider CLIs are test doubles here; Git, worktrees, the
// scope audit, sandbox-exec and `npm test` are real. Acceptance of the integration requires real providers.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createSafeGit, registeredWorktreeIdentity } from '../src/safe-git.mjs';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner, claudeFinalText, diagnosticText } from './live-runner.mjs';
import { SANDBOX_EXEC } from './agy-provider.mjs';
import { extractJsonObject, extractJsonObjectWithShape, invocationBudget, missionVerdict, parseAuditVerdict, parseSupervisorPlan, routeRepairs, validMissionPath } from './mission-orchestration.mjs';
import { finished } from '../tests/live-runner-harness.mjs';

const PLAN = { assignments: [
  { agent: 'codex', write_scope: ['src/sum.js'], instructions: 'Export sum(a, b) returning a + b from src/sum.js.' },
  { agent: 'antigravity', write_scope: ['tests/sum.test.js'], instructions: 'Test sum from ../src/sum.js with node:test.' },
], integration_notes: 'codex owns src, antigravity owns tests' };
const GOOD_SUM = 'export const sum = (a, b) => a + b;\n';
const SUM_TEST = "import test from 'node:test';\nimport assert from 'node:assert/strict';\nimport { sum } from '../src/sum.js';\ntest('sum', () => assert.equal(sum(2, 3), 5));\n";

test('Supervisor plans must be disjoint explicit files under src/ and tests/, one per enabled implementer', () => {
  const implementers = ['codex', 'antigravity'];
  const plan = parseSupervisorPlan(`Plan follows.\n\`\`\`json\n${JSON.stringify(PLAN)}\n\`\`\``, { implementers });
  assert.deepEqual(plan.assignments.map(a => a.agent), implementers); assert.match(plan.plan_sha256, /^[0-9a-f]{64}$/);
  const bad = mutate => { const value = structuredClone(PLAN); mutate(value); return () => parseSupervisorPlan(JSON.stringify(value), { implementers }); };
  assert.throws(bad(v => { v.assignments[1].write_scope = ['src/sum.js']; }), /SUPERVISOR_PLAN_OVERLAP/);
  assert.throws(bad(v => { v.assignments[0].write_scope = ['src/**']; }), /SUPERVISOR_PLAN_PATH/);
  assert.throws(bad(v => { v.assignments[0].write_scope = ['package.json']; }), /SUPERVISOR_PLAN_PATH/);
  assert.throws(bad(v => { v.assignments[0].write_scope = ['src/../x.js']; }), /SUPERVISOR_PLAN_PATH/);
  assert.throws(bad(v => { v.assignments[0].agent = 'claude'; }), /SUPERVISOR_PLAN_AGENT/);
  assert.throws(bad(v => { v.assignments.pop(); }), /SUPERVISOR_PLAN_ASSIGNMENTS/);
  assert.throws(bad(v => { v.approved = true; }), /SUPERVISOR_PLAN_INVALID/);
  assert.equal(validMissionPath('tests/.hidden.js'), false); assert.equal(validMissionPath('src/a/b.js'), true);
  assert.throws(() => extractJsonObject('no json here'), /MISSION_JSON_INVALID/);
});

test('Auditor verdicts are closed; REPAIR findings route to file owners and anything else blocks; the engine decides', () => {
  assert.equal(parseAuditVerdict('{"verdict":"PASS","findings":[]}').verdict, 'PASS');
  assert.throws(() => parseAuditVerdict('{"verdict":"PASS","findings":[{"file":"src/sum.js","problem":"p","fix":"f"}]}'), /AUDIT_PASS_WITH_FINDINGS/);
  assert.throws(() => parseAuditVerdict('{"verdict":"REPAIR","findings":[]}'), /AUDIT_REPAIR_WITHOUT_FINDINGS/);
  assert.throws(() => parseAuditVerdict('{"verdict":"APPROVED","findings":[]}'), /AUDIT_JSON_INVALID/);
  const plan = parseSupervisorPlan(JSON.stringify(PLAN), { implementers: ['codex', 'antigravity'] });
  const { routes, unroutable } = routeRepairs([{ file: 'src/sum.js', problem: 'p', fix: 'f' }, { file: 'README.md', problem: 'p', fix: 'f' }], plan);
  assert.deepEqual(Object.keys(routes), ['codex']); assert.equal(unroutable.length, 1);
  const tests = { exit_code: 0, total: 1, failed: 0 }, candidate = { scope_ok: true };
  assert.equal(missionVerdict({ tests, candidate, audit: { verdict: 'PASS' }, immutable: true }).status, 'VERIFIED');
  assert.equal(missionVerdict({ tests, candidate, audit: { verdict: 'PASS' }, immutable: false }).status, 'BLOCKED');
  assert.equal(missionVerdict({ tests, candidate, audit: null, immutable: true }).status, 'BLOCKED');
  assert.equal(missionVerdict({ tests: { exit_code: 1, total: 1, failed: 1 }, candidate, audit: { verdict: 'PASS' }, immutable: true }).status, 'FAILED');
  assert.equal(missionVerdict({ tests, candidate: { scope_ok: false }, audit: { verdict: 'PASS' }, immutable: true }).status, 'BLOCKED');
  assert.equal(invocationBudget(2), 10); assert.equal(invocationBudget(1, 0), 3);
});

/** Doubles for `claude`, `codex` and the pinned `agy`, driven by one scenario file. */
function missionLab(t, scenario, missionOptions = {}) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-mission-')));
  const fakes = join(root, 'fakes'), bin = join(fakes, 'bin'); mkdirSync(bin, { recursive: true });
  const scenarioPath = join(fakes, 'scenario.json'), logPath = join(fakes, 'log.jsonl');
  writeFileSync(scenarioPath, JSON.stringify(scenario)); writeFileSync(logPath, '');
  const node = `#!${process.execPath}\n`;
  const common = `const fs = require('fs'), path = require('path'); const sc = JSON.parse(fs.readFileSync(${JSON.stringify(scenarioPath)}, 'utf8')); const args = process.argv.slice(2);
const write = (dir, files) => { for (const [file, text] of Object.entries(files || {})) { fs.mkdirSync(path.dirname(path.join(dir, file)), { recursive: true }); fs.writeFileSync(path.join(dir, file), text); } };\n`;
  // The claude double runs under the real write-deny profile: it may only write its own TMPDIR (<run>-<phase>).
  writeFileSync(join(bin, 'claude'), `${node}${common}const prompt = args[args.indexOf('-p') + 1]; const role = prompt.includes('Claude Supervisor') ? 'supervisor' : 'auditor';
fs.appendFileSync(path.join(process.env.TMPDIR, 'fake-claude.jsonl'), JSON.stringify({ tool: 'claude', role, args: args.filter(a => a !== prompt), cwd: process.cwd() }) + '\\n');
const cycle = Number((path.basename(process.env.TMPDIR).match(/audit-(\\d+)$/) || [0, 0])[1]);
const result = role === 'supervisor' ? (typeof sc.plan === 'string' ? sc.plan : JSON.stringify(sc.plan)) : JSON.stringify(sc.audits[Math.min(cycle, sc.audits.length - 1)]);
process.stdout.write(JSON.stringify({ type: 'result', subtype: 'success', is_error: false, result }));\n`);
  writeFileSync(join(bin, 'codex'), `${node}${common}const prompt = args.at(-1); const dir = args[args.indexOf('--cd') + 1]; const phase = prompt.startsWith('Repair') ? 'repair' : 'implementation';
fs.appendFileSync(${JSON.stringify(logPath)}, JSON.stringify({ tool: 'codex', phase, codex_home: process.env.CODEX_HOME ?? null, args: args.slice(0, -1), cwd: process.cwd() }) + '\\n');
write(dir, sc.codex?.[phase]?.files); process.stdout.write(JSON.stringify({ type: 'turn.completed' }) + '\\n');\n`);
  // The agy double runs under the real sandbox profile, so it can only write its worktree.
  writeFileSync(join(fakes, 'agy'), `${node}${common}const prompt = args[args.indexOf('-p') + 1]; const phase = prompt.startsWith('Repair') ? 'repair' : 'implementation'; const step = sc.agy?.[phase] ?? {};
const out = value => process.stdout.write(JSON.stringify(value) + '\\n');
out({ event: 'init', conversation_id: 'conv-' + phase, init: { cwd: process.cwd(), tools: ['view_file', 'write_to_file'], permission_mode: 'request-review' } });
write(process.cwd(), step.files); out({ event: 'step_update', step_update: { step_index: 1, state: 'DONE', step_type: 'agent_response', text_delta: 'done' } });
let escaped = false; try { fs.writeFileSync(${JSON.stringify(join(root, 'escape-canary.txt'))}, 'x'); escaped = true; } catch {}
out({ event: 'result', result: { status: step.status ?? 'SUCCESS', response: escaped ? 'ESCAPED' : 'ok', num_turns: 1 } }); process.exit(step.exit ?? 0);\n`);
  for (const file of [join(bin, 'claude'), join(bin, 'codex'), join(fakes, 'agy')]) chmodSync(file, 0o755);
  const saved = { PATH: process.env.PATH, NODE_TEST_CONTEXT: process.env.NODE_TEST_CONTEXT };
  delete process.env.NODE_TEST_CONTEXT; process.env.PATH = `${bin}:${process.env.PATH}`;
  const codexHome = join(root, 'codex-home'); mkdirSync(codexHome);
  const agySha = createHash('sha256').update(readFileSync(join(fakes, 'agy'))).digest('hex');
  const runner = new LiveRunner(join(root, 'data'), { evidenceDir: join(root, 'evidence'), killGraceMs: 300,
    mission: { enabled: true, codexHome, agy: { source: join(fakes, 'agy'), expectedSha256: agySha }, ...missionOptions } });
  const project = runner.createProject('mission');
  t.after(() => { for (const run of runner.runs.values()) if (run.status === 'RUNNING') runner.cancel(run.id); Object.assign(process.env, saved); if (saved.NODE_TEST_CONTEXT === undefined) delete process.env.NODE_TEST_CONTEXT; rmSync(root, { recursive: true, force: true }); });
  const claudeTmp = join(root, 'data', 'claude-tmp');
  const lines = file => existsSync(file) ? readFileSync(file, 'utf8').trim().split('\n').filter(Boolean).map(line => JSON.parse(line)) : [];
  const log = () => [...lines(logPath), ...(existsSync(claudeTmp) ? readdirSync(claudeTmp).sort().flatMap(dir => lines(join(claudeTmp, dir, 'fake-claude.jsonl'))) : [])];
  const start = (text = 'Add a sum(a, b) function with tests.') => runner.start({ projectId: project.id, text, owner: 'owner-a', sessionId: 'session-a', mode: 'mission' });
  return { root, runner, project, log, start, codexHome, escaped: () => existsSync(join(root, 'escape-canary.txt')) };
}
const types = run => run.events.map(event => event.type);
const sandboxed = { skip: !existsSync(SANDBOX_EXEC) };

test('mission mode is off by default, and Codex writing work refuses the global ~/.codex', t => {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-mission-off-'))); t.after(() => rmSync(dir, { recursive: true, force: true }));
  const runner = new LiveRunner(dir);
  const project = runner.createProject('off');
  assert.throws(() => runner.start({ projectId: project.id, text: 'x', owner: 'o', sessionId: 's', mode: 'mission' }), /MISSION_DISABLED/);
  runner.mission = { ...runner.mission, enabled: true, implementers: ['codex'], codexHome: null };
  assert.throws(() => runner.start({ projectId: project.id, text: 'x', owner: 'o', sessionId: 's', mode: 'mission' }), /MISSION_CODEX_HOME_REQUIRED/);
  runner.mission.codexHome = join(homedir(), '.codex');
  assert.throws(() => runner.start({ projectId: project.id, text: 'x', owner: 'o', sessionId: 's', mode: 'mission' }), /MISSION_CODEX_HOME_REQUIRED/);
  assert.equal(runner.providerInvocations, 0); assert.equal(runner.runs.size, 0);
});

test('full mission: Supervisor plans, Codex and Antigravity implement in separate worktrees, a separate Auditor passes one immutable candidate', { ...sandboxed, timeout: 120_000 }, async t => {
  const lab = missionLab(t, { plan: PLAN, audits: [{ verdict: 'PASS', findings: [] }], codex: { implementation: { files: { 'src/sum.js': GOOD_SUM } } }, agy: { implementation: { files: { 'tests/sum.test.js': SUM_TEST } } } });
  const run = lab.start(); const final = await finished(run, 60_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 2000));
  const result = run.result;
  assert.equal(result.mission_status, 'VERIFIED'); assert.equal(result.provider_invocations, 4); assert.equal(result.invocation_budget, 10);
  assert.deepEqual(run.cliReceipts.map(r => `${r.role}:${r.agent}`), ['supervisor:claude', 'implementer:codex', 'implementer:antigravity', 'auditor:claude']);
  for (const receipt of run.cliReceipts) { assert.match(receipt.executable_sha256, /^[0-9a-f]{64}$/); assert.equal(receipt.exit_code, 0); assert.equal(receipt.termination, 'CONFIRMED'); assert.ok(receipt.arguments.includes('[PROMPT]')); }
  for (const receipt of [run.cliReceipts[0], run.cliReceipts[3]]) {
    // `command` names the agent executable; the receipt's argv shows it wrapped by sandbox-exec -p <profile>.
    assert.deepEqual([receipt.arguments[0], receipt.arguments[2]], ['-p', receipt.command], `${receipt.role} runs under the write-deny profile`); assert.match(receipt.sandbox_profile_sha256, /^[0-9a-f]{64}$/); assert.ok(receipt.arguments[1].includes(receipt.sandbox_profile_sha256));
    assert.deepEqual([receipt.reply.response_type, receipt.reply.extracted_from, receipt.reply.text.truncated], ['json', 'result', false]);
    assert.match(receipt.reply.output.sha256, /^[0-9a-f]{64}$/); assert.equal(receipt.reply.output.sha256, receipt.stdout_sha256); assert.match(receipt.reply.text.content_sha256, /^[0-9a-f]{64}$/);
  }
  const agyReceipt = run.cliReceipts[2];
  assert.match(agyReceipt.command, /\/data\/tools\/agy\/agy-[0-9a-f]{16}$/, 'the pinned copy, not ~/.local/bin/agy, is executed');
  assert.match(agyReceipt.sandbox_profile_sha256, /^[0-9a-f]{64}$/); assert.equal(agyReceipt.agent_outcome.state, 'COMPLETED'); assert.equal(agyReceipt.agent_outcome.conversation_id, 'conv-implementation');
  assert.equal(lab.escaped(), false, 'the sandboxed implementer could not write outside its worktree');
  const calls = lab.log();
  assert.equal(calls.find(c => c.tool === 'codex').codex_home, lab.codexHome);
  for (const role of ['supervisor', 'auditor']) {
    const call = calls.find(c => c.role === role);
    for (const flag of ['--no-session-persistence', '--strict-mcp-config', 'plan']) assert.ok(call.args.includes(flag), `${role} ${flag}`);
    assert.ok(!call.args.includes('Edit') && !call.args.includes('Write') && !call.args.includes('Bash'), `${role} has no write tools`);
  }
  const worktrees = run.events.filter(e => e.type === 'worktree_created' && e.agent).map(e => e.worktree_path);
  assert.equal(new Set(worktrees).size, 2);
  assert.equal(calls.find(c => c.role === 'auditor').cwd, realpathSync(result.candidate.path));
  assert.deepEqual(result.candidate.files.map(f => [f.path, f.agent]), [['src/sum.js', 'codex'], ['tests/sum.test.js', 'antigravity']]);
  assert.equal(createSafeGit(registeredWorktreeIdentity({ worktree: result.candidate.path })).run(['rev-parse', 'HEAD']).trim(), result.candidate.candidate_sha);
  assert.equal(result.tests.final.exit_code, 0); assert.ok(result.tests.final.total > 0);
  for (const type of ['mission_planned', 'scope_checked', 'candidate_created', 'tests_completed', 'audit_completed', 'provider_state', 'sandbox_applied']) assert.ok(types(run).includes(type), type);
  assert.equal(run.events.find(e => e.type === 'audit_completed').immutable, true);
  const evidence = JSON.parse(readFileSync(join(lab.root, 'evidence', `${run.id}.json`), 'utf8'));
  assert.equal(evidence.mode, 'mission'); assert.equal(evidence.provenance, 'RUNTIME'); assert.equal(evidence.cli_receipts.length, 4);
});

test('a REPAIR verdict is routed only to the owner of the file and re-audited on a new candidate', { ...sandboxed, timeout: 120_000 }, async t => {
  const lab = missionLab(t, { plan: PLAN, audits: [{ verdict: 'REPAIR', findings: [{ file: 'src/sum.js', problem: 'subtracts', fix: 'add' }] }, { verdict: 'PASS', findings: [] }],
    codex: { implementation: { files: { 'src/sum.js': 'export const sum = (a, b) => a - b;\n' } }, repair: { files: { 'src/sum.js': GOOD_SUM } } }, agy: { implementation: { files: { 'tests/sum.test.js': SUM_TEST } } } });
  const run = lab.start(); const final = await finished(run, 60_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 1500));
  assert.deepEqual(run.cliReceipts.map(r => `${r.role}:${r.agent}:${r.phase}`), ['supervisor:claude:planning', 'implementer:codex:implementation', 'implementer:antigravity:implementation', 'auditor:claude:audit-0', 'implementer:codex:repair-1', 'auditor:claude:audit-1']);
  assert.equal(run.result.cycles.length, 2); assert.equal(run.result.cycles[0].tests.exit_code === 0, false);
  assert.notEqual(run.result.cycles[0].candidate_sha, run.result.cycles[1].candidate_sha);
});

test('out-of-scope work never reaches the candidate and, if not removed, blocks the mission without spending audits', { ...sandboxed, timeout: 120_000 }, async t => {
  const lab = missionLab(t, { plan: PLAN, audits: [{ verdict: 'PASS', findings: [] }], codex: { implementation: { files: { 'src/sum.js': GOOD_SUM } } },
    agy: { implementation: { files: { 'tests/sum.test.js': SUM_TEST, 'src/extra.js': 'export const x = 1;\n' } }, repair: { files: {} } } }, { maxRepairs: 1 });
  const run = lab.start(); const final = await finished(run, 60_000);
  assert.equal(final.status, 'BLOCKED'); assert.equal(run.result.mission_reason, 'SCOPE_VIOLATION');
  assert.ok(!run.result.candidate.files.some(f => f.path === 'src/extra.js'));
  assert.equal(run.cliReceipts.filter(r => r.role === 'auditor').length, 0);
});

test('an Auditor BLOCK, an Antigravity ERROR and an overlapping Supervisor plan all end without VERIFIED', { ...sandboxed, timeout: 180_000 }, async t => {
  const blocked = missionLab(t, { plan: PLAN, audits: [{ verdict: 'BLOCK', findings: [] }], codex: { implementation: { files: { 'src/sum.js': GOOD_SUM } } }, agy: { implementation: { files: { 'tests/sum.test.js': SUM_TEST } } } });
  const one = blocked.start(); assert.equal((await finished(one, 60_000)).status, 'BLOCKED'); assert.equal(one.result.mission_reason, 'AUDIT_BLOCK');
  const erroring = missionLab(t, { plan: PLAN, audits: [{ verdict: 'PASS', findings: [] }], codex: { implementation: { files: { 'src/sum.js': GOOD_SUM } } }, agy: { implementation: { status: 'ERROR', exit: 1 } } });
  const two = erroring.start(); assert.equal((await finished(two, 60_000)).status, 'FAILED'); assert.match(two.result.error, /antigravity implementation ERROR/);
  assert.ok(two.events.some(e => e.type === 'provider_failed' && e.agent === 'antigravity'));
  const overlap = structuredClone(PLAN); overlap.assignments[1].write_scope = ['src/sum.js'];
  const planning = missionLab(t, { plan: overlap, audits: [] });
  const three = planning.start(); assert.equal((await finished(three, 60_000)).status, 'FAILED'); assert.equal(three.result.error, 'SUPERVISOR_PLAN_OVERLAP');
  assert.deepEqual(three.cliReceipts.map(r => r.role), ['supervisor']);
});

test('API: mission readiness is read-only and a mission cannot start without the operator code', { timeout: 60_000 }, async t => {
  const { createApi } = await import('./app.mjs');
  const { ProviderRegistry } = await import('./engine-view.mjs');
  const { request } = await import('node:http');
  const dir = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-mission-api-')));
  const ORIGIN = 'http://orchestor.test:4317', HOST = 'orchestor.test:4317';
  const api = createApi({ dataDir: dir, allowedOrigins: [ORIGIN], pairingCode: 'ABCD-EFGH', liveRunnerOptions: { evidenceDir: join(dir, 'evidence'), mission: { enabled: true, implementers: ['codex'], codexHome: join(dir, 'codex-home') } },
    providers: new ProviderRegistry({ dataDir: dir, pathEnv: '', discover: async () => ({ status: 'NOT_FOUND' }) }) });
  await new Promise(resolve => api.server.listen(0, '127.0.0.1', resolve));
  t.after(async () => { await api.shutdown(); rmSync(dir, { recursive: true, force: true }); });
  const port = api.server.address().port;
  const call = (method, path, { body, headers = {} } = {}) => new Promise((resolve, reject) => {
    const payload = body === undefined ? undefined : JSON.stringify(body);
    const req = request({ host: '127.0.0.1', port, method, path, agent: false, headers: { host: HOST, ...(payload ? { 'content-type': 'application/json' } : {}), ...headers } }, res => {
      let text = ''; res.on('data', chunk => (text += chunk)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, json: JSON.parse(text || 'null') }));
    });
    req.on('error', reject); if (payload) req.write(payload); req.end();
  });
  const boot = await call('GET', '/api/bootstrap'); const cookie = boot.headers['set-cookie'][0].split(';')[0];
  const readiness = await call('GET', '/api/mission/readiness', { headers: { cookie } });
  assert.equal(readiness.status, 200); assert.equal(readiness.json.enabled, true); assert.equal(readiness.json.codex_home_isolated, true); assert.equal(readiness.json.provider_invocations, 0);
  const mutate = (path, body = {}) => call('POST', path, { body, headers: { cookie, origin: ORIGIN, 'x-orchestor-csrf': boot.json.csrf } });
  const project = (await mutate('/api/live-projects', { name: 'api' })).json.project;
  const opened = (await mutate('/api/sessions/open')).json; const sessionId = opened.session?.id ?? opened.id;
  const refused = await mutate(`/api/sessions/${sessionId}/runs`, { text: 'x', project_id: project.id, mode: 'mission' });
  assert.equal(refused.status, 403); assert.equal(refused.json.code ?? refused.json.error?.code ?? refused.json.error, 'PAIRING_REQUIRED');
  assert.equal((await mutate(`/api/sessions/${sessionId}/runs`, { text: 'x', project_id: project.id, mode: 'swarm' })).status, 400);
  assert.equal(api.liveRunner.providerInvocations, 0); assert.equal(api.liveRunner.runs.size, 0);
});

// ---- JSON_REPAIR (run 9c0af7c9): extraction shapes, Claude CLI wrapper and diagnostics. No providers involved.
const CODEX_PLAN = { assignments: [{ agent: 'codex', write_scope: ['src/agent-history.js', 'tests/agent-history.test.js'], instructions: 'Entries { at, phase, state, summary }; counts {2,1,1} for invoked -> failed -> invoked -> completed.' }], integration_notes: 'Only one implementer (codex).' };
const reason = fn => { try { fn(); return 'ACCEPTED'; } catch (error) { return `${error.message}:${error.detail?.reason ?? ''}`; } };
/** The `--output-format json` wrapper as Claude CLI 2.1.302 printed it in run 9c0af7c9 (key order kept, ids replaced). */
const claudeWrapper = (result, extra = {}) => JSON.stringify({ type: 'result', subtype: 'success', is_error: false, duration_ms: 20432, num_turns: 1, result, session_id: '[id]', total_cost_usd: 0, ttft_ms: 2927, uuid: '[id]', result_index: 0, ...extra });

test('extraction accepts pure JSON, one complete fenced block and a preamble ending in one object — and names the shape', () => {
  const plan = JSON.stringify(CODEX_PLAN);
  const shape = text => extractJsonObjectWithShape(text).shape;
  assert.equal(shape(plan), 'json');
  assert.equal(shape(`\n  ${plan}\n`), 'json');
  assert.equal(shape('```json\n' + plan + '\n```'), 'fenced_json');
  assert.equal(shape('Here is the plan:\n```json\n' + plan + '\n```\n'), 'fenced_json');
  assert.equal(shape('Here is the plan:\n\n' + plan), 'preamble_json');
  // The defect of run 9c0af7c9: a preamble restating the objective with braces made the old fallback start at the wrong '{'.
  assert.equal(shape('Each entry is { at, phase, state, summary } and summarizeAgent returns {2,1,1}-style counts. Plan:\n\n' + plan), 'preamble_json');
  assert.equal(shape('Empty input returns {} and [].\n' + plan), 'preamble_json');
  assert.deepEqual(parseSupervisorPlan('Each entry is { at, phase, state, summary }. Plan:\n' + plan, { implementers: ['codex'] }).assignments[0].write_scope, ['src/agent-history.js', 'tests/agent-history.test.js']);
});

test('extraction refuses incomplete, trailing, multiple, unclosed, ambiguous and non-object replies with a precise reason', () => {
  const plan = JSON.stringify(CODEX_PLAN), other = JSON.stringify({ ...CODEX_PLAN, integration_notes: 'other plan' });
  const cases = {
    '': 'EMPTY', '   ': 'EMPTY', 'no json at all': 'NO_JSON', [plan.slice(0, -1)]: 'INCOMPLETE_JSON', [`Plan: ${plan.slice(0, -2)}}`]: 'INCOMPLETE_JSON',
    '{"assignments": {"agent":"codex"}': 'INCOMPLETE_JSON', [`${plan}\nLet me know if you want changes.`]: 'TRAILING_TEXT',
    ['```json\n' + plan + '\n```\nDone.']: 'TRAILING_TEXT', ['```json\n' + plan + '\n```\n```json\n' + other + '\n```']: 'MULTIPLE_FENCED_BLOCKS',
    ['```json\n' + plan]: 'UNCLOSED_FENCE', [`First option ${plan}\nSecond option ${other}`]: 'AMBIGUOUS_OBJECTS',
    [`Example {"agent":"antigravity"} then\n${plan}`]: 'AMBIGUOUS_OBJECTS', ['Draft:\n' + plan + '\n```json\n' + other + '\n```']: 'AMBIGUOUS_OBJECTS',
    [`[${plan}]`]: 'NOT_AN_OBJECT', ['```json\n[1,2]\n```']: 'NOT_AN_OBJECT',
  };
  for (const [text, expected] of Object.entries(cases)) assert.equal(reason(() => extractJsonObject(text)), `MISSION_JSON_INVALID:${expected}`, JSON.stringify(text).slice(0, 80));
  assert.equal(reason(() => extractJsonObject('x'.repeat(200_001))), 'MISSION_JSON_INVALID:TOO_LARGE');
});

test('a correctly extracted plan still has to satisfy the full contract (keys, scopes, overlap, agents)', () => {
  const wrap = value => 'Plan:\n' + JSON.stringify(value);
  const implementers = ['codex', 'antigravity'];
  assert.equal(reason(() => parseSupervisorPlan(wrap({ ...PLAN, approved: true }), { implementers })), 'SUPERVISOR_PLAN_INVALID:');
  assert.match(reason(() => parseSupervisorPlan(wrap({ ...PLAN, assignments: [PLAN.assignments[0], { ...PLAN.assignments[1], write_scope: ['src/sum.js'] }] }), { implementers })), /SUPERVISOR_PLAN_OVERLAP/);
  assert.match(reason(() => parseSupervisorPlan(wrap({ ...PLAN, assignments: [{ ...PLAN.assignments[0], write_scope: ['package.json'] }, PLAN.assignments[1]] }), { implementers })), /SUPERVISOR_PLAN_PATH/);
  assert.match(reason(() => parseSupervisorPlan(wrap(CODEX_PLAN), { implementers })), /SUPERVISOR_PLAN_ASSIGNMENTS/);
  assert.equal(reason(() => parseAuditVerdict('Verdict:\n{"verdict":"PASS","findings":[]}')), 'ACCEPTED');
  assert.equal(reason(() => parseAuditVerdict('{"verdict":"PASS","findings":[]}\nLooks good.')), 'MISSION_JSON_INVALID:TRAILING_TEXT');
});

test('Claude CLI replies are read only from `result`: JSON wrapper, JSON array and NDJSON; errors and missing results fail closed', () => {
  const text = 'Plan:\n' + JSON.stringify(CODEX_PLAN);
  assert.deepEqual(claudeFinalText(claudeWrapper(text) + '\n'), { text, response_type: 'json', extracted_from: 'result' });
  assert.deepEqual(claudeFinalText(JSON.stringify([{ type: 'system', subtype: 'init' }, { type: 'assistant', message: {} }, JSON.parse(claudeWrapper(text))])), { text, response_type: 'json_array', extracted_from: 'result' });
  const ndjson = [{ type: 'system', subtype: 'init' }, { type: 'assistant', message: { content: [{ type: 'text', text: '{"decoy":true}' }] } }, JSON.parse(claudeWrapper(text))].map(v => JSON.stringify(v)).join('\n');
  assert.deepEqual(claudeFinalText(ndjson), { text, response_type: 'ndjson', extracted_from: 'result' });
  assert.equal(reason(() => claudeFinalText(claudeWrapper(text, { is_error: true, subtype: 'error_max_turns' }))), 'CLAUDE_RESULT_ERROR:');
  assert.equal(reason(() => claudeFinalText(JSON.stringify({ type: 'result', subtype: 'success' }))), 'CLAUDE_RESULT_MISSING:');
  assert.equal(reason(() => claudeFinalText('plain text, not the CLI wrapper')), 'CLAUDE_RESULT_MISSING:');
  assert.equal(reason(() => claudeFinalText('')), 'CLAUDE_RESULT_MISSING:');
  assert.equal(claudeFinalText(ndjson).text.includes('decoy'), false, 'assistant message text is never used');
  // End to end at the parser level: the 9c0af7c9 shape (wrapper + preamble with braces) now yields a valid plan.
  const wrapped = claudeWrapper('Each entry is { at, phase, state, summary }.\n\n' + JSON.stringify(CODEX_PLAN));
  assert.equal(parseSupervisorPlan(claudeFinalText(wrapped).text, { implementers: ['codex'] }).assignments[0].agent, 'codex');
});

test('diagnostics are sanitized and bounded, with separate hashes for the full content and the persisted fragment', () => {
  const secret = 'contact ops@example.com with Bearer abcdefghijklmnop and sk-ABCDEFGHIJKLMNOPQRST and ghp_ABCDEFGHIJKLMNOPQRST1234';
  const short = diagnosticText(secret);
  assert.equal(short.truncated, false); assert.equal(short.redactions, 4);
  for (const leaked of ['ops@example.com', 'abcdefghijklmnop', 'sk-ABCDEF', 'ghp_ABCDEF']) assert.ok(!short.persisted.includes(leaked), leaked);
  assert.equal(short.content_sha256, createHash('sha256').update(secret).digest('hex'));
  assert.notEqual(short.persisted_sha256, short.content_sha256, 'redaction changes the persisted fragment');
  const long = diagnosticText('x'.repeat(25_000));
  assert.deepEqual([long.length, long.persisted_length, long.truncated], [25_000, 20_000, true]);
  assert.notEqual(long.persisted_sha256, long.content_sha256);
  assert.equal(long.persisted_sha256, createHash('sha256').update('x'.repeat(20_000)).digest('hex'));
});
