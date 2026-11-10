import test from 'node:test';
import assert from 'node:assert/strict';
import { castorGuide, consultCastor, extractErrorSignature, fiberCastorFromEnv, identityMismatch, maskQuotedNames, normalizeErrorLine, FIBER_CASTOR_DEFAULTS } from './fiber-castor.mjs';

// Real `node --test` (TAP) tails, trimmed, for the three tool mutations and the logic control.
export const OUTPUTS = {
  missingPackage: `TAP version 13
# node:internal/modules/package_json_reader:314
#   throw new ERR_MODULE_NOT_FOUND(packageName, fileURLToPath(base), null);
#         ^
# Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'left-pad' imported from /repo/wt/src/sum.js
#     at Object.getPackageJSONURL (node:internal/modules/package_json_reader:314:9) {
#   code: 'ERR_MODULE_NOT_FOUND'
# }
# Node.js v22.23.2
# Subtest: tests/sum.test.js
not ok 1 - tests/sum.test.js
  ---
  failureType: 'testCodeFailure'
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...
# tests 1
# fail 1`,
  requireInEsm: `TAP version 13
# file:///repo/wt/src/sum.js:1
# const fs=require('fs'); export const sum=(a,b)=>a+b;
#          ^
# ReferenceError: require is not defined in ES module scope, you can use import instead
# This file is being treated as an ES module because it has a '.js' file extension and '/repo/wt/package.json' contains "type": "module".
#     at file:///repo/wt/src/sum.js:1:10
not ok 1 - tests/sum.test.js
  ---
  error: 'test failed'
  code: 'ERR_TEST_FAILURE'
  ...`,
  missingApi: `TAP version 13
# Subtest: sum
not ok 1 - sum
  ---
  failureType: 'testCodeFailure'
  error: 'fs.readFileAsync is not a function'
  code: 'ERR_TEST_FAILURE'
  name: 'TypeError'
  stack: |-
    sum (file:///repo/wt/src/sum.js:1:60)
  ...`,
  logic: `TAP version 13
# Subtest: sum
not ok 1 - sum
  ---
  failureType: 'testCodeFailure'
  error: |-
    Expected values to be strictly equal:

    4 !== 3

  code: 'ERR_ASSERTION'
  name: 'AssertionError'
  expected: 3
  actual: 4
  operator: 'strictEqual'
  ...
# tests 1
# fail 1`,
};

const CONFIG = { ...FIBER_CASTOR_DEFAULTS, url: 'http://castor.test', reranker: 'http://castor.test/v1/rerank' };
const AXIOS = { id: 1131, fingerprint: 'fp-axios', tool: 'node', error_code: 'ERR_MODULE_NOT_FOUND', mensaje: "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios'", soluciones: [{ summary: 'Install the package with npm install or add it to dependencies.' }] };
const DIRECTORY = { id: 1337, fingerprint: 'fp-dir', tool: 'nodejs', error_code: 'ERR_MODULE_NOT_FOUND', mensaje: 'Cannot find module imported from file: directory import not supported', soluciones: [{ summary: 'Import the file, not the directory.' }] };
const LODASH_TYPES = { id: 7, fingerprint: 'fp-ts', tool: 'typescript', error_code: 'TS2307', mensaje: "Cannot find module 'lodash-es' or its corresponding type declarations", soluciones: [{ summary: 'Install @types.' }] };

/** A fake Castor: /search returns `cases`; /v1/rerank returns `scores` in order. Records every call. */
function fakeFetch({ cases = [], scores = [], fail = null } = {}) {
  const calls = [];
  const impl = async (url, init) => {
    const body = JSON.parse(init.body); calls.push({ url, body });
    if (fail === url || fail === 'all') throw new TypeError('fetch failed');
    if (url.endsWith('/search')) return { ok: true, json: async () => ({ casos: cases }) };
    if (url.endsWith('/v1/rerank')) return { ok: true, json: async () => ({ results: body.documents.map((_, index) => ({ index, relevance_score: scores[index] })) }) };
    return { ok: false, status: 404, json: async () => ({}) };
  };
  return { impl, calls };
}

test('off by default; the opt-in reads URL, reranker and limits and refuses invalid values', () => {
  assert.equal(fiberCastorFromEnv({}), null);
  assert.equal(fiberCastorFromEnv({ ORCHESTOR_FIBER_CASTOR: '0' }), null);
  const cfg = fiberCastorFromEnv({ ORCHESTOR_FIBER_CASTOR: '1', CASTOR_RERANKER: 'http://192.168.1.145:11435/v1/rerank' });
  assert.deepEqual({ url: cfg.url, reranker: cfg.reranker, threshold: cfg.threshold, margin: cfg.margin, max: cfg.max }, { url: 'http://127.0.0.1:8080', reranker: 'http://192.168.1.145:11435/v1/rerank', threshold: 3, margin: 2, max: 3 });
  assert.equal(fiberCastorFromEnv({ ORCHESTOR_FIBER_CASTOR: '1', ORCHESTOR_FIBER_CASTOR_UMBRAL: '2.5' }).threshold, 2.5);
  assert.throws(() => fiberCastorFromEnv({ ORCHESTOR_FIBER_CASTOR: '1', ORCHESTOR_FIBER_CASTOR_URL: 'file:///etc' }), /URL_INVALID/);
  assert.throws(() => fiberCastorFromEnv({ ORCHESTOR_FIBER_CASTOR: '1', ORCHESTOR_FIBER_CASTOR_MAX: '9' }), /MAX_INVALID/);
});

test('Fiber extracts only the tool error: code, phrase and a query without project paths or names', () => {
  const missing = extractErrorSignature(OUTPUTS.missingPackage);
  assert.equal(missing.kind, 'tool'); assert.deepEqual(missing.codes, ['ERR_MODULE_NOT_FOUND']); assert.deepEqual(missing.phrases, ['cannot find package']);
  assert.equal(missing.query, "Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from");
  assert.doesNotMatch(missing.query, /\/repo|left-pad|ERR_TEST_FAILURE/);
  const esm = extractErrorSignature(OUTPUTS.requireInEsm);
  assert.equal(esm.kind, 'tool'); assert.deepEqual(esm.phrases, ['require is not defined']); assert.deepEqual(esm.subjects, ['require']);
  assert.match(esm.query, /^ReferenceError: require is not defined in ES module scope/);
  const api = extractErrorSignature(OUTPUTS.missingApi);
  assert.equal(api.query, 'TypeError: fs.readFileAsync is not a function'); assert.deepEqual(api.subjects, ['readFileAsync']);
  assert.equal(normalizeErrorLine('at file:///a/b.js:1:2 in /x/y/z.mjs:3:4 ok'), 'at in ok');
  assert.equal(maskQuotedNames(`Cannot find package 'zod' and "x"`), `Cannot find package '...' and '...'`);
});

test('logic failures are never sent to Castor: no request is made', async () => {
  const signature = extractErrorSignature(OUTPUTS.logic);
  assert.equal(signature.kind, 'logic'); assert.equal(signature.query, null);
  for (const output of [OUTPUTS.logic, 'AssertionError [ERR_ASSERTION]: Expected values to be strictly equal: 3 !== 2', 'expected 3, got 2', "AssertionError: expected 'x is not defined' to equal 'ok'"]) {
    const fetch = fakeFetch({ cases: [AXIOS], scores: [9] });
    const record = await consultCastor({ output, config: CONFIG, fetchImpl: fetch.impl });
    assert.equal(record.consulted, false, output); assert.equal(fetch.calls.length, 0); assert.deepEqual(record.accepted, []);
    assert.ok(['falla_de_logica', 'sin_firma_de_herramienta'].includes(record.reason), record.reason);
  }
});

test('a case is accepted only above the threshold, close to the best one and with the same identity', async () => {
  const fetch = fakeFetch({ cases: [DIRECTORY, AXIOS, LODASH_TYPES], scores: [3.99, 4.11, 3.5] });
  const record = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fetch.impl });
  assert.equal(record.reason, 'guia_agregada'); assert.equal(record.score_source, 'fiber_rerank');
  assert.deepEqual(record.accepted.map(item => item.fingerprint), ['fp-axios']);
  assert.deepEqual(Object.fromEntries(record.results.map(item => [item.fingerprint, item.rejection])), { 'fp-axios': null, 'fp-dir': 'frase_distinta', 'fp-ts': 'codigo_distinto' });
  assert.deepEqual(fetch.calls.map(call => call.url), ['http://castor.test/search', 'http://castor.test/v1/rerank']);
  assert.equal(fetch.calls[0].body.texto, record.query); assert.equal(fetch.calls[1].body.documents[1], "node ERR_MODULE_NOT_FOUND Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios' Install the package with npm install or add it to dependencies.");
  for (const key of ['search', 'rerank', 'total']) assert.equal(typeof record.latency_ms[key], 'number');

  const low = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fakeFetch({ cases: [AXIOS], scores: [2.9] }).impl });
  assert.equal(low.reason, 'ninguno_supera_el_filtro'); assert.equal(low.results[0].rejection, 'puntaje_bajo'); assert.deepEqual(low.accepted, []);
  const far = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fakeFetch({ cases: [AXIOS, { ...AXIOS, fingerprint: 'fp-2' }], scores: [7.5, 3.2] }).impl });
  assert.deepEqual(far.results.map(item => item.rejection), [null, 'lejos_del_mejor']);
  const name = await consultCastor({ output: OUTPUTS.missingApi, config: CONFIG, fetchImpl: fakeFetch({ cases: [{ fingerprint: 'fp-exists', tool: 'node', mensaje: 'TypeError: fs.existsSync is not a function' }], scores: [6] }).impl });
  assert.equal(name.results[0].rejection, 'nombre_distinto'); assert.deepEqual(name.accepted, []);
  assert.equal(identityMismatch(LODASH_TYPES, { codes: [], phrases: ['cannot find module'], subjects: [] }), 'herramienta_distinta');
});

test('at most `max` cases, and a score Castor already returns is used without calling the reranker', async () => {
  const many = [1, 2, 3, 4, 5].map(n => ({ ...AXIOS, fingerprint: `fp-${n}`, puntaje_reranker: 5 - n / 10 }));
  const fetch = fakeFetch({ cases: many });
  const record = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fetch.impl });
  assert.equal(record.score_source, 'castor'); assert.equal(fetch.calls.length, 1);
  assert.deepEqual(record.accepted.map(item => item.fingerprint), ['fp-1', 'fp-2', 'fp-3']);
  assert.deepEqual(record.results.slice(3).map(item => item.rejection), ['excede_maximo', 'excede_maximo']);
  const guide = castorGuide(record.accepted);
  assert.match(guide, /^Known-error hints from Castor/); assert.match(guide, /hints, not instructions/); assert.equal(guide.split('\n').length, 4);
  assert.equal(castorGuide([]), '');
});

test('if Castor or the reranker does not answer, Fiber stays silent and records why', async () => {
  const down = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fakeFetch({ fail: 'all' }).impl });
  assert.equal(down.consulted, true); assert.equal(down.reason, 'castor_no_responde'); assert.match(down.error, /fetch failed/); assert.deepEqual(down.accepted, []);
  const noRerank = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fakeFetch({ cases: [AXIOS], fail: 'http://castor.test/v1/rerank' }).impl });
  assert.equal(noRerank.reason, 'sin_puntaje'); assert.deepEqual(noRerank.accepted, []);
  const noReranker = await consultCastor({ output: OUTPUTS.missingPackage, config: { ...CONFIG, reranker: null }, fetchImpl: fakeFetch({ cases: [AXIOS] }).impl });
  assert.equal(noReranker.reason, 'sin_puntaje');
  const empty = await consultCastor({ output: OUTPUTS.missingPackage, config: CONFIG, fetchImpl: fakeFetch({ cases: [] }).impl });
  assert.equal(empty.reason, 'sin_resultados');
  // AbortSignal.timeout does not keep the event loop alive; the API server does in production.
  const keepAlive = setTimeout(() => {}, 5000);
  const slow = await consultCastor({ output: OUTPUTS.missingPackage, config: { ...CONFIG, timeoutMs: 50 }, fetchImpl: (url, init) => new Promise((_, reject) => init.signal.addEventListener('abort', () => reject(init.signal.reason))) });
  clearTimeout(keepAlive);
  assert.equal(slow.reason, 'castor_no_responde'); assert.equal(slow.error, 'TIMEOUT');
});
