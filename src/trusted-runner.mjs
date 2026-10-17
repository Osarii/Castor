// This boundary transports approved task identity, never executable commands.
import { canonicalJson, planHash, validatePlan } from './contracts.mjs';

const fail = code => { throw new Error(`ORCH_M1C1_${code}`); };
const clone = value => structuredClone(value);
const runnerStates = new Set(['PENDING_ALLOCATION', 'STARTING', 'RUNNING', 'VERIFICATION_PENDING', 'COMPLETED', 'FAILED', 'TIMED_OUT', 'CANCELLED', 'RECOVERY_REQUIRED']);
const verificationStates = new Set(['NOT_EXECUTED', 'SIMULATED', 'PENDING', 'VERIFIED_TRUSTED', 'FAILED', 'INCONCLUSIVE']);
const journalPhases = new Set(['AUTHORIZED', 'PREPARING', 'DISPATCHING', 'RUNNING', 'RESULT_RECEIVED', 'VERIFYING', 'COMPLETED']);

export const RUNNER_TRANSPORT = 'FAKE_TEST_ONLY';

export function schedulerStatusForRunner(status) {
  if (!runnerStates.has(status)) fail('RUNNER_STATUS');
  return ({ PENDING_ALLOCATION: 'DISPATCHED', STARTING: 'DISPATCHED', RUNNING: 'RUNNING', VERIFICATION_PENDING: 'VERIFYING', COMPLETED: 'VERIFYING', FAILED: 'ESCALATED', TIMED_OUT: 'ESCALATED', CANCELLED: 'BLOCKED', RECOVERY_REQUIRED: 'BLOCKED_RECOVERY' })[status];
}

function same(value, expected) { return canonicalJson(value) === canonicalJson(expected); }
function executionIdentityIsValid(executionId, sessionId, taskId) { const parts = executionId?.split(':'); return parts?.length === 3 && parts[0] === sessionId && parts[1] === taskId && /^[1-9][0-9]*$/.test(parts[2]); }
function adapterIsValid(adapter) { return adapter && ['preflight', 'execute', 'status', 'cancel', 'cleanup', 'classifyRecovery'].every(method => typeof adapter[method] === 'function'); }
function runnerFor(runnerId, request) { return typeof runnerId === 'function' ? runnerId(request) : runnerId; }
function receiptIsValid(receipt, request, runnerId) {
  if (!receipt || typeof receipt !== 'object' || Array.isArray(receipt) || Object.keys(receipt).some(key => !['execution_id', 'session_id', 'plan_sha', 'base_sha', 'task_id', 'attempt_id', 'runner_id', 'authorized_scopes', 'status', 'verification', 'transport', 'evidence'].includes(key))) return false;
  if (receipt.execution_id !== request.execution_id || receipt.attempt_id !== request.execution_id || receipt.session_id !== request.session_id || receipt.plan_sha !== request.plan_sha || receipt.base_sha !== request.base_sha || receipt.task_id !== request.task.id || !same(receipt.authorized_scopes, request.authorization.write_scope) || !runnerStates.has(receipt.status) || typeof receipt.transport !== 'string' || receipt.transport.length < 1 || receipt.transport.length > 64) return false;
  const expectedRunner = runnerFor(runnerId, request);
  if (expectedRunner && receipt.runner_id !== expectedRunner || receipt.runner_id !== undefined && (typeof receipt.runner_id !== 'string' || receipt.runner_id.length < 1 || receipt.runner_id.length > 128)) return false;
  if (!receipt.verification || typeof receipt.verification !== 'object' || Array.isArray(receipt.verification) || Object.keys(receipt.verification).some(key => !['status', 'mechanism'].includes(key)) || !verificationStates.has(receipt.verification.status) || typeof receipt.verification.mechanism !== 'string') return false;
  // A transport may report only a pending or failed observation; it can never
  // assert the host-owned trusted verdict.
  if (receipt.verification.status === 'VERIFIED_TRUSTED') return false;
  return receipt.evidence === undefined || (typeof receipt.evidence === 'string' && receipt.evidence.length <= 4096);
}

/**
 * Explicit test/integration seam. It deliberately has no shell, VM, Git, or
 * provider authority; the future Linux adapter supplies the six lifecycle methods.
 */
export class TrustedRunnerDispatcher {
  constructor({ adapter, plan, sessionId, baseSha, runnerId, hostVerifier } = {}) {
    this.plan = validatePlan(plan); this.planSha = planHash(this.plan);
    if (!adapterIsValid(adapter) || typeof hostVerifier !== 'function' || typeof sessionId !== 'string' || !sessionId || typeof baseSha !== 'string' || !/^[0-9a-f]{40}$/.test(baseSha) || runnerId !== undefined && (typeof runnerId !== 'string' || !runnerId || runnerId.length > 128) && typeof runnerId !== 'function') fail('OPTIONS');
    this.adapter = adapter; this.hostVerifier = hostVerifier; this.sessionId = sessionId; this.baseSha = baseSha; this.runnerId = runnerId; this.results = new Map(); this.active = new Map(); this.cancelled = new Set();
  }

  request({ task, execution_id, approval }) {
    const expected = this.plan.tasks.find(value => value.id === task?.id);
    if (!expected || !task || !same(task, expected) || typeof execution_id !== 'string' || !executionIdentityIsValid(execution_id, this.sessionId, expected.id)) fail('TASK_BINDING');
    if (!approval || approval.status !== 'APPROVED' || approval.operator_authorized !== true || approval.session_id !== this.sessionId || approval.plan_sha !== this.planSha || approval.base_sha !== this.baseSha || approval.task_id !== expected.id || approval.execution_id !== execution_id || !same(approval.write_scope, expected.write_scope)) fail('AUTHORIZATION_REQUIRED');
    return Object.freeze({ schema: 'orchestor.runner-request/v1', session_id: this.sessionId, plan_sha: this.planSha, base_sha: this.baseSha, execution_id, task: Object.freeze({ id: expected.id, provider: clone(expected.provider), write_scope: [...expected.write_scope] }), authorization: Object.freeze({ task_id: expected.id, write_scope: [...expected.write_scope] }) });
  }

  async result(receipt, request) {
    if (!receiptIsValid(receipt, request, this.runnerId)) fail('INVALID_RECEIPT');
    if (receipt.status === 'COMPLETED') {
      const verdict = await this.hostVerifier(Object.freeze({ receipt: clone(receipt), request: clone(request) }));
      if (verdict?.status === 'VERIFIED_TRUSTED' && verdict.mechanism === 'HOST_INDEPENDENT_VERIFIER') return { execution_id: receipt.execution_id, status: 'COMPLETED', verification: { ok: true, state: 'VERIFIED_BY_TRUSTED_MECHANISM', transport: receipt.transport } };
      return { execution_id: receipt.execution_id, status: 'RECOVERY_REQUIRED', verification: { ok: false, state: 'INCONCLUSIVE', reason: 'HOST_VERIFICATION_FAILED' } };
    }
    return { execution_id: receipt.execution_id, status: receipt.status, verification: { ok: false, state: receipt.verification.status, transport: receipt.transport } };
  }

  journal(request, callback, phase, updates = {}) {
    if (typeof callback !== 'function' || !journalPhases.has(phase)) return;
    callback(Object.freeze({ session_id: request.session_id, workflow_id: request.plan_sha, plan_sha: request.plan_sha, approved_base_sha: request.base_sha, task_id: request.task.id, execution_id: request.execution_id, runner_id: runnerFor(this.runnerId, request) ?? null, authorized_write_scopes: [...request.authorization.write_scope], phase, dispatch_timestamp: new Date().toISOString(), terminal_outcome: null, verification_status: 'PENDING', cleanup_status: 'PENDING', recovery_classification: null, ...updates }));
  }

  async dispatch(input) {
    const request = this.request(input); const prior = this.results.get(request.execution_id);
    if (prior) return clone(prior);
    const active = this.active.get(request.execution_id); if (active) return active;
    const dispatch = this.dispatchOnce(request, input?.journal); this.active.set(request.execution_id, dispatch);
    try { return await dispatch; } finally { this.active.delete(request.execution_id); }
  }

  async dispatchOnce(request, journal) {
    this.journal(request, journal, 'AUTHORIZED');
    let result;
    try {
      this.journal(request, journal, 'PREPARING'); const preflight = await this.adapter.preflight(request); if (!preflight?.ok) fail('RUNNER_UNAVAILABLE');
      this.journal(request, journal, 'DISPATCHING'); this.journal(request, journal, 'RUNNING'); const receipt = await this.adapter.execute(request); if (!receiptIsValid(receipt, request, this.runnerId)) fail('INVALID_RECEIPT');
      this.journal(request, journal, 'RESULT_RECEIVED', { terminal_outcome: receipt.status, verification_status: receipt.verification.status, receipt_evidence_bytes: receipt.evidence?.length ?? 0 });
      this.journal(request, journal, 'VERIFYING', { terminal_outcome: receipt.status, verification_status: receipt.verification.status });
      const observed = await this.adapter.status(request); if (observed?.receipt && !same(observed.receipt, receipt)) fail('CONFLICTING_RECEIPT');
      result = this.cancelled.has(request.execution_id) && receipt.status !== 'CANCELLED'
        ? { execution_id: request.execution_id, status: 'RECOVERY_REQUIRED', verification: { ok: false, state: 'INCONCLUSIVE', reason: 'CANCELLATION_UNCONFIRMED' } }
        : await this.result(receipt, request);
    } catch (error) { result = { execution_id: request.execution_id, status: error.message === 'ORCH_M1C1_RUNNER_UNAVAILABLE' ? 'FAILED' : 'RECOVERY_REQUIRED', verification: { ok: false, state: 'INCONCLUSIVE', reason: error.message } }; this.journal(request, journal, 'RESULT_RECEIVED', { terminal_outcome: result.status, verification_status: result.verification.state, recovery_classification: result.status === 'RECOVERY_REQUIRED' ? 'RECEIPT_OR_RUNNER_UNCERTAIN' : null }); }
    finally {
      try { await this.adapter.cleanup(request); this.journal(request, journal, 'COMPLETED', { terminal_outcome: result.status, verification_status: result.verification.state, cleanup_status: 'CONFIRMED' }); } catch { result = { execution_id: request.execution_id, status: 'RECOVERY_REQUIRED', verification: { ok: false, state: 'INCONCLUSIVE', reason: 'CLEANUP_FAILED' } }; this.journal(request, journal, 'COMPLETED', { terminal_outcome: result.status, verification_status: result.verification.state, cleanup_status: 'FAILED', recovery_classification: 'CLEANUP_FAILED' }); }
    }
    this.cancelled.delete(request.execution_id);
    this.results.set(request.execution_id, clone(result)); return result;
  }

  async cancel(executionId) {
    if (!this.active.has(executionId)) fail('EXECUTION_NOT_ACTIVE');
    this.cancelled.add(executionId); await this.adapter.cancel({ execution_id: executionId }); return { execution_id: executionId, status: 'CANCELLED' };
  }

  async recover(executionId) {
    const receipt = await this.adapter.classifyRecovery({ execution_id: executionId });
    const task = this.plan.tasks.find(value => executionIdentityIsValid(executionId, this.sessionId, value.id));
    const request = task && { session_id: this.sessionId, plan_sha: this.planSha, base_sha: this.baseSha, execution_id: executionId, task, authorization: { write_scope: task.write_scope } };
    if (!request || !receiptIsValid(receipt, request, this.runnerId) || receipt.status !== 'RECOVERY_REQUIRED') fail('RECOVERY_CLASSIFICATION');
    const result = await this.result(receipt, request); this.results.set(executionId, clone(result)); return result;
  }
}
