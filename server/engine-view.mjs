// Read and act on B2 engine state exclusively through the existing modules.
// Projects come from an operator-managed registry file; HTTP callers can only
// name a registered project id, never a filesystem path.
import { existsSync, readFileSync, statSync, realpathSync, accessSync, constants } from 'node:fs';
import { basename, delimiter, isAbsolute, join } from 'node:path';
import { approve, inspect, next, verify } from '../src/executor.mjs';
import { StateStore } from '../src/state-store.mjs';
import { validateDag } from '../src/dag.mjs';
import { headSha } from '../src/git-worktrees.mjs';
import { verifyRuntimeIsolation } from '../src/isolation.mjs';
import { discoverProvider } from '../src/providers.mjs';

export const REGISTRY_SCHEMA = 'orchestor.workspace-projects/v1';
export const PROJECT_ID = /^[a-z0-9][a-z0-9-]{1,47}$/;
export const PROVIDERS = { claude: { label: 'Claude Code', command: 'claude' }, codex: { label: 'Codex CLI', command: 'codex' } };

/** Engine error codes are safe to show; anything else collapses to one code. */
export function engineCode(error) {
  const message = error?.message ?? '';
  return /^ORCH_M05B[123]_[A-Z_]+$/.test(message) ? message : 'ORCH_M05B3_UNEXPECTED';
}

export function readRegistry(dataDir) {
  const file = join(dataDir, 'projects.json');
  if (!existsSync(file)) return [];
  let parsed; try { parsed = JSON.parse(readFileSync(file, 'utf8')); } catch { throw new Error('ORCH_M05B3_REGISTRY_INVALID'); }
  if (!parsed || parsed.schema !== REGISTRY_SCHEMA || !Array.isArray(parsed.projects) || parsed.projects.length > 32) throw new Error('ORCH_M05B3_REGISTRY_INVALID');
  const seen = new Set();
  return parsed.projects.map(entry => {
    if (!entry || typeof entry.id !== 'string' || !PROJECT_ID.test(entry.id) || seen.has(entry.id) || typeof entry.label !== 'string' || !entry.label.trim() || entry.label.length > 80 || typeof entry.state_file !== 'string' || !isAbsolute(entry.state_file) || entry.disposable !== true) throw new Error('ORCH_M05B3_REGISTRY_INVALID');
    seen.add(entry.id);
    if (entry.preview_port !== undefined && (!Number.isInteger(entry.preview_port) || entry.preview_port < 1024 || entry.preview_port > 65535)) throw new Error('ORCH_M05B3_REGISTRY_INVALID');
    return { id: entry.id, label: entry.label.trim(), state_file: entry.state_file, disposable: true, preview_port: entry.preview_port ?? null };
  });
}

export function findProject(dataDir, id) {
  if (typeof id !== 'string' || !PROJECT_ID.test(id)) return null;
  return readRegistry(dataDir).find(entry => entry.id === id) ?? null;
}

function receiptSummary(receipt) {
  const p = receipt.payload ?? {};
  return { kind: receipt.kind, at: receipt.at, hash: receipt.hash, task_id: p.task_id ?? null, attempt_id: p.attempt_id ?? null, plan_hash: p.plan_hash ?? p.plan_sha ?? null, base_sha: p.base_sha ?? null, commit_sha: p.commit_sha ?? null };
}

/** Full read-only view of one registered project, derived from B2. */
export function projectView(entry) {
  const base = { id: entry.id, label: entry.label, disposable: true, preview_port: entry.preview_port };
  let state;
  try { state = inspect(entry.state_file); } catch (error) { return { ...base, status: 'UNAVAILABLE', reason: engineCode(error) }; }
  let integrity = 'VERIFIED'; let receipts = [];
  const store = new StateStore(entry.state_file, { readOnly: true });
  try { try { store.verifyIntegrity(); } catch (error) { integrity = engineCode(error); } receipts = store.receipts().map(receiptSummary); } finally { store.close(); }
  let waves = null; let dagError = null;
  try { waves = validateDag(state.plan); } catch (error) { dagError = engineCode(error); }
  let repoHead = null; try { repoHead = headSha(state.repo); } catch {}
  const attempts = Object.fromEntries(Object.entries(state.attempts).map(([taskId, a]) => [taskId, { attempt_id: a.attempt_id, status: a.status, audit_status: a.audit?.status ?? null, approved: Boolean(a.approval) }]));
  return {
    ...base, status: 'AVAILABLE', integrity,
    repo: { name: basename(state.repo), path: state.repo, head: repoHead },
    plan: { schema: state.plan.schema, objective: state.plan.objective, tasks: state.plan.tasks.map(t => ({ id: t.id, owner: t.owner, depends_on: t.depends_on, write_scope: t.write_scope, acceptance_criteria: t.acceptance_criteria, provider: { name: t.provider.name, model: t.provider.model } })) },
    plan_hash: state.plan_hash, base_sha: state.base_sha, current_sha: state.current_sha,
    head_matches: repoHead === state.current_sha,
    approved_at: state.approved_at, revision: state.revision,
    tasks: Object.fromEntries(Object.entries(state.tasks).map(([id, t]) => [id, { status: t.status, branch: t.branch, worktree: t.worktree_path ? basename(t.worktree_path) : null }])),
    attempts, waves, dag_error: dagError, receipts,
  };
}

export function projectSummary(entry) {
  const view = projectView(entry);
  return view.status === 'AVAILABLE'
    ? { id: view.id, label: view.label, status: view.status, approved: Boolean(view.approved_at), task_count: view.plan.tasks.length, integrity: view.integrity }
    : { id: view.id, label: view.label, status: view.status, reason: view.reason };
}

// Engine mutations. Each one is a B2 call; B3 adds no parallel authority.
export const engineOps = {
  approvePlan: (entry, { plan_sha, base_sha, token }) => approve({ stateFile: entry.state_file, planHash: plan_sha, baseSha: base_sha, token }),
  next: entry => next({ stateFile: entry.state_file }),
  verify: entry => verify(entry.state_file),
};

export function isolationStatus() { const i = verifyRuntimeIsolation(); return { status: i.status, code: i.code, evidence: i.evidence }; }

/** Locate a provider CLI by its fixed command name on PATH. No caller-supplied paths. */
export function locateCli(command, pathEnv = process.env.PATH ?? '') {
  for (const dir of pathEnv.split(delimiter)) {
    if (!isAbsolute(dir)) continue;
    const candidate = join(dir, command);
    try { if (statSync(candidate).isFile()) { accessSync(candidate, constants.X_OK); return candidate; } } catch {}
  }
  return null;
}

export class ProviderRegistry {
  constructor({ dataDir, pathEnv, discover = discoverProvider } = {}) {
    this.dataDir = dataDir; this.pathEnv = pathEnv; this.discoverImpl = discover;
    this.cache = Object.fromEntries(Object.keys(PROVIDERS).map(name => [name, { status: 'NOT_CHECKED' }]));
  }
  view() {
    const isolation = isolationStatus();
    return Object.entries(PROVIDERS).map(([name, meta]) => ({
      name, label: meta.label, command: meta.command, cli: this.cache[name],
      account_auth: 'NOT_VERIFIED',
      inference: isolation.status === 'VERIFIED' ? { status: 'REQUIRES_AUTHORIZATION' } : { status: 'BLOCKED', code: isolation.code, evidence: isolation.evidence },
    }));
  }
  /** Runs `<cli> --version` through the B2 broker. Never runs inference. */
  async discover(name) {
    const meta = PROVIDERS[name]; if (!meta) throw new Error('ORCH_M05B3_PROVIDER_UNKNOWN');
    const checked_at = new Date().toISOString();
    const entry = locateCli(meta.command, this.pathEnv ?? process.env.PATH ?? '');
    if (!entry) return (this.cache[name] = { status: 'NOT_FOUND', checked_at });
    let canonical; try { canonical = realpathSync(entry); } catch { return (this.cache[name] = { status: 'NOT_FOUND', checked_at }); }
    try {
      const found = await this.discoverImpl({ provider: name, executable: canonical, cwd: this.dataDir, allowedRoot: this.dataDir });
      return (this.cache[name] = { status: 'DETECTED', checked_at, path_entry: entry, canonical, symlinked: canonical !== entry, version: found.version, executable_sha256: found.executable_sha256 });
    } catch (error) {
      return (this.cache[name] = { status: 'DISCOVERY_FAILED', checked_at, path_entry: entry, canonical, symlinked: canonical !== entry, reason: engineCode(error) });
    }
  }
}
