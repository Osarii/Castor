// API shutdown with a live run in progress: provider groups must be killed (not
// orphaned), the run must reach an explicit terminal state, and an attached SSE
// client must not keep the server from closing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { request } from 'node:http';
import { join } from 'node:path';
import { createApi } from '../server/app.mjs';
import { ProviderRegistry } from '../server/engine-view.mjs';
import { alive, fakeProviders, until } from './live-runner-harness.mjs';

const ORIGIN = 'http://orchestor.test:4317';
const HOST = 'orchestor.test:4317';

test('API shutdown ends live runs, kills their providers, and closes attached SSE streams', { timeout: 60_000 }, async t => {
  const fake = fakeProviders(t, { implementation: 'hang-ignore-term' });
  const data = join(fake.root, 'data');
  const singleCodexHome = join(fake.root, 'single-codex-home');
  const api = createApi({ dataDir: data, allowedOrigins: [ORIGIN], pairingCode: 'ABCD-EFGH', liveRunnerOptions: { evidenceDir: join(fake.root, 'evidence'), killGraceMs: 300, single: { enabled: true, codexHome: singleCodexHome } }, providers: new ProviderRegistry({ dataDir: data, pathEnv: '', discover: async () => { throw new Error('discovery must not run'); } }) });
  await new Promise(resolve => api.server.listen(0, '127.0.0.1', resolve));
  fake.onCleanup(() => api.server.listening && api.server.closeAllConnections());
  const port = api.server.address().port;
  const call = (method, path, { body, headers = {} } = {}) => new Promise((resolve, reject) => {
    const payload = body === undefined ? undefined : JSON.stringify(body);
    const req = request({ host: '127.0.0.1', port, method, path, agent: false, headers: { host: HOST, ...(payload ? { 'content-type': 'application/json' } : {}), ...headers } }, res => {
      let text = ''; res.on('data', chunk => (text += chunk)); res.on('end', () => resolve({ status: res.statusCode, headers: res.headers, json: JSON.parse(text || 'null') }));
    });
    req.on('error', reject); if (payload) req.write(payload); req.end();
  });
  const boot = await call('GET', '/api/bootstrap');
  const cookie = boot.headers['set-cookie'][0].split(';')[0];
  const mutate = (path, body = {}) => call('POST', path, { body, headers: { cookie, origin: ORIGIN, 'x-orchestor-csrf': boot.json.csrf } });
  const project = (await mutate('/api/live-projects', { name: 'shutdown' })).json.project;
  const opened = (await mutate('/api/sessions/open')).json;
  const sessionId = opened.session?.id ?? opened.id;
  const unpaired = await mutate(`/api/sessions/${sessionId}/runs`, { text: 'Add an add(a, b) function with tests.', project_id: project.id, mode: 'single' });
  assert.equal(unpaired.status, 403); assert.equal(unpaired.json.error.code, 'PAIRING_REQUIRED');
  assert.equal(api.liveRunner.providerInvocations, 0); assert.equal(api.liveRunner.runs.size, 0);
  await mutate('/api/pair', { code: 'ABCD-EFGH' });
  const started = await mutate(`/api/sessions/${sessionId}/runs`, { text: 'Add an add(a, b) function with tests.', project_id: project.id, provider: 'codex' });
  assert.equal(started.status, 202);

  let sse = ''; let sseEnded = false;
  request({ host: '127.0.0.1', port, path: `/api/runs/${started.json.run_id}/events`, agent: false, headers: { host: HOST, cookie } }, res => {
    res.setEncoding('utf8'); res.on('data', chunk => (sse += chunk)); res.on('end', () => (sseEnded = true));
  }).end();
  await until(() => fake.log().length === 1 && sse.includes('provider_started'), 20_000, 'provider start and SSE attach');

  const began = Date.now();
  await api.shutdown();
  assert.ok(Date.now() - began < 5_000, `shutdown took ${Date.now() - began}ms`);
  assert.equal(api.server.listening, false);
  const run = api.liveRunner.runs.get(started.json.run_id);
  assert.equal(run.status, 'FAILED');
  assert.equal(run.result.error, 'RUN_INTERRUPTED_BY_SHUTDOWN');
  assert.equal(run.chatMessagePersisted, true);
  await until(() => sseEnded, 2_000, 'SSE stream end');
  assert.match(sse, /"type":"run_finished","at":"[^"]+","status":"FAILED"/);
  assert.equal(fake.pids().some(alive), false);
});
