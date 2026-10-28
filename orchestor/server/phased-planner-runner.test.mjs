import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { request } from 'node:http';
import { join } from 'node:path';
import { createSafeGit, registeredWorktreeIdentity, repositoryIdentity } from '../src/safe-git.mjs';
import { finished, harness } from '../tests/live-runner-harness.mjs';
import { phasedPlannerSchema, validatePlannerPolicy } from './phase-planner.mjs';
import { phasedPlanHash } from './phased-plan.mjs';
import { createApi, missionOptionsFromEnv } from './app.mjs';
import { ProviderRegistry } from './engine-view.mjs';
import { runtimeIdentity } from './live-runner.mjs';
import { readRuntimeCatalog } from './catalogo.mjs';

const objective = 'Implement backend and frontend modules with passing tests';
const policy = { implementers: ['codex'], test_contract: 'npm test (node --test)', max_total_invocations: 6,
  timeout_per_invocation_ms: 120_000, max_phases: 2, max_repairs: 0, allowed_prefixes: ['src/', 'tests/'] };
const phase = (id, depends_on, files) => ({ id, title: `${id} work`, depends_on,
  assignments: [{ id: `${id}-impl`, agent: 'codex', write_scope: files }],
  objectives: files.map((path, i) => ({ id: `${id}-${i}`, statement: `Verify ${path}`,
    verification: { kind: path.startsWith('tests/') ? 'test_file' : 'file_in_candidate', path } })),
  limits: { max_repairs: 0, max_provider_invocations: 3 },
  context: { from_phases: depends_on, include: ['changed_files'], max_bytes: 4096 } });
const proposal = { modulos: [], phases: [
  phase('backend', [], ['src/add.js', 'tests/add.test.js']),
  phase('frontend', ['backend'], ['src/ui.js', 'tests/ui.test.js']),
] };

function lab(t, reply = proposal, overrides = {}, plannerPolicy = policy) {
  const h = harness(t, { supervisor: 'supervisor-plan', planner_proposal: reply,
    implementation: ['impl-pass', 'impl-ui'], audit: 'audit-pass', ...overrides });
  const path = join(h.root, 'planner-policy.json');
  writeFileSync(path, JSON.stringify(plannerPolicy));
  Object.assign(h.runner.mission, { enabled: true, implementers: ['codex'], codexHome: join(h.root, 'codex-home'), plannerPolicy: path });
  const baseSha = createSafeGit(repositoryIdentity({ repo: h.project.repoPath })).run(['rev-parse', 'HEAD']).trim();
  const start = () => h.runner.start({ projectId: h.project.id, text: objective, mode: 'phased', owner: 'owner-a', sessionId: 'session-a' });
  return { ...h, path, baseSha, start };
}

test('layered backend and frontend plan verifies six phases with candidate handoffs and context packs', { timeout: 180_000 }, async t => {
  const plannerPolicy = { ...policy, max_phases: 6, max_total_invocations: 60, allowed_prefixes: ['backend/', 'frontend/'] };
  const files = [
    ['backend/data.js', 'backend/tests/data.test.js'],
    ['backend/api.js'],
    ['backend/service.js'],
    ['frontend/view.js'],
    ['frontend/integration.js'],
    ['frontend/app.js'],
  ];
  const ids = ['data', 'api', 'service', 'view', 'integration', 'app'];
  const plan = { modulos: [], phases: ids.map((id, index) => ({
    ...phase(id, index ? [ids[index - 1]] : [], files[index]),
    objectives: files[index].map((path, fileIndex) => ({ id: `${id}-${fileIndex}`, statement: `Verify ${path}`,
      verification: { kind: path.includes('/tests/') ? 'test_file' : 'file_in_candidate', path } })),
  })) };
  const h = lab(t, plan, { implementation: 'impl-layout' }, plannerPolicy);
  const run = h.start();
  assert.equal((await finished(run, 170_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 2000));
  assert.deepEqual(run.result.phases.map(entry => entry.status), ids.map(() => 'VERIFIED'));
  assert.equal(run.result.phases[0].base_sha, h.baseSha);
  for (let index = 1; index < ids.length; index++) {
    assert.equal(run.result.phases[index].base_sha, run.result.phases[index - 1].candidate_sha);
    assert.ok(run.result.phases[index].context_pack_sha256);
    assert.ok(run.result.phases[index].context_pack_bytes > 0);
  }
  assert.deepEqual([run.result.planning_invocations, run.result.phase_invocations, run.invocations, run.budget], [1, 18, 19, 62]);
  assert.deepEqual(run.result.phases.map(entry => entry.provider_invocations), ids.map(() => 3));
});

test('Claude OAuth failure in planning keeps its code, spends one invocation and provisions nothing', { timeout: 90_000 }, async t => {
  for (const supervisor of ['claude-auth-401', 'claude-auth-403']) {
    const h = lab(t, proposal, { planner_proposal: undefined, supervisor });
    const run = h.start();
    assert.equal((await finished(run, 80_000)).status, 'FAILED');
    assert.match(run.result.error, /^PROVIDER_AUTH_FAILED: Claude no tiene sesión válida:/);
    assert.equal(run.result.mission_reason, run.result.error);
    assert.deepEqual([run.result.planning_invocations, run.result.phase_invocations, run.invocations], [1, 0, 1]);
    assert.equal(run.events.find(event => event.type === 'provider_failed').code, 'PROVIDER_AUTH_FAILED');
    assert.equal(run.events.find(event => event.type === 'run_finished').result.error, run.result.error);
    assert.equal(run.events.some(event => event.type === 'worktree_created'), false);
    assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
  }
});

test('unknown module proposal gets one planning retry, records both attempts, and then verifies', { timeout: 120_000 }, async t => {
  const invalid = structuredClone(proposal); invalid.modulos = ['not-in-runtime-catalog'];
  const h = lab(t, [invalid, { ...structuredClone(proposal), modulos: [] }]);
  const run = h.start();
  assert.equal((await finished(run, 110_000)).status, 'VERIFIED', JSON.stringify({ result: run.result, events: run.events, log: h.log() }).slice(0, 9000));
  assert.equal(run.result.planning_invocations, 2);
  assert.equal(run.events.filter(event => event.type === 'phased_plan_rejected').length, 1);
  assert.equal(run.events.filter(event => event.type === 'phased_plan_retry').length, 1);
  assert.deepEqual(run.result.plan_rejections.map(item => item.attempt), [1]);
  assert.equal(run.result.plan_rejections[0].detail.reason, 'UNKNOWN_MODULE');
  assert.equal(run.result.phase_invocations, 6);
  assert.equal(run.events.some(event => event.type === 'provider_started' && event.role === 'implementer'), true);
});

test('planner schema and catalog hash come from the pinned engine, not project catalog files', { timeout: 90_000 }, async t => {
  const h = lab(t, { ...structuredClone(proposal), modulos: ['project-only'] }, {}, { ...policy, allowed_prefixes: ['backend/', 'frontend/'] });
  const path = join(h.project.repoPath, 'catalog/modulos/project-only');
  mkdirSync(path, { recursive: true });
  writeFileSync(join(path, 'modulo.json'), JSON.stringify({ schema: 'castor.modulo/v1', id: 'project-only', version: '1', titulo: 'No confiable', descripcion: 'No usar desde el proyecto', dependencias: [], etiquetas: [], ideas_pdf: [], tablas: [], rutas_api: [], paginas: [], roles: [], puntos_de_ajuste: [] }));
  const projectGit = createSafeGit(repositoryIdentity({ repo: h.project.repoPath }));
  projectGit.run(['add', '--', 'catalog/modulos/project-only/modulo.json']);
  projectGit.run(['commit', '-q', '-m', 'Project supplied catalog entry'], { config: { 'user.name': 'Fixture', 'user.email': 'fixture@invalid' } });
  const runtime = runtimeIdentity();
  const runtimeCatalog = readRuntimeCatalog(createSafeGit(registeredWorktreeIdentity({ worktree: runtime.root })), runtime.head, ['backend/', 'frontend/']);
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'FAILED');
  assert.equal(run.result.mission_reason, 'UNKNOWN_MODULE');
  assert.equal(run.result.planning_invocations, 2);
  assert.equal(run.catalog.catalog_sha256, runtimeCatalog.catalog_sha256);
  const planner = h.log().find(entry => entry.behavior === 'planner-proposal');
  assert.deepEqual(planner.json_schema.properties.modulos.items.enum, runtimeCatalog.modules.map(module => module.id));
  assert.equal(planner.json_schema.properties.modulos.items.enum.includes('project-only'), false);
  assert.equal(run.events.find(event => event.type === 'plan_modules_resolved'), undefined);
  assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
});

test('engine installs selected module files in a tested base commit without a provider call', { timeout: 120_000 }, async t => {
  const plannerPolicy = { ...policy, allowed_prefixes: ['backend/', 'frontend/'] };
  const backendPhase = phase('backend', [], ['backend/data.js', 'backend/tests/data.test.js']);
  backendPhase.objectives = backendPhase.objectives.map((item, index) => ({ ...item, verification: { kind: index ? 'test_file' : 'file_in_candidate', path: index ? 'backend/tests/data.test.js' : 'backend/data.js' } }));
  const h = lab(t, { modulos: ['citas'], phases: [backendPhase] }, { implementation: 'impl-layout' }, plannerPolicy);
  const testRuns = [];
  h.runner.tests = async (run, phaseName) => { testRuns.push({ phase: phaseName, invocations: run.invocations }); return { exit_code: 0, total: 26, passed: 26, failed: 0, output: '' }; };
  const run = h.start();
  assert.equal((await finished(run, 110_000)).status, 'VERIFIED', JSON.stringify(run.result).slice(0, 2000));
  const install = testRuns.find(entry => entry.phase === 'module-install');
  assert.deepEqual(install, { phase: 'module-install', invocations: 1 });
  assert.deepEqual(run.result.modules.modules.map(module => module.id), ['citas']);
  assert.match(run.result.modules.catalog_sha256, /^[a-f0-9]{64}$/);
  assert.match(run.result.modules.install_commit_sha, /^[a-f0-9]{40}$/);
  const files = createSafeGit(repositoryIdentity({ repo: h.project.repoPath })).run(['ls-tree', '-r', '--name-only', run.result.modules.install_commit_sha]).trim().split('\n');
  for (const path of Object.keys(run.result.modules.modules[0].files)) assert.ok(files.includes(path), path);
  assert.equal(run.result.phases[0].base_sha, run.result.modules.install_commit_sha);
  const evidence = JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`), 'utf8'));
  assert.deepEqual(evidence.result.modules, run.result.modules);
  assert.equal(run.result.planning_invocations, 1);
});

test('verified repair is remembered for the next run and appears only in its repair prompt', { timeout: 180_000 }, async t => {
  const plannerPolicy = { ...policy, max_total_invocations: 8, max_repairs: 1 };
  const plan = { phases: [structuredClone(proposal.phases[0])] }; plan.phases[0].limits.max_repairs = 1;
  const h = lab(t, plan, { implementation: 'impl-failing-test', correction: 'impl-pass' }, plannerPolicy);
  const first = h.start();
  assert.equal((await finished(first, 80_000)).status, 'VERIFIED', JSON.stringify({ result: first.result, events: first.events, log: h.log() }).slice(0, 9000));
  assert.equal(first.events.some(event => event.type === 'error_memory_saved'), true);
  const second = h.start();
  assert.equal((await finished(second, 80_000)).status, 'VERIFIED');
  assert.equal(second.events.some(event => event.type === 'error_memory_hit'), true);
  const repair = h.log().filter(entry => entry.phase === 'correction').at(-1);
  assert.match(repair.prompt, /Pistas verificadas de runs anteriores/);
  assert.match(repair.prompt, /parecida|exacta/);
});

test('failed phase records an error but never saves a repair solution', { timeout: 90_000 }, async t => {
  const failingPhase = phase('backend', [], ['src/add.js', 'tests/add.test.js']); failingPhase.limits.max_repairs = 1;
  const h = lab(t, { ...structuredClone(proposal), phases: [failingPhase] },
    { implementation: 'impl-failing-test', correction: 'impl-pass', audit_replies: [{ verdict: 'PASS', findings: [] }, { verdict: 'BLOCK', findings: [] }] }, { ...policy, max_total_invocations: 8, max_repairs: 1 });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'BLOCKED');
  assert.equal(run.events.some(event => event.type === 'error_memory_saved'), false);
  assert.equal(run.events.filter(event => event.type === 'tests_completed').at(-1).failed, 0);
  const memory = h.runner.errorMemory();
  assert.equal(memory.db.prepare('SELECT count(*) AS count FROM soluciones').get().count, 0);
});

test('error-memory hints are not surfaced when the auditor blocks without a repair', { timeout: 120_000 }, async t => {
  const plan = { phases: [structuredClone(proposal.phases[0])] };
  const h = lab(t, plan, { implementation: 'impl-failing-test', audit: 'audit-block' }, { ...policy, max_total_invocations: 8, max_repairs: 1 });
  const first = h.start();
  assert.equal((await finished(first, 80_000)).status, 'BLOCKED');
  const memory = h.runner.errorMemory();
  const error = memory.db.prepare('SELECT huella,herramienta,clase,mensaje_normalizado FROM errores LIMIT 1').get();
  assert.ok(error);
  const id = memory.save({ fingerprint: error.huella, tool: error.herramienta, error_class: error.clase, message_normalized: error.mensaje_normalizado }, 'Verified prior fix.', { runId: 'prior-verified-run' });
  const second = h.start();
  assert.equal((await finished(second, 80_000)).status, 'BLOCKED');
  assert.equal(second.events.some(event => event.type === 'error_memory_hit'), false);
  assert.equal(h.log().some(entry => entry.phase === 'correction'), false);
  assert.equal(memory.db.prepare('SELECT id FROM soluciones WHERE id=?').get(id).id, id);
  memory.close();
});

test('phased zero-change implementer blocks before audit and records unverified objectives', { timeout: 90_000 }, async t => {
  const h = lab(t, proposal, { implementation: 'silent-exit0' });
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'BLOCKED');
  assert.equal(run.result.phases[0].reason, 'IMPLEMENTER_INCOMPLETE');
  assert.equal(run.result.phases[0].result.objectives.every(objective => !objective.verified), true);
  assert.equal(run.cliReceipts.filter(receipt => receipt.role === 'auditor').length, 0);
  assert.equal(run.result.phases[1].status, 'NOT_STARTED');
});

test('Claude HTTP failures in phase supervision keep status and stop before implementers', { timeout: 90_000 }, async t => {
  for (const [behavior, code, message] of [
    ['claude-auth-401', 'PROVIDER_AUTH_FAILED', 'Claude no tiene sesión válida'],
    ['claude-api-429', 'PROVIDER_API_ERROR', 'Claude API devolvió HTTP 429'],
  ]) {
    const h = lab(t, proposal, { supervisor: behavior });
    const run = h.start();
    assert.equal((await finished(run, 80_000)).status, 'FAILED');
    assert.match(run.result.mission_reason, new RegExp(`^${code}: ${message}`));
    assert.equal(run.result.error, run.result.mission_reason);
    assert.equal(run.events.find(event => event.type === 'provider_failed').code, code);
    assert.equal(h.log().some(entry => entry.phase === 'implementation'), false);
    assert.deepEqual([run.result.planning_invocations, run.result.phase_invocations], [1, behavior === 'claude-api-429' ? 2 : 1]);
    assert.equal(run.events.filter(event => event.type === 'provider_retry').length, behavior === 'claude-api-429' ? 1 : 0);
  }
});

async function apiLab(t, h) {
  const origin = 'http://orchestor.test:4317';
  const api = createApi({ dataDir: join(h.root, 'api-data'), allowedOrigins: [origin], pairingCode: 'ABCD-EFGH',
    liveRunnerOptions: { evidenceDir: join(h.root, 'api-evidence'), mission: { ...h.runner.mission } },
    providers: new ProviderRegistry({ dataDir: join(h.root, 'api-data'), pathEnv: '', discover: async () => { throw new Error('discovery must not run'); } }) });
  await new Promise(resolve => api.server.listen(0, '127.0.0.1', resolve));
  t.after(() => api.server.listening && api.server.closeAllConnections());
  const port = api.server.address().port;
  const call = (method, path, body, headers = {}) => new Promise((resolve, reject) => {
    const payload = body === undefined ? undefined : JSON.stringify(body);
    const req = request({ host: '127.0.0.1', port, method, path, agent: false,
      headers: { host: 'orchestor.test:4317', ...(payload ? { 'content-type': 'application/json' } : {}), ...headers } }, res => {
      let value = ''; res.on('data', chunk => (value += chunk)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, body: JSON.parse(value || 'null') }));
    });
    req.on('error', reject); if (payload) req.write(payload); req.end();
  });
  const boot = await call('GET', '/api/bootstrap');
  const cookie = boot.headers['set-cookie'][0].split(';')[0];
  const post = (path, body) => call('POST', path, body, { cookie, origin, 'x-orchestor-csrf': boot.body.csrf });
  return { api, call: (method, path) => call(method, path, undefined, { cookie }), post };
}

test('free-form order plans two phases and verifies both with separate planning evidence', { timeout: 90_000 }, async t => {
  const h = lab(t);
  const run = h.start();
  const final = await finished(run, 80_000);
  assert.equal(final.status, 'VERIFIED', JSON.stringify(run.result).slice(0, 2000));
  assert.deepEqual(run.result.phases.map(entry => entry.status), ['VERIFIED', 'VERIFIED']);
  assert.equal(run.result.phases[0].base_sha, h.baseSha);
  assert.equal(run.result.phases[1].base_sha, run.result.phases[0].candidate_sha);
  assert.equal(run.result.plan_sha256, phasedPlanHash(run.phased.plan));
  assert.equal(run.events.find(event => event.type === 'phased_plan_proposed').plan_sha256, run.result.plan_sha256);
  assert.deepEqual(run.events.find(event => event.type === 'phased_plan_proposed').phases, run.phased.plan.phases);
  assert.deepEqual([run.result.planning_invocations, run.result.phase_invocations, run.invocations], [1, 6, 7]);
  assert.deepEqual(run.result.phases.map(entry => entry.provider_invocations), [3, 3]);
  assert.equal(run.budget, 8);
  assert.equal(run.cliReceipts[0].phase, 'phased-planning');
  assert.equal(run.cliReceipts[0].role, 'supervisor');
  const planner = h.log().find(entry => entry.behavior === 'planner-proposal');
  assert.deepEqual(planner.json_schema, phasedPlannerSchema(validatePlannerPolicy(policy)));
  assert.ok(planner.prompt.includes(objective));
  assert.ok(planner.prompt.includes('package.json'));
  const evidence = JSON.parse(readFileSync(join(h.root, 'evidence', `${run.id}.json`), 'utf8'));
  assert.equal(evidence.result.plan_sha256, run.result.plan_sha256);
  assert.equal(evidence.cli_receipts[0].phase, 'phased-planning');
  assert.deepEqual([evidence.planning_invocations, evidence.phase_invocations], [1, 6]);
});

test('F11B fake phased mission verifies Unix HTTP and fails its tests with none', { timeout: 90_000 }, async t => {
  const onePhase = { phases: [phase('backend', [], ['src/add.js', 'tests/add.test.js'])] };
  for (const [test_network, expectedStatus] of [['unix', 'VERIFIED'], ['none', 'FAILED']]) {
    const h = lab(t, onePhase, { implementation: 'impl-unix' }, { ...policy, test_network });
    const run = h.start();
    assert.equal((await finished(run, 80_000)).status, expectedStatus, JSON.stringify(run.result).slice(0, 1000));
    const tests = run.events.filter(event => event.type === 'tests_completed');
    assert.ok(tests.length > 0);
    assert.ok(tests.every(event => event.test_network === test_network));
    if (test_network === 'unix') assert.ok(tests.every(event => event.exit_code === 0));
    else assert.ok(tests.some(event => event.exit_code !== 0 && /EPERM/.test(event.output)));
  }
});

test('planner mode emits ordered phase lifecycle events with bounded completion evidence', { timeout: 90_000 }, async t => {
  const h = lab(t);
  const run = h.start();
  assert.equal((await finished(run, 80_000)).status, 'VERIFIED');
  const lifecycle = run.events.filter(event => ['phased_plan_proposed', 'plan_created', 'phase_started', 'phase_completed'].includes(event.type));
  assert.deepEqual(lifecycle.map(event => [event.type, event.phase_id ?? null]), [
    ['phased_plan_proposed', null], ['plan_created', null],
    ['phase_started', 'backend'], ['phase_completed', 'backend'],
    ['phase_started', 'frontend'], ['phase_completed', 'frontend'],
  ]);
  for (const event of lifecycle.filter(event => event.type === 'phase_completed')) {
    assert.equal(event.status, 'VERIFIED');
    assert.equal(event.provider_invocations, 3);
    assert.ok(Array.isArray(event.objectives) && event.objectives.length > 0);
    assert.ok(event.objectives.every(objective => objective.verified === true));
    assert.ok(event.context_pack_bytes === null || typeof event.context_pack_bytes === 'number');
    assert.ok(Object.hasOwn(event, 'context_pack_sha256'));
  }
  assert.deepEqual([run.result.planning_invocations, run.result.phase_invocations, run.invocations], [1, 6, 7]);
});

test('rejected supervisor proposals never provision implementers or invoke them', { timeout: 90_000 }, async t => {
  const variants = [
    [value => { value.phases[0].assignments[0].write_scope[0] = 'private/secrets.js'; }, 'PATH_NOT_ALLOWED', 1],
    [value => { value.objective = 'Replace the user order'; }, 'UNEXPECTED_KEYS', 2],
    [value => { value.phases[0].assignments[0].agent = 'antigravity'; }, 'AGENT_NOT_ALLOWED', 1],
    [value => { value.phases[0].limits.extra = true; }, 'UNEXPECTED_KEYS', 2],
  ];
  for (const [mutate, reason, planningInvocations] of variants) {
    const value = structuredClone(proposal);
    const reply = mutate(value) ?? value;
    const h = lab(t, reply);
    const run = h.start();
    const final = await finished(run, 80_000);
    assert.equal(final.status, 'FAILED');
    assert.equal(run.result.mission_reason, reason);
    assert.equal(run.result.planning_invocations, planningInvocations);
    assert.equal(run.result.phase_invocations, 0);
    assert.equal(run.invocations, planningInvocations);
    assert.equal(run.cliReceipts.length, planningInvocations);
    assert.equal(run.cliReceipts[0].role, 'supervisor');
    assert.equal(run.cliReceipts[0].reply.rejection.reason ?? run.cliReceipts[0].reply.rejection.error, reason);
    assert.equal(h.log().some(entry => entry.phase === 'implementation'), false);
    assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
    assert.ok(run.events.some(event => event.type === 'phased_plan_rejected'));
    assert.equal(run.events.some(event => event.type === 'worktree_created'), false);
  }
});

test('invalid and unreadable planner policies are unavailable before provisioning', async t => {
  const h = lab(t);
  assert.equal(missionOptionsFromEnv({ ORCHESTOR_MISSION_ENABLED: '1', ORCHESTOR_PLANNER_POLICY: h.path }).plannerPolicy, h.path);
  const { api, call } = await apiLab(t, h);
  for (const [path, code] of [[h.path, 'PLANNER_POLICY_INVALID'], [join(h.root, 'missing-policy.json'), 'PLANNER_POLICY_UNREADABLE']]) {
    if (path === h.path) writeFileSync(path, '{}');
    h.runner.mission.plannerPolicy = path;
    api.liveRunner.mission.plannerPolicy = path;
    assert.equal((await call('GET', '/api/mission/readiness')).body.phased_planner_enabled, false);
    assert.throws(() => h.start(), { message: code });
    assert.equal(h.runner.providerInvocations, 0);
    assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
  }
  await api.shutdown();
});

test('planner and manifest configuration conflict before provisioning', async t => {
  const h = lab(t);
  h.runner.mission.phasedManifest = join(h.root, 'phased-manifest.json');
  const { api, call } = await apiLab(t, h);
  assert.equal((await call('GET', '/api/mission/readiness')).body.phased_planner_enabled, false);
  assert.equal((await call('GET', '/api/mission/readiness')).body.phased_enabled, false);
  assert.throws(() => h.start(), { message: 'PHASED_CONFIG_CONFLICT' });
  assert.equal(h.runner.providerInvocations, 0);
  assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
  await api.shutdown();
});

test('valid planner readiness keeps operator authorization on phased API runs', async t => {
  const h = lab(t);
  const { api, call, post } = await apiLab(t, h);
  assert.equal((await call('GET', '/api/mission/readiness')).body.phased_planner_enabled, true);
  assert.equal((await call('GET', '/api/mission/readiness')).body.phased_enabled, false);
  const opened = await post('/api/sessions/open', {});
  const sessionId = opened.body.session?.id ?? opened.body.id;
  const order = { text: objective, project_id: h.project.id, mode: 'phased' };
  assert.equal((await post(`/api/sessions/${sessionId}/runs`, order)).status, 403);
  assert.equal(api.liveRunner.providerInvocations, 0);
  await post('/api/pair', { code: 'ABCD-EFGH' });
  let received = null;
  api.liveRunner.start = input => { received = input; return { id: 'fake-planned-run', status: 'RUNNING', projectId: input.projectId }; };
  assert.equal((await post(`/api/sessions/${sessionId}/runs`, order)).status, 202);
  assert.equal(received.mode, 'phased');
  await api.shutdown();
});

test('F13 phased objective boundary rejects before provider calls through API and direct runner', async t => {
  const h = lab(t);
  const tooLong = 'x'.repeat(1201);
  const run = h.runner.start({ projectId: h.project.id, text: tooLong, mode: 'phased', owner: 'owner-a', sessionId: 'session-a' });
  assert.equal((await finished(run, 80000)).status, 'FAILED');
  assert.equal(run.result.mission_reason, 'OBJECTIVE_TOO_LONG');
  assert.deepEqual(run.result.error_detail, { length: 1201, max: 1200, min: 12 });
  assert.equal(run.invocations, 0);
  assert.deepEqual(readdirSync(h.project.worktreeRoot), []);
  const { api, post } = await apiLab(t, h);
  const opened = await post('/api/sessions/open', {});
  const sessionId = opened.body.session?.id ?? opened.body.id;
  await post('/api/pair', { code: 'ABCD-EFGH' });
  const path = `/api/sessions/${sessionId}/runs`;
  const rejected = await post(path, { text: tooLong, project_id: h.project.id, mode: 'phased' });
  assert.equal(rejected.status, 400);
  assert.equal(rejected.body.error.code, 'OBJECTIVE_TOO_LONG');
  assert.equal(rejected.body.error.detail.length, 1201);
  assert.match(rejected.body.error.message, /máximo es 1200/);
  const longer = await post(path, { text: 'x'.repeat(2001), project_id: h.project.id, mode: 'phased' });
  assert.equal(longer.status, 400);
  assert.equal(longer.body.error.code, 'OBJECTIVE_TOO_LONG');
  let accepted = false;
  api.liveRunner.start = () => { accepted = true; return { id: 'valid-boundary', status: 'RUNNING' }; };
  assert.equal((await post(path, { text: 'x'.repeat(1200), project_id: h.project.id, mode: 'phased' })).status, 202);
  assert.equal(accepted, true);
  await api.shutdown();
});
