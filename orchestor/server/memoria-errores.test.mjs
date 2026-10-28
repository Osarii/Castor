import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { errorFingerprint, executionErrors, openErrorMemory, sanitizeMemoryText } from './memoria-errores.mjs';

test('FS6 and FS8a role=alert variants share one normalized fingerprint', () => {
  const first = executionErrors({ tests: { output: 'Found multiple elements with the role "alert".' } });
  const second = executionErrors({ tests: { output: "Found multiple elements with the role 'alert'." } });
  assert.equal(first.length, 1);
  assert.equal(second.length, 1);
  assert.equal(first[0].fingerprint, second[0].fingerprint);
  assert.deepEqual(first[0], second[0]);
});

test('memory sanitizes short fake tokens and absolute paths before storing examples', () => {
  const value = sanitizeMemoryText('token sk-test1234 at /Users/osariii/private/report.js', 1024);
  assert.doesNotMatch(value, /sk-test1234|\/Users\//);
  assert.match(value, /\[secret\]/);
  assert.match(value, /\[path\]/);
  const fingerprint = errorFingerprint({ tool: 'vitest', errorClass: 'assertion', message: 'Error at /Users/osariii/project/src/a.test.jsx:42 (abc1234) for "task alpha"' });
  assert.doesNotMatch(fingerprint.message_normalized, /\/Users\/|42|abc1234|task alpha/);
});

test('memory hides a solution after three failures and rejects tampered imports', () => {
  const root = mkdtempSync(join(tmpdir(), 'castor-error-memory-'));
  const memory = openErrorMemory(root);
  try {
    const error = errorFingerprint({ tool: 'vitest', errorClass: 'multiple-elements', message: 'Found multiple elements with the role "alert"' });
    memory.remember(error, 'failure example');
    const id = memory.save(error, 'Fix the accessible selector.', { runId: 'run-test' });
    memory.outcome(id, false); memory.outcome(id, false); memory.outcome(id, false);
    assert.deepEqual(memory.find(error), []);
    const exported = memory.exportarMemoria();
    const tampered = structuredClone(exported);
    tampered.errores[0].mensaje_normalizado = 'changed';
    assert.throws(() => memory.importarMemoria(tampered), { message: 'ERROR_MEMORY_IMPORT_HASH_INVALID' });
  } finally { memory.close(); rmSync(root, { recursive: true, force: true }); }
});

test('imported repair hints are accepted but start unconfirmed', () => {
  const roots = [mkdtempSync(join(tmpdir(), 'castor-memory-export-')), mkdtempSync(join(tmpdir(), 'castor-memory-import-'))];
  const source = openErrorMemory(roots[0]), target = openErrorMemory(roots[1]);
  try {
    const error = errorFingerprint({ tool: 'vitest', errorClass: 'assertion', message: 'Expected 1 to equal 2' });
    source.remember(error, 'assertion failed');
    source.save(error, 'Check the expected value.', { runId: 'run-export' });
    const exported = source.exportarMemoria();
    assert.deepEqual(target.importarMemoria(exported), { imported: 1 });
    assert.deepEqual(target.find(error).map(({ resumen_saneado, confirmada, origen }) => ({ resumen_saneado, confirmada, origen })), [
      { resumen_saneado: 'Check the expected value.', confirmada: 0, origen: 'importada' },
    ]);
  } finally {
    source.close(); target.close();
    for (const root of roots) rmSync(root, { recursive: true, force: true });
  }
});
