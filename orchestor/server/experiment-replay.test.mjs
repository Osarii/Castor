import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { applyMutation, experimentFromEnv, parseMutation } from './experiment-replay.mjs';

const MUTATIONS = join(dirname(fileURLToPath(import.meta.url)), '..', 'experiments', 'mutaciones-006');

test('experiments are off by default and need both a 40-hex commit and an absolute mutation file', t => {
  assert.equal(experimentFromEnv({}), null);
  assert.throws(() => experimentFromEnv({ ORCHESTOR_EXPERIMENT_REPLAY: 'abc' }), /REPLAY_INVALID/);
  assert.throws(() => experimentFromEnv({ ORCHESTOR_EXPERIMENT_REPLAY: 'a'.repeat(40), ORCHESTOR_EXPERIMENT_MUTATION: 'relative.json' }), /MUTATION_INVALID/);
  const dir = mkdtempSync(join(tmpdir(), 'mutation-')); t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = join(dir, 'm.json'); writeFileSync(file, readFileSync(join(MUTATIONS, 'dependencia-faltante.json')));
  const cfg = experimentFromEnv({ ORCHESTOR_EXPERIMENT_REPLAY: 'a'.repeat(40), ORCHESTOR_EXPERIMENT_MUTATION: file });
  assert.equal(cfg.mutation.name, 'dependencia-faltante'); assert.match(cfg.mutationSha256, /^[0-9a-f]{64}$/);
});

test('mutations are closed and apply exactly once', () => {
  assert.throws(() => parseMutation({ name: 'x', file: '../etc/passwd', kind: 'prepend', text: 'a', expect: 'no_consult' }), /file/);
  assert.throws(() => parseMutation({ name: 'x', file: 'src/a.js', kind: 'delete', expect: 'no_consult' }), /kind/);
  assert.throws(() => parseMutation({ name: 'x', file: 'src/a.js', kind: 'prepend', text: 'a', expect: 'maybe' }), /expect/);
  assert.throws(() => parseMutation({ name: 'x', file: 'src/a.js', kind: 'prepend', text: 'a', expect: 'no_consult', extra: 1 }), /extra/);
  const replace = parseMutation({ name: 'x', file: 'src/a.js', kind: 'replace', from: 'a + b', to: 'a - b', expect: 'no_consult' });
  assert.equal(applyMutation(replace, 'return a + b;'), 'return a - b;');
  assert.throws(() => applyMutation(replace, 'a + b; a + b'), /NOT_APPLICABLE/);
  assert.throws(() => applyMutation(replace, 'nothing'), /NOT_APPLICABLE/);
  assert.equal(applyMutation(parseMutation({ name: 'y', file: 'src/a.js', kind: 'prepend', text: 'x;\n', expect: 'castor_guide' }), 'y;'), 'x;\ny;');
});

test('the five mission-006 mutations are valid: three tool errors Castor knows or not, one logic control', () => {
  const all = readdirSync(MUTATIONS).filter(name => name.endsWith('.json')).map(name => parseMutation(JSON.parse(readFileSync(join(MUTATIONS, name), 'utf8'))));
  assert.deepEqual(all.map(m => [m.name, m.expect]).sort(), [['api-node-inexistente', 'castor_silent'], ['dependencia-faltante', 'castor_guide'], ['export-inexistente', 'castor_silent'], ['logica-exit', 'no_consult'], ['require-en-esm', 'castor_guide']]);
});
