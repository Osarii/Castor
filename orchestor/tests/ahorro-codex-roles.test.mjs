import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { LiveRunner } from '../server/live-runner.mjs';

const original = ['exec', '--json', '--ignore-user-config', '--sandbox', 'workspace-write', '--cd', '/tmp/work', '--ephemeral', '--skip-git-repo-check', 'prompt'];
function runner(t, mission = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'orchestor-codex-roles-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return new LiveRunner(dir, { mission });
}

test('Codex conserva argv sin configuración y fija modelo y esfuerzo por rol', t => {
  const plain = runner(t);
  assert.deepEqual(plain.codexArgs('implementation', original), original);
  const configured = runner(t, { codexRoles: { implementation: { model: 'gpt-6.1-sol', model_reasoning_effort: 'medium' }, repair: { model: 'gpt-6.1-terra' } } });
  assert.deepEqual(configured.codexArgs('implementation', original), ['exec', '--model', 'gpt-6.1-sol', '-c', 'model_reasoning_effort=medium', ...original.slice(1)]);
  assert.deepEqual(configured.codexArgs('repair', original), ['exec', '--model', 'gpt-6.1-terra', ...original.slice(1)]);
  assert.deepEqual(configured.codexArgs('audit', original), original);
});

test('Codex rechaza valores de configuración inseguros', t => {
  for (const value of ['bad model', 'high\n-c', 'x'.repeat(65)]) assert.throws(() => runner(t, { codexRoles: { implementation: { model: value } } }), /MISSION_CODEX_ROLE_INVALID/);
});
