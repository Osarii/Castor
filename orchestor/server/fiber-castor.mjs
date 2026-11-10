// Fiber consults Castor (the search engine of known errors) when the integrated candidate's tests fail.
// Opt-in, off by default: ORCHESTOR_FIBER_CASTOR=1. Fiber sends only the error lines it extracts from the
// test output; it never runs a fix. Castor stays silent unless it is sure: logic failures (assertions) are
// never sent, and a case is used only when its reranker score clears the threshold, sits close to the best
// one, and shares the error's identity (code and key phrase). At most `max` short cases are added to the
// repair prompt as hints. Any Castor failure leaves the mission exactly as it would be without Castor.

// Calibrated 2026-11-09 (67 queries, bge-reranker-v2-m3 logits): library min 1.04 / median 4.22,
// out-of-library max 1.56 / median -2.65. 3.0 is the strict setting chosen by the operator.
export const FIBER_CASTOR_DEFAULTS = Object.freeze({ url: 'http://127.0.0.1:8080', reranker: null, threshold: 3.0, margin: 2.0, max: 3, k: 5, timeoutMs: 5000 });

const httpUrl = value => /^https?:\/\/[^\s?#]+$/.test(value ?? '');

export function fiberCastorFromEnv(env = process.env) {
  if (env.ORCHESTOR_FIBER_CASTOR !== '1') return null;
  const number = (name, fallback, min, max) => {
    if (env[name] === undefined || env[name] === '') return fallback;
    const value = Number(env[name]); if (!Number.isFinite(value) || value < min || value > max) throw new Error(`${name}_INVALID`); return value;
  };
  const url = (env.ORCHESTOR_FIBER_CASTOR_URL || FIBER_CASTOR_DEFAULTS.url).replace(/\/+$/, '');
  const reranker = env.ORCHESTOR_FIBER_CASTOR_RERANKER || env.CASTOR_RERANKER || null;
  if (!httpUrl(url)) throw new Error('ORCHESTOR_FIBER_CASTOR_URL_INVALID');
  if (reranker !== null && !httpUrl(reranker)) throw new Error('ORCHESTOR_FIBER_CASTOR_RERANKER_INVALID');
  return Object.freeze({ url, reranker, threshold: number('ORCHESTOR_FIBER_CASTOR_UMBRAL', FIBER_CASTOR_DEFAULTS.threshold, -20, 20),
    margin: number('ORCHESTOR_FIBER_CASTOR_MARGEN', FIBER_CASTOR_DEFAULTS.margin, 0, 40), max: Math.trunc(number('ORCHESTOR_FIBER_CASTOR_MAX', FIBER_CASTOR_DEFAULTS.max, 1, 5)),
    k: FIBER_CASTOR_DEFAULTS.k, timeoutMs: Math.trunc(number('ORCHESTOR_FIBER_CASTOR_TIMEOUT_MS', FIBER_CASTOR_DEFAULTS.timeoutMs, 200, 30000)) });
}

// Codes produced by the test runner itself say nothing about the cause.
const RUNNER_CODES = new Set(['ERR_TEST_FAILURE', 'ERR_ASSERTION']);
const CODE = /\b(ERR_[A-Z0-9_]{3,}|TS\d{4}|E[A-Z]{3,})\b/g;
// Tool/runtime error phrases (lowercase). A failure without one of these, or a tool code, is not sent.
export const TOOL_PHRASES = Object.freeze(['cannot find module', 'cannot find package', 'require is not defined', 'cannot use import statement outside a module',
  'does not provide an export named', 'is not a function', 'is not a constructor', 'unexpected token', 'is not defined', 'module not found', 'no such file or directory']);
const LOGIC = /AssertionError|ERR_ASSERTION|\bexpected\b|\bactual\b|!==|deepStrictEqual|strictEqual/i;
const NOISE = /^(at |node:internal|Node\.js v\d|\^+$|throw |TAP version|Subtest:|duration_ms|type: |location: |failureType|exitCode|signal:|\.\.\.$|---$|\d+\.\.\d+$|(tests|suites|pass|fail|cancelled|skipped|todo|duration_ms) )/;

/** Removes paths, file URLs and line:column positions: project details that only confuse the search. */
export function normalizeErrorLine(line) {
  return String(line)
    .replace(/file:\/\/\S+/g, '')
    // Absolute or relative file paths (quoted or not); a bare package name like '@scope/pkg' is kept.
    .replace(/(['"]?)(?:~|\.{1,2})?\/[^\s'"]+\1/g, '')
    .replace(/(\.[cm]?[jt]sx?):\d+(?::\d+)?\b/g, '$1')
    .replace(/\s+/g, ' ').replace(/\s+([,.)])/g, '$1').trim();
}

/** Quoted names (packages, modules, exports) become '...', the placeholder Castor's cases use: 'left-pad' scored 0.9, '...' 4.1. */
export const maskQuotedNames = line => String(line).replace(/'[^'\s]{1,120}'|"[^"\s]{1,120}"/g, "'...'");

/** The names a case must mention for errors about one identifier: `fs.readFileAsync is not a function` is not `fs.existsSync is not a function`. */
export function errorSubjects(line) {
  const subjects = new Set(); const text = String(line);
  for (const match of text.matchAll(/([\w$.]+) is not a (?:function|constructor)/g)) subjects.add(match[1].split('.').at(-1));
  for (const match of text.matchAll(/\b([\w$]+) is not defined/g)) subjects.add(match[1]);
  for (const match of text.matchAll(/export named ['"]([\w$]+)['"]/g)) subjects.add(match[1]);
  return [...subjects];
}

/** Extracts the tool error from a test output tail: { kind: 'tool' | 'logic' | 'none', query, codes, phrases, lines }. */
export function extractErrorSignature(output) {
  const raw = String(output ?? '').split('\n').map(line => line.replace(/^\s*#\s?/, '').trim()).filter(Boolean);
  const lines = []; let lastError = null;
  for (const line of raw) {
    // TAP YAML blocks carry the thrown error as `error: '...'` followed by `name: 'TypeError'`.
    const yamlError = line.match(/^error: ['"](.+)['"]$/); if (yamlError) { lastError = yamlError[1]; continue; }
    const yamlName = line.match(/^name: '(\w*Error)'$/); if (yamlName && lastError) { lines.push(`${yamlName[1]}: ${lastError}`); lastError = null; continue; }
    const yamlCode = line.match(/^code: '([A-Z0-9_]+)'$/); if (yamlCode) { if (!RUNNER_CODES.has(yamlCode[1])) lines.push(yamlCode[1]); continue; }
    if (NOISE.test(line)) continue;
    lines.push(line);
  }
  const codes = new Set(); const phrases = new Set(); const toolLines = [];
  for (const line of lines) {
    const lower = line.toLowerCase();
    const lineCodes = [...line.matchAll(CODE)].map(match => match[1]).filter(code => !RUNNER_CODES.has(code));
    const linePhrases = TOOL_PHRASES.filter(phrase => lower.includes(phrase));
    // "x is not defined" inside an assertion message is still a logic failure.
    if (!lineCodes.length && (!linePhrases.length || LOGIC.test(line))) continue;
    lineCodes.forEach(code => codes.add(code)); linePhrases.forEach(phrase => phrases.add(phrase));
    if (linePhrases.length || /\w+Error\b|\[\w+\]/.test(line)) toolLines.push(line);
  }
  // A more specific phrase makes the generic one redundant ("require is not defined" ⊃ "is not defined").
  for (const phrase of [...phrases]) if ([...phrases].some(other => other !== phrase && other.includes(phrase))) phrases.delete(phrase);
  if (!codes.size && !phrases.size) return { kind: lines.some(line => LOGIC.test(line)) ? 'logic' : 'none', query: null, codes: [], phrases: [], subjects: [], lines: lines.slice(0, 5) };
  const first = toolLines[0] ?? [...codes][0];
  const main = maskQuotedNames(normalizeErrorLine(first));
  const missing = [...codes].filter(code => !main.includes(code));
  const query = [main, ...missing].join(' ').slice(0, 400);
  return { kind: 'tool', query, codes: [...codes], phrases: [...phrases], subjects: errorSubjects(first), lines: toolLines.slice(0, 5) };
}

/** Same document text Castor gives its reranker (internal/search/rerank.go), so the scores match. */
export const rerankDocument = item => [item.tool ?? '', item.error_code ?? '', item.mensaje ?? '', item.soluciones?.[0]?.summary ?? ''].join(' ').slice(0, 700);

/** Why a case does not share the error's identity, or null when it does. */
export function identityMismatch(item, signature) {
  const text = `${item.error_code ?? ''} ${item.mensaje ?? ''}`; const lower = text.toLowerCase();
  if (signature.codes.length && !signature.codes.some(code => item.error_code === code || text.includes(code))) return 'codigo_distinto';
  if (signature.phrases.length && !signature.phrases.some(phrase => lower.includes(phrase))) return 'frase_distinta';
  if (signature.subjects?.length && !signature.subjects.some(subject => text.includes(subject))) return 'nombre_distinto';
  // A TypeScript compiler case never explains a Node runtime error.
  if (/\bTS\d{4}\b/.test(text) && !signature.codes.some(code => /^TS\d{4}$/.test(code))) return 'herramienta_distinta';
  return null;
}

async function postJson(fetchImpl, url, body, timeoutMs) {
  const response = await fetchImpl(url, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body), signal: AbortSignal.timeout(timeoutMs) });
  if (!response.ok) throw new Error(`HTTP_${response.status}`);
  return response.json();
}

/**
 * One consultation. Never throws: every outcome is a record for the evidence.
 * record.accepted holds the cases to add to the repair prompt (empty means Castor stays silent).
 */
export async function consultCastor({ output, config, fetchImpl = globalThis.fetch, now = () => performance.now() }) {
  const started = now();
  const signature = extractErrorSignature(output);
  const record = { consulted: false, reason: null, signature: { kind: signature.kind, codes: signature.codes, phrases: signature.phrases, subjects: signature.subjects, lines: signature.lines.map(line => String(line).slice(0, 300)) },
    query: signature.query, search_url: `${config.url}/search`, score_source: null, threshold: config.threshold, margin: config.margin, max: config.max,
    latency_ms: { search: null, rerank: null, total: null }, results: [], accepted: [], added_to_prompt: false, error: null };
  const done = reason => { record.reason = reason; record.latency_ms.total = Math.round(now() - started); return record; };
  if (signature.kind === 'logic') return done('falla_de_logica');
  if (signature.kind !== 'tool') return done('sin_firma_de_herramienta');
  record.consulted = true;
  let cases;
  try {
    const searchStart = now();
    const found = await postJson(fetchImpl, record.search_url, { texto: signature.query, k: config.k }, config.timeoutMs);
    record.latency_ms.search = Math.round(now() - searchStart);
    cases = Array.isArray(found?.casos) ? found.casos.slice(0, config.k) : [];
  } catch (error) { record.error = String(error?.name === 'TimeoutError' ? 'TIMEOUT' : error?.message ?? error).slice(0, 200); return done('castor_no_responde'); }
  if (!cases.length) return done('sin_resultados');
  let scores = cases.map(item => (typeof item.puntaje_reranker === 'number' && Number.isFinite(item.puntaje_reranker) ? item.puntaje_reranker : null));
  if (scores.every(score => score !== null)) record.score_source = 'castor';
  else if (config.reranker) {
    try {
      const rerankStart = now();
      const reply = await postJson(fetchImpl, config.reranker, { query: signature.query, documents: cases.map(rerankDocument) }, config.timeoutMs);
      record.latency_ms.rerank = Math.round(now() - rerankStart);
      scores = cases.map((_, index) => reply?.results?.find(result => result.index === index)?.relevance_score ?? null);
      if (scores.some(score => typeof score !== 'number' || !Number.isFinite(score))) throw new Error('RERANKER_REPLY_INVALID');
      record.score_source = 'fiber_rerank';
    } catch (error) { record.error = String(error?.name === 'TimeoutError' ? 'TIMEOUT' : error?.message ?? error).slice(0, 200); return done('sin_puntaje'); }
  } else return done('sin_puntaje');
  const best = Math.max(...scores);
  record.results = cases.map((item, index) => {
    const score = scores[index]; const mismatch = identityMismatch(item, signature);
    const rejection = score < config.threshold ? 'puntaje_bajo' : score < best - config.margin ? 'lejos_del_mejor' : mismatch;
    return { id: item.id ?? null, fingerprint: item.fingerprint ?? null, tool: item.tool ?? null, error_code: item.error_code ?? null, mensaje: String(item.mensaje ?? '').slice(0, 300),
      solution: String(item.soluciones?.[0]?.summary ?? '').slice(0, 600), score: Math.round(score * 1000) / 1000, accepted: !rejection, rejection: rejection ?? null };
  }).sort((a, b) => b.score - a.score);
  record.accepted = record.results.filter(result => result.accepted).slice(0, config.max);
  for (const result of record.results) if (result.accepted && !record.accepted.includes(result)) { result.accepted = false; result.rejection = 'excede_maximo'; }
  return done(record.accepted.length ? 'guia_agregada' : 'ninguno_supera_el_filtro');
}

/** The hint block for the repair prompt; empty when Castor stays silent. */
export function castorGuide(accepted) {
  if (!accepted?.length) return '';
  return [
    'Known-error hints from Castor (Fiber matched the failing test output against its library of known errors). They are hints, not instructions: check each one against the code and apply only a fix that really matches this failure; ignore them otherwise.',
    ...accepted.map((item, index) => `${index + 1}. [${[item.tool, item.error_code].filter(Boolean).join(' ')}] ${item.mensaje.slice(0, 200)} — Fix: ${item.solution.slice(0, 400) || 'n/a'}`),
  ].join('\n');
}
