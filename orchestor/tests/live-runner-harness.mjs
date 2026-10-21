// Harness for live-runner reliability tests: a private PATH whose `codex` and
// `claude` are the deterministic fixture, and a LiveRunner over a temp data dir.
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { LiveRunner } from '../server/live-runner.mjs';

const FIXTURE = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'fake-provider.mjs');
export const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
export const alive = pid => { try { process.kill(pid, 0); return true; } catch { return false; } };

/** Puts the fixture first on PATH as `codex` and `claude` for the duration of test `t`. */
export function fakeProviders(t, scenario, env = {}) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-live-reliability-')));
  const bin = join(root, 'bin'); mkdirSync(bin);
  const scenarioPath = join(root, 'scenario.json'); writeFileSync(scenarioPath, JSON.stringify(scenario));
  const logPath = join(root, 'provider.log'); writeFileSync(logPath, '');
  const fixtureEnv = { ORCH_FAKE_SCENARIO: scenarioPath, ORCH_FAKE_LOG: logPath, ...Object.fromEntries(Object.entries(env).filter(([key]) => key.startsWith('ORCH_FAKE_'))) };
  for (const name of ['codex', 'claude']) {
    const file = join(bin, name);
    writeFileSync(file, `#!${process.execPath}\nObject.assign(process.env, ${JSON.stringify(fixtureEnv)});\nvoid import(${JSON.stringify(pathToFileURL(FIXTURE).href)});\n`);
    chmodSync(file, 0o755);
  }
  const saved = Object.fromEntries(['PATH', 'NODE_TEST_CONTEXT', ...Object.keys(env)].map(key => [key, process.env[key]]));
  // The project's own `npm test` must not inherit this file's node:test context.
  delete process.env.NODE_TEST_CONTEXT;
  Object.assign(process.env, { PATH: `${bin}:${process.env.PATH}` }, env);
  const nestedLogs = path => readdirSync(path, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? nestedLogs(join(path, entry.name)) : entry.name === 'fake-provider.jsonl' ? [join(path, entry.name)] : []);
  const log = () => [...new Set([logPath, ...nestedLogs(root)])].filter(existsSync).flatMap(path => readFileSync(path, 'utf8').trim().split('\n').filter(Boolean).map(line => JSON.parse(line))).sort((a, b) => (a.started_at ?? 0) - (b.started_at ?? 0));
  const pids = () => log().flatMap(entry => [entry.pid, entry.grandchild_pid, entry.test_pid]).filter(Boolean);
  const cleanups = [];
  t.after(async () => {
    for (const cleanup of cleanups) await cleanup();
    // Only fixture processes this test spawned are ever signalled.
    for (const pid of pids()) if (alive(pid)) { try { process.kill(pid, 'SIGKILL'); } catch {} }
    for (const [key, value] of Object.entries(saved)) value === undefined ? delete process.env[key] : (process.env[key] = value);
    for (const key of Object.keys(env)) if (!(key in saved)) delete process.env[key];
    await sleep(50); rmSync(root, { recursive: true, force: true });
  });
  return { root, log, pids, onCleanup: cleanup => cleanups.push(cleanup) };
}

export function harness(t, scenario, options = {}, env = {}) {
  const fake = fakeProviders(t, scenario, env);
  const codexHome = join(fake.root, 'codex-home'); mkdirSync(codexHome);
  const home = join(fake.root, 'provider-home'); mkdirSync(home);
  const userCache = join(fake.root, 'provider-user-cache'); mkdirSync(userCache);
  for (const name of ['.ssh', '.aws', '.gnupg', '.config', '.gemini', '.codex', '.claude', 'Library/Caches/claude-cli-nodejs']) mkdirSync(join(home, name), { recursive: true });
  for (const name of ['.claude.json', '.ssh/sentinel', '.aws/sentinel', '.gnupg/sentinel', '.config/sentinel', '.gemini/sentinel', '.codex/sentinel']) writeFileSync(join(home, name), 'sentinel');
  const runner = new LiveRunner(join(fake.root, 'data'), { evidenceDir: join(fake.root, 'evidence'), single: { enabled: true, codexHome }, implementerSandbox: { home, userCacheDir: () => userCache, networkProbe: async () => ({ code: 0, stdout: 'HEAD 403', termination: 'CONFIRMED' }) }, ...options });
  const project = runner.createProject('reliability');
  fake.onCleanup(() => { for (const run of runner.runs.values()) if (run.status === 'RUNNING') runner.cancel(run.id); });
  const start = (provider = 'codex', text = 'Add an add(a, b) function with tests.') => runner.start({ projectId: project.id, provider, text, owner: 'owner-a', sessionId: 'session-a' });
  return { ...fake, runner, project, providerHome: home, providerUserCache: userCache, start };
}

export function finished(run, ms = 20_000) {
  if (run.status !== 'RUNNING') return Promise.resolve(run.events.at(-1));
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(`run still ${run.status} after ${ms}ms; last event ${run.events.at(-1)?.type}`)), ms);
    run.listeners.add(event => { if (event?.type === 'run_finished') { clearTimeout(timer); resolve(event); } });
  });
}

export async function until(predicate, ms = 10_000, label = 'condition') {
  const deadline = Date.now() + ms;
  while (Date.now() < deadline) { const value = predicate(); if (value) return value; await sleep(25); }
  throw new Error(`timed out waiting for ${label}`);
}
