import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { instalar } from './instalar.mjs';

function project(t) {
  const root = mkdtempSync(join(tmpdir(), 'castor-module-install-'));
  mkdirSync(join(root, 'backend/src'), { recursive: true });
  mkdirSync(join(root, 'frontend/src/modulos'), { recursive: true });
  writeFileSync(join(root, 'backend/src/modulos.js'), '// registry');
  writeFileSync(join(root, 'frontend/src/modulos/index.js'), '// registry');
  t.after(() => rmSync(root, { recursive: true, force: true }));
  return root;
}

test('catalog installer copies dependency files once and records their content hashes', t => {
  const root = project(t);
  assert.deepEqual(instalar(root, ['tickets']).sort(), ['auth', 'tickets']);
  const registry = JSON.parse(readFileSync(join(root, 'castor.modulos.json'), 'utf8'));
  assert.deepEqual(registry.modulos.map(module => module.id), ['auth', 'tickets']);
  for (const module of registry.modulos) for (const [path, hash] of Object.entries(module.archivos)) {
    assert.match(hash, /^[a-f0-9]{64}$/);
    assert.ok(existsSync(join(root, path)));
  }
  assert.deepEqual(instalar(root, ['tickets']), []);
});

test('catalog installer detects a collision before copying any module file', t => {
  const root = project(t);
  const authPath = join(root, 'backend/src/modulos/auth/index.js');
  mkdirSync(join(root, 'backend/src/modulos/auth'), { recursive: true });
  writeFileSync(authPath, 'operator file');
  assert.throws(() => instalar(root, ['tickets']), /ya existe/);
  assert.equal(readFileSync(authPath, 'utf8'), 'operator file');
  assert.equal(existsSync(join(root, 'backend/src/modulos/tickets/index.js')), false);
  assert.equal(existsSync(join(root, 'castor.modulos.json')), false);
});
