import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { castorMcpFromEnv, castorServerArgs, codexCastorArgs } from './castor-mcp.mjs';
import { buildAgySandboxProfile } from './agy-provider.mjs';
import { missionOptionsFromEnv } from './app.mjs';

const dir = mkdtempSync(join(tmpdir(), 'castor-mcp-'));
const bin = join(dir, 'castor-mcp'); writeFileSync(bin, '');
const env = { ORCHESTOR_CASTOR_MCP: '1', ORCHESTOR_CASTOR_MCP_BIN: bin, ORCHESTOR_CASTOR_BUSCADOR: 'http://192.168.1.145:8080', ORCHESTOR_CASTOR_RUN_DIR: dir };

test('off by default and only with exactly 1', () => {
  assert.equal(castorMcpFromEnv({}), null);
  assert.equal(castorMcpFromEnv({ ...env, ORCHESTOR_CASTOR_MCP: 'true' }), null);
  assert.equal(missionOptionsFromEnv({ ORCHESTOR_MISSION_ENABLED: '1' }).castor, null);
  assert.deepEqual(missionOptionsFromEnv({ ORCHESTOR_MISSION_ENABLED: '1', ...env }).castor, { bin, buscador: env.ORCHESTOR_CASTOR_BUSCADOR, dir });
});

test('refuses incomplete configuration', () => {
  assert.throws(() => castorMcpFromEnv({ ...env, ORCHESTOR_CASTOR_MCP_BIN: 'castor-mcp' }), /CASTOR_MCP_BIN_INVALID/);
  assert.throws(() => castorMcpFromEnv({ ...env, ORCHESTOR_CASTOR_MCP_BIN: join(dir, 'missing') }), /CASTOR_MCP_BIN_INVALID/);
  assert.throws(() => castorMcpFromEnv({ ...env, ORCHESTOR_CASTOR_BUSCADOR: 'file:///etc' }), /CASTOR_BUSCADOR_INVALID/);
  assert.throws(() => castorMcpFromEnv({ ...env, ORCHESTOR_CASTOR_RUN_DIR: join(dir, 'nope') }), /CASTOR_RUN_DIR_INVALID/);
});

test('codex receives the server as config overrides with its own agent tag', () => {
  const cfg = castorMcpFromEnv(env);
  assert.deepEqual(codexCastorArgs(null), []);
  const args = codexCastorArgs(cfg);
  assert.deepEqual(args, ['-c', `mcp_servers.castor.command="${bin}"`, '-c', `mcp_servers.castor.args=${JSON.stringify(castorServerArgs(cfg, 'codex'))}`]);
  assert.deepEqual(castorServerArgs(cfg, 'codex'), ['-buscador', env.ORCHESTOR_CASTOR_BUSCADOR, '-pendientes', join(dir, 'pendientes.jsonl'), '-log', join(dir, 'llamadas.jsonl'), '-agente', 'codex']);
});

test('agy sandbox opens exec and write only for the Castor binary and run directory', () => {
  const base = { home: '/Users/u', worktree: '/w/wt', binary: '/opt/agy/agy', tmpDir: '/w/tmp', node: '/usr/local/bin/node', cacheDir: '/w/cache' };
  const plain = buildAgySandboxProfile(base);
  assert.doesNotMatch(plain, /castor/);
  const profile = buildAgySandboxProfile({ ...base, extraExec: ['/c/castor-mcp'], extraWrite: ['/c/run'] });
  assert.match(profile.split('\n').find(line => line.startsWith('(allow process-exec*')), /\(literal "\/c\/castor-mcp"\)\)$/);
  assert.match(profile.split('\n').find(line => line.startsWith('(allow file-write*')), /\(subpath "\/c\/run"\)\)$/);
  assert.throws(() => buildAgySandboxProfile({ ...base, extraExec: ['relative'] }), /AGY_EXTRA_EXEC/);
});

test('a codex implementer gets the Castor overrides and prompt hint only when enabled', async () => {
  const { LiveRunner } = await import('./live-runner.mjs');
  const { CASTOR_PROMPT_HINT } = await import('./castor-mcp.mjs');
  const calls = [];
  for (const castor of [null, castorMcpFromEnv(env)]) {
    const runner = new LiveRunner(mkdtempSync(join(tmpdir(), 'castor-lr-')), { evidenceDir: dir, mission: { codexHome: '/isolated/codex', castor } });
    runner.invoke = async (run, options) => { calls.push(options); return {}; };
    const run = { id: 'r', status: 'RUNNING', events: [], listeners: [], executables: { codex: { path: '/bin/codex', sha256: 'x' } } };
    await runner.implementer(run, 'codex', { worktree: { path: '/w/codex' } }, 'do it', 'implementation');
    assert.equal(run.events.some(event => event.type === 'castor_mcp_attached'), castor !== null);
  }
  const [off, on] = calls;
  assert.equal(off.args.includes('-c'), false); assert.equal(off.args.at(-1), 'do it');
  assert.deepEqual(on.args.slice(-6, -1), ['--skip-git-repo-check', ...codexCastorArgs(castorMcpFromEnv(env))]);
  assert.equal(on.args.at(-1), `do it${CASTOR_PROMPT_HINT}`); assert.equal(on.promptIndex, on.args.length - 1);
});
