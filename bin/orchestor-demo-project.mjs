#!/usr/bin/env node
// Explicit, opt-in: creates ONE disposable demo repository with a generic two-task
// Plan v2 (via B2 createPlan) and registers it for the B3 workspace. The plan is
// unapproved and nothing is executed. Usage: node bin/orchestor-demo-project.mjs [id]
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createPlan } from '../src/executor.mjs';
import { PROJECT_ID, REGISTRY_SCHEMA } from '../server/engine-view.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const dataDir = resolve(process.env.ORCHESTOR_DATA_DIR ?? join(root, '.data'));
const id = process.argv[2] ?? 'demo-desechable';
if (!PROJECT_ID.test(id)) throw new Error('ORCH_M05B3_PROJECT_ID');
const base = join(dataDir, 'disposable', id);
if (existsSync(base)) throw new Error(`ORCH_M05B3_PROJECT_EXISTS ${base}`);
const repo = join(base, 'repo');
mkdirSync(repo, { recursive: true, mode: 0o700 });
const git = args => execFileSync('git', ['-C', repo, ...args], { stdio: ['ignore', 'pipe', 'pipe'] });
execFileSync('git', ['init', '-q', repo]); git(['config', 'user.email', 'orchestor-demo@example.invalid']); git(['config', 'user.name', 'ORCHESTOR demo']);
writeFileSync(join(repo, 'README.md'), '# Repositorio desechable de demostración ORCHESTOR B3\n');
writeFileSync(join(repo, '.orchestor-disposable'), 'orchestor-disposable-v1\n');
git(['add', 'README.md', '.orchestor-disposable']); git(['commit', '-qm', 'disposable fixture']);
const budget = { timeout_ms: 600_000, context_bytes: 65_536, output_bytes: 65_536 };
const task = (taskId, owner, scope, deps, provider, model) => ({ id: taskId, owner, write_scope: scope, depends_on: deps, acceptance_criteria: ['La tarea declara su criterio de aceptación verificable.'], provider: { name: provider, model, budget }, verification_commands: [['git', 'status', '--porcelain']] });
const plan = {
  schema: 'orchestor.plan/v2', objective: 'Demostración desechable: validar el recorrido B3 de Mission Control sin ejecutar proveedores.', disposable_only: true,
  tasks: [
    task('contrato-api', 'claude-code', ['contracts-demo/**'], [], 'claude', 'claude-sonnet-unset'),
    task('modulo-servidor', 'codex-cli', ['src/server/**'], ['contrato-api'], 'codex', 'codex-unset'),
    task('modulo-cliente', 'claude-code', ['src/client/**'], ['contrato-api'], 'claude', 'claude-sonnet-unset'),
  ],
};
const planFile = join(base, 'plan.json'); writeFileSync(planFile, JSON.stringify(plan, null, 2));
const stateFile = join(base, 'state', 'engine.db');
const created = createPlan({ file: planFile, stateFile, repo, disposableRoot: base, worktreeRoot: join(base, 'worktrees') });
const registryFile = join(dataDir, 'projects.json');
const registry = existsSync(registryFile) ? JSON.parse(readFileSync(registryFile, 'utf8')) : { schema: REGISTRY_SCHEMA, projects: [] };
registry.projects.push({ id, label: `Demo desechable (${id})`, state_file: stateFile, disposable: true });
writeFileSync(registryFile, `${JSON.stringify(registry, null, 2)}\n`, { mode: 0o600 });
process.stdout.write(`${JSON.stringify({ registered: id, state_file: stateFile, plan_hash: created.plan_hash, base_sha: created.base_sha, approved: false, provider_invocations: 0 }, null, 2)}\n`);
