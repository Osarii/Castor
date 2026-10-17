import test from 'node:test';
import assert from 'node:assert/strict';
import { cpSync, existsSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const source = resolve('.'); const sha = path => createHash('sha256').update(readFileSync(path)).digest('hex');
function disposableRoot(t) { const root = realpathSync(mkdtempSync(join(tmpdir(), 'orchestor-bootstrap-'))); for (const path of ['bin', 'src', 'infra/lima']) cpSync(join(source, path), join(root, path), { recursive: true }); t.after(() => rmSync(root, { recursive: true, force: true })); return root; }
function anchor(root) { const manifestPath = join(root, 'infra/lima/m1-c4-source-manifest.json'); const manifest = JSON.parse(readFileSync(manifestPath, 'utf8')); const value = { schema: 'orchestor.m1-c4-trust-anchor/v1', source_root: root, repository_root: '/director-pinned/repository', manifest_sha256: sha(manifestPath), bootstrap_sha256: sha(join(root, 'bin/m1-c4-one-shot-launcher.mjs')), files: manifest.files }; const path = join(root, 'director-test-anchor.json'); writeFileSync(path, JSON.stringify(value)); return path; }

test('M1-C.4 bootstrap refuses no anchor and never imports tampered source', t => {
  const root = disposableRoot(t); const bootstrap = join(root, 'bin/m1-c4-one-shot-launcher.mjs');
  const missing = spawnSync(process.execPath, [bootstrap, '--preflight'], { encoding: 'utf8' }); assert.match(missing.stderr, /TRUST_ANCHOR_REQUIRED/);
  const trustAnchor = anchor(root); const marker = join(root, 'import-ran'); const target = join(root, 'src/m1-c4-one-shot-launcher.mjs');
  writeFileSync(target, `import { writeFileSync as bootstrapSideEffect } from 'node:fs'; bootstrapSideEffect(${JSON.stringify(marker)}, 'ran');\n${readFileSync(target, 'utf8')}`);
  const result = spawnSync(process.execPath, [bootstrap, '--preflight', '--trust-anchor', trustAnchor], { encoding: 'utf8' });
  assert.match(result.stderr, /SOURCE_HASH_MISMATCH/); assert.equal(existsSync(marker), false);
});
