#!/usr/bin/env node
// Verifica las mutaciones de experiments/mutaciones-<n>/ sin invocar ningún proveedor:
//   1. extrae los archivos del commit que ya pasó (git archive del repo del proyecto) a una carpeta temporal;
//   2. confirma que las pruebas pasan sin mutación;
//   3. aplica cada mutación, confirma que las pruebas fallan y mira qué haría Fiber (firma del error);
//   4. con --castor, consulta el buscador real y compara con lo esperado (castor_guide / castor_silent / no_consult).
//
//   node bin/mutaciones-check.mjs [--castor] [--json] [carpeta-de-mutaciones]
// Variables: ORCHESTOR_EXPERIMENT_REPO (repo del proyecto), ORCHESTOR_EXPERIMENT_REPLAY (commit),
//            ORCHESTOR_FIBER_CASTOR_URL / ORCHESTOR_FIBER_CASTOR_RERANKER (o CASTOR_RERANKER) para --castor.
import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { applyMutation, parseMutation } from '../server/experiment-replay.mjs';
import { FIBER_CASTOR_DEFAULTS, consultCastor, extractErrorSignature } from '../server/fiber-castor.mjs';

const here = dirname(dirname(fileURLToPath(import.meta.url)));
const args = process.argv.slice(2);
const withCastor = args.includes('--castor'); const asJson = args.includes('--json');
const folder = resolve(args.find(arg => !arg.startsWith('--')) ?? join(here, 'experiments', 'mutaciones-006'));
const repo = process.env.ORCHESTOR_EXPERIMENT_REPO ?? join(here, '.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo');
const commit = process.env.ORCHESTOR_EXPERIMENT_REPLAY ?? '7a4fe1b3bdc968f9ee61c372677f1b4026081483';
const castor = { ...FIBER_CASTOR_DEFAULTS, url: process.env.ORCHESTOR_FIBER_CASTOR_URL ?? FIBER_CASTOR_DEFAULTS.url, reranker: process.env.ORCHESTOR_FIBER_CASTOR_RERANKER ?? process.env.CASTOR_RERANKER ?? 'http://192.168.1.145:11435/v1/rerank' };

const work = mkdtempSync(join(tmpdir(), 'mutaciones-'));
const runTests = dir => { const out = spawnSync(process.execPath, ['--test'], { cwd: dir, encoding: 'utf8', timeout: 60_000 }); return { code: out.status, output: `${out.stdout}${out.stderr}` }; };
const extract = name => { const dir = join(work, name); execFileSync('mkdir', ['-p', dir]); execFileSync('sh', ['-c', 'git -C "$1" archive "$2" | tar -x -C "$3"', 'sh', repo, commit, dir]); return dir; };
const counts = output => (output.match(/^# (pass|fail) (\d+)$/gm) ?? []).join(', ');

const rows = [];
try {
  const base = extract('base'); const clean = runTests(base);
  if (clean.code !== 0) throw new Error(`el commit ${commit} no pasa sus pruebas sin mutación (${counts(clean.output)})`);
  rows.push({ name: '(sin mutación)', tests: `pasa (${counts(clean.output)})`, ok: true });
  for (const file of readdirSync(folder).filter(name => name.endsWith('.json')).sort()) {
    const mutation = parseMutation(JSON.parse(readFileSync(join(folder, file), 'utf8')));
    const dir = extract(mutation.name); const target = join(dir, mutation.file);
    writeFileSync(target, applyMutation(mutation, readFileSync(target, 'utf8')));
    const result = runTests(dir); const signature = extractErrorSignature(result.output.slice(-6000));
    const row = { name: mutation.name, file: mutation.file, expect: mutation.expect, tests: result.code === 0 ? 'PASA (no sirve)' : `fallan (${counts(result.output)})`, kind: signature.kind, query: signature.query, problems: [] };
    if (result.code === 0) row.problems.push('las pruebas pasan: la mutación no fuerza la reparación');
    if (mutation.error && !result.output.includes(mutation.error)) row.problems.push(`el error esperado no aparece: ${mutation.error}`);
    const consults = signature.kind === 'tool';
    if ((mutation.expect === 'no_consult') === consults) row.problems.push(consults ? 'Fiber consultaría a Castor en un error de lógica' : 'Fiber no consultaría a Castor');
    if (withCastor && consults) {
      const record = await consultCastor({ output: result.output.slice(-6000), config: castor });
      row.castor = { reason: record.reason, latency_ms: record.latency_ms.total, accepted: record.accepted.map(item => `${item.score} ${item.mensaje.slice(0, 60)}`), best: record.results[0] ? `${record.results[0].score} ${record.results[0].rejection ?? 'ok'}` : null };
      const guided = record.accepted.length > 0;
      if (mutation.expect === 'castor_guide' && !guided) row.problems.push(`Castor no dio guía (${record.reason})`);
      if (mutation.expect === 'castor_silent' && guided) row.problems.push('Castor dio guía donde se esperaba silencio');
    }
    row.ok = row.problems.length === 0; rows.push(row);
  }
} finally { rmSync(work, { recursive: true, force: true }); }

if (asJson) console.log(JSON.stringify({ repo, commit, castor: withCastor ? castor.url : null, rows }, null, 2));
else {
  console.log(`Commit ${commit.slice(0, 7)} de ${repo}${withCastor ? ` · Castor ${castor.url}` : ''}`);
  for (const row of rows) {
    console.log(`${row.ok ? '✔' : '✘'} ${row.name}${row.expect ? ` [${row.expect}]` : ''}: pruebas ${row.tests}${row.kind ? `; Fiber: ${row.kind}` : ''}`);
    if (row.query) console.log(`    consulta: ${row.query}`);
    if (row.castor) console.log(`    Castor: ${row.castor.reason} (${row.castor.latency_ms} ms)${row.castor.accepted.length ? `; guía: ${row.castor.accepted.join(' | ')}` : `; mejor: ${row.castor.best}`}`);
    for (const problem of row.problems ?? []) console.log(`    ✘ ${problem}`);
  }
}
process.exit(rows.every(row => row.ok) ? 0 : 1);
