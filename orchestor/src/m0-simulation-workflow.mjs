// This adapter deliberately has no provider, shell, filesystem-worktree, or Git authority.
import { createHash } from 'node:crypto';
import { closeSync, existsSync, lstatSync, mkdirSync, openSync, readFileSync, renameSync, unlinkSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { isGitSha, planHash, canonicalJson, validatePlan } from './contracts.mjs';
import { validateDag } from './dag.mjs';
import { DagScheduler } from './m0-dag-scheduler.mjs';

const SCHEMA = 'orchestor.m0-simulation/v1';
const fail = code => { throw new Error(`ORCH_M0F_${code}`); };
const digest = value => createHash('sha256').update(canonicalJson(value)).digest('hex');
const clone = value => structuredClone(value);

function safeFile(path, required = false) {
  if (required && !existsSync(path)) fail('STATE_INVALID');
  if (existsSync(path) && (!lstatSync(path).isFile() || lstatSync(path).isSymbolicLink())) fail('STATE_INVALID');
  let current = existsSync(path) ? dirname(path) : dirname(path);
  while (!existsSync(current)) current = dirname(current);
  while (true) { if (lstatSync(current).isSymbolicLink()) fail('STATE_INVALID'); const parent = dirname(current); if (parent === current) return; current = parent; }
}

function sealed(value) { const { integrity, ...body } = value; return integrity === digest(body); }

export class M0SimulationWorkflow {
  constructor({ file, sessionId, plan, baseSha, requiresApproval = () => false, dispatcher } = {}) {
    if (typeof file !== 'string' || typeof sessionId !== 'string' || !sessionId || typeof requiresApproval !== 'function') fail('OPTIONS');
    this.file = resolve(file); this.lock = `${this.file}.lock`; this.sessionId = sessionId;
    this.plan = validatePlan(plan); validateDag(this.plan);
    this.planSha = planHash(this.plan); if (!isGitSha(baseSha)) fail('BASE_SHA'); this.baseSha = baseSha;
    this.requiresApproval = requiresApproval;
    this.dispatcher = dispatcher ?? { dispatch: async request => ({ execution_id: request.execution_id, status: 'COMPLETED', verification: { ok: true, state: 'SIMULATED_NOT_RUN' }, provider_invocations: 0 }) };
    if (!this.dispatcher || typeof this.dispatcher.dispatch !== 'function') fail('DISPATCHER_REQUIRED');
  }

  async withLock(work) {
    safeFile(this.file); safeFile(`${this.file}.next`);
    mkdirSync(dirname(this.file), { recursive: true, mode: 0o700 });
    let fd;
    try { fd = openSync(this.lock, 'wx', 0o600); return await work(); }
    catch (error) { if (error?.code === 'EEXIST') fail('CONCURRENT_LAUNCH'); throw error; }
    finally { if (fd !== undefined) { closeSync(fd); unlinkSync(this.lock); } }
  }

  persist(scheduler) {
    safeFile(this.file); const next = `${this.file}.next`; safeFile(next);
    const prior = this.state?.revision ?? 0;
    const body = { schema: SCHEMA, revision: prior + 1, mode: 'SIMULATED', session_id: this.sessionId, plan_sha: this.planSha, base_sha: this.baseSha, scheduler: scheduler.snapshot() };
    this.state = { ...body, integrity: digest(body) };
    writeFileSync(next, JSON.stringify(this.state), { mode: 0o600 }); renameSync(next, this.file);
  }

  restore() {
    if (!existsSync(this.file)) fail('NOT_PREPARED'); safeFile(this.file, true);
    const value = this.readState();
    this.state = value;
    return value.scheduler;
  }

  inspect() {
    if (!existsSync(this.file)) return null;
    safeFile(this.file, true);
    const { integrity, ...state } = this.readState(); return clone(state);
  }

  readState() {
    let value; try { value = JSON.parse(readFileSync(this.file, 'utf8')); } catch { fail('STATE_INVALID'); }
    if (!value || Object.keys(value).some(key => !['schema', 'revision', 'mode', 'session_id', 'plan_sha', 'base_sha', 'scheduler', 'integrity'].includes(key)) || value.schema !== SCHEMA || value.mode !== 'SIMULATED' || value.session_id !== this.sessionId || value.plan_sha !== this.planSha || value.base_sha !== this.baseSha || !Number.isSafeInteger(value.revision) || value.revision < 1 || !sealed(value)) fail('STATE_INVALID');
    return value;
  }

  open(state) {
    this.schedulerState = new DagScheduler({ plan: this.plan, state, dispatcher: this.dispatcher, requiresApproval: this.requiresApproval, simulated: true, checkpoint: snapshot => this.persist({ snapshot: () => snapshot }) });
    return this.schedulerState;
  }

  prepare() {
    return this.withLock(() => {
      if (existsSync(this.file)) fail('ALREADY_PREPARED');
      const scheduler = this.open(); this.persist(scheduler); return this.snapshot();
    });
  }

  approve(approval) {
    return this.withLock(() => { if (!approval || approval.base_sha !== this.baseSha) fail('STALE_APPROVAL'); const scheduler = this.open(this.restore()); scheduler.approvePlan(approval); return this.snapshot(); });
  }

  approveTask(taskId, approval) {
    return this.withLock(() => { const scheduler = this.open(this.restore()); scheduler.approveTask(taskId, approval); return this.snapshot(); });
  }

  async start() {
    return this.withLock(async () => { const scheduler = this.open(this.restore()); await scheduler.run(); return this.snapshot(); });
  }

  snapshot() { return clone(this.state); }
}
