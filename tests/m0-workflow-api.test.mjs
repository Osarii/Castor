import test from 'node:test';
import assert from 'node:assert/strict';
import { request } from 'node:http';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createApi } from '../server/app.mjs';
import { ProviderRegistry, REGISTRY_SCHEMA } from '../server/engine-view.mjs';
import { createPlan } from '../src/executor.mjs';
import { canonicalJson } from '../src/contracts.mjs';
import { fixture } from './helpers.mjs';

const ORIGIN = 'http://orchestor.test:4317'; const HOST = 'orchestor.test:4317'; const CODE = 'ABCD-EFGH';
const hash = value => createHash('sha256').update(canonicalJson(value)).digest('hex');
const task = (id, depends_on = []) => ({ id, owner: `owner-${id}`, write_scope: [`src/${id}/**`], depends_on, acceptance_criteria: ['The simulation completes without invoking a provider.'], provider: { name: 'codex', model: 'fake-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['node', '--version']] });
const plan = (count = 3) => ({ schema: 'orchestor.plan/v2', objective: 'Verify an automated three-task simulation through the local API.', disposable_only: true, tasks: Array.from({ length: count }, (_, n) => task(`task-${String(n + 1).padStart(2, '0')}`, n ? [`task-${String(n).padStart(2, '0')}`] : [])) });

function tempDir(t) { const dir = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-m0f-api-'))); t.after(() => rmSync(dir, { recursive: true, force: true })); return dir; }
async function start(t, options = {}) {
  const data = tempDir(t); const api = createApi({ dataDir: data, allowedOrigins: [ORIGIN], pairingCode: CODE, ...options, providers: new ProviderRegistry({ dataDir: data, pathEnv: '', discover: async () => { throw new Error('not used'); } }) });
  await new Promise(resolve => api.server.listen(0, '127.0.0.1', resolve)); const port = api.server.address().port;
  t.after(() => new Promise(resolve => api.server.listening ? api.server.close(resolve) : resolve()));
  const call = (method, path, { headers = {}, body } = {}) => new Promise((resolve, reject) => { const payload = body === undefined ? undefined : JSON.stringify(body); const req = request({ host: '127.0.0.1', port, method, path, agent: false, headers: { host: HOST, ...(payload ? { 'content-type': 'application/json' } : {}), ...headers } }, res => { let text = ''; res.on('data', value => { text += value; }); res.on('end', () => { let json; try { json = JSON.parse(text); } catch {} resolve({ status: res.statusCode, json, text, headers: res.headers }); }); }); req.on('error', reject); if (payload) req.write(payload); req.end(); });
  const client = async () => { const boot = await call('GET', '/api/bootstrap'); const cookie = boot.headers['set-cookie'][0].split(';')[0]; return { get: path => call('GET', path, { headers: { cookie } }), mutate: (method, path, body = {}, headers = {}) => call(method, path, { body, headers: { cookie, origin: ORIGIN, 'x-orchestor-csrf': boot.json.csrf, ...headers } }), cookie, csrf: boot.json.csrf }; };
  return { data, call, client };
}
function register(t, data) { const f = fixture(t); const created = createPlan({ file: f.planFile, stateFile: f.stateFile, repo: f.repo, disposableRoot: f.root, worktreeRoot: f.worktreeRoot }); writeFileSync(join(data, 'projects.json'), JSON.stringify({ schema: REGISTRY_SCHEMA, projects: [{ id: 'fixture', label: 'Fixture', state_file: f.stateFile, disposable: true }] })); return { f, created }; }
async function prepared(t, options = {}, count = 3) { const env = await start(t, options); const { f } = register(t, env.data); const c = await env.client(); const session = (await c.mutate('POST', '/api/sessions/open')).json.session.id; await c.mutate('PUT', `/api/sessions/${session}/project`, { project_id: 'fixture' }); const draft = (await c.mutate('POST', `/api/sessions/${session}/drafts/import`, { plan: plan(count) })).json.draft; await c.mutate('POST', '/api/pair', { code: CODE }); return { ...env, c, f, session, draft }; }
const route = (session, suffix = '') => `/api/sessions/${session}/m0/workflow${suffix}`;

test('M0-F API binds workflow to its session, CSRF, registered project, exact plan/base, and leaves GET read-only', async t => {
  const { c, client, call, session, draft } = await prepared(t); const other = await client();
  assert.equal((await other.get(`${route(session)}?draft_id=${draft.id}`)).status, 404);
  assert.equal((await call('POST', route(session, '/prepare'), { body: { draft_id: draft.id }, headers: { cookie: c.cookie, origin: ORIGIN } })).json.error.code, 'CSRF_REJECTED');
  const created = await c.mutate('POST', route(session, '/prepare'), { draft_id: draft.id }); assert.equal(created.status, 201); assert.equal(created.json.workflow.mode, 'SIMULATED');
  assert.equal((await c.mutate('POST', route(session, '/approve'), { draft_id: draft.id, plan_sha: '0'.repeat(64), base_sha: created.json.workflow.base_sha })).status, 409);
  const before = await c.get(`${route(session)}?draft_id=${draft.id}`); const after = await c.get(`${route(session)}?draft_id=${draft.id}`); assert.deepEqual(after.json.workflow, before.json.workflow);
  const approved = await c.mutate('POST', route(session, '/approve'), { draft_id: draft.id, plan_sha: created.json.workflow.plan_sha, base_sha: created.json.workflow.base_sha }); assert.equal(approved.json.workflow.scheduler.status, 'PLAN_APPROVED');
});

test('M0-F API automatically completes ordered tasks, bounds events, and never integrates Git or invokes a provider', async t => {
  const { c, f, session, draft } = await prepared(t, {}, 32); const created = await c.mutate('POST', route(session, '/prepare'), { draft_id: draft.id }); await c.mutate('POST', route(session, '/approve'), { draft_id: draft.id, plan_sha: created.json.workflow.plan_sha, base_sha: created.json.workflow.base_sha }); const done = await c.mutate('POST', route(session, '/start'), { draft_id: draft.id });
  assert.equal(done.json.provider_invocations, 0); assert.equal(done.json.workflow.scheduler.status, 'WORKFLOW_SIMULATION_COMPLETED'); assert.ok(done.json.workflow.scheduler.events.length <= 128); assert.ok(done.json.workflow.scheduler.events.every((event, index, all) => !index || event.sequence > all[index - 1].sequence)); assert.deepEqual(Object.values(done.json.workflow.scheduler.tasks).map(value => value.status), Array(32).fill('COMPLETED'));
  assert.equal(execFileSync('git', ['-C', f.repo, 'status', '--porcelain'], { encoding: 'utf8' }), ''); assert.equal(execFileSync('git', ['-C', f.repo, 'branch', '--format=%(refname:short)'], { encoding: 'utf8' }).trim().split('\n').filter(name => name.startsWith('task/')).length, 0);
});

test('M0-F API ignores a supplied dispatcher and uses only its private simulation boundary', async t => {
  let calls = 0; const realDispatcher = { async dispatch() { calls += 1; throw new Error('must never execute'); } };
  const { c, session, draft } = await prepared(t, { m0Dispatcher: realDispatcher }); const created = await c.mutate('POST', route(session, '/prepare'), { draft_id: draft.id }); await c.mutate('POST', route(session, '/approve'), { draft_id: draft.id, plan_sha: created.json.workflow.plan_sha, base_sha: created.json.workflow.base_sha }); const done = await c.mutate('POST', route(session, '/start'), { draft_id: draft.id });
  assert.equal(done.status, 200); assert.equal(done.json.workflow.scheduler.status, 'WORKFLOW_SIMULATION_COMPLETED'); assert.equal(calls, 0); assert.equal(done.json.provider_invocations, 0);
});

test('M0-F API rejects corrupt state and fails closed on an uncertain restart', async t => {
  const { c, f, session, draft } = await prepared(t); const created = await c.mutate('POST', route(session, '/prepare'), { draft_id: draft.id }); const directory = join(f.root, '.orchestor-m0'); const file = join(directory, readdirSync(directory)[0]); const corrupt = readFileSync(file, 'utf8'); writeFileSync(file, '{broken'); assert.equal((await c.get(`${route(session)}?draft_id=${draft.id}`)).status, 409); writeFileSync(file, corrupt);
  const state = JSON.parse(corrupt); state.scheduler.status = 'PLAN_APPROVED'; state.scheduler.tasks['task-01'].status = 'RUNNING'; const { integrity, ...body } = state; state.integrity = hash(body); writeFileSync(file, JSON.stringify(state)); const recovered = await c.mutate('POST', route(session, '/start'), { draft_id: draft.id }); assert.equal(recovered.status, 200); assert.equal(recovered.json.workflow.scheduler.tasks['task-01'].status, 'BLOCKED_RECOVERY'); assert.equal(recovered.json.workflow.scheduler.status, 'BLOCKED'); assert.equal(recovered.json.provider_invocations, 0); assert.ok(created.json.workflow.revision > 0);
});
