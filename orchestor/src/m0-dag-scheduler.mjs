import { planHash, validatePlan } from './contracts.mjs';
import { validateDag } from './dag.mjs';

const fail = code => { throw new Error(`ORCH_M0D_${code}`); };
const terminal = new Set(['COMPLETED', 'BLOCKED', 'ESCALATED', 'BLOCKED_RECOVERY']);
const uncertain = new Set(['DISPATCHED', 'RUNNING', 'VERIFYING']);
const journalPhases = new Set(['AUTHORIZED', 'PREPARING', 'DISPATCHING', 'RUNNING', 'RESULT_RECEIVED', 'VERIFYING', 'COMPLETED']);

const clone = value => structuredClone(value);
const approvedExecutionIdentity = (executionId, taskId, attempt) => {
  const parts = executionId?.split(':');
  return parts?.length === 3 && /^[a-z0-9-]+$/.test(parts[0]) && parts[1] === taskId && parts[2] === String(attempt);
};
export class SchedulerCheckpointError extends Error { constructor(cause) { super('SCHEDULER_CHECKPOINT_FAILED'); this.code = 'SCHEDULER_CHECKPOINT_FAILED'; this.cause = cause; } }

/** A deterministic, in-memory scheduler. Persistence belongs to the caller. */
export class DagScheduler {
  constructor({ plan, dispatcher, requiresApproval = () => false, retries = 0, state, checkpoint = () => {}, simulated = false } = {}) {
    this.plan = validatePlan(plan); validateDag(this.plan);
    if (!dispatcher || typeof dispatcher.dispatch !== 'function') fail('DISPATCHER_REQUIRED');
    if (typeof requiresApproval !== 'function' || typeof checkpoint !== 'function' || !Number.isInteger(retries) || retries < 0 || retries > 10) fail('OPTIONS');
    this.dispatcher = dispatcher; this.requiresApproval = requiresApproval; this.retries = retries; this.checkpoint = checkpoint; this.simulated = simulated;
    this.state = state ? clone(state) : this.initialState();
    if (this.state.plan_sha !== planHash(this.plan)) fail('STATE_PLAN_MISMATCH');
    this.recoverUncertainWork();
  }

  initialState() {
    return {
      schema: 'orchestor.scheduler/v1', plan_sha: planHash(this.plan), status: 'PLAN_PENDING',
      sequence: 0, events: [], tasks: Object.fromEntries(this.plan.tasks.map(task => [task.id, { status: 'PENDING', attempts: 0, execution_id: null, approval: null, journal: null }]))
    };
  }

  snapshot() { return clone(this.state); }

  event(kind, task, payload = {}) {
    const record = { sequence: ++this.state.sequence, kind, task_id: task?.id ?? null, execution_id: task ? this.state.tasks[task.id].execution_id : null, payload };
    this.state.events.push(record); if (this.state.events.length > 128) this.state.events.splice(0, this.state.events.length - 128); try { this.checkpoint(this.snapshot()); } catch (error) { throw new SchedulerCheckpointError(error); } return record;
  }

  approvePlan(approval) {
    if (this.state.status !== 'PLAN_PENDING' || !approval || approval.status !== 'APPROVED' || approval.plan_sha !== this.state.plan_sha) fail('STALE_APPROVAL');
    this.state.status = 'PLAN_APPROVED'; this.checkpoint(this.snapshot()); return this.snapshot();
  }

  approveTask(taskId, approval) {
    const task = this.task(taskId), current = this.state.tasks[taskId];
    const expectedAttempt = current.attempts + 1;
    if (current.status !== 'AWAITING_APPROVAL' || !approval || approval.status !== 'APPROVED' || approval.plan_sha !== this.state.plan_sha || approval.task_id !== task.id || !approvedExecutionIdentity(approval.execution_id, task.id, expectedAttempt)) fail('STALE_APPROVAL');
    current.approval = clone(approval); current.status = 'PENDING';
    if (this.state.status === 'BLOCKED') this.state.status = 'PLAN_APPROVED'; this.checkpoint(this.snapshot());
    return this.snapshot();
  }

  async run() {
    if (this.state.status === 'PLAN_PENDING') fail('PLAN_APPROVAL_REQUIRED');
    if (this.state.status === 'WORKFLOW_COMPLETED' || this.state.status === 'WORKFLOW_SIMULATION_COMPLETED') return this.snapshot();
    if (Object.values(this.state.tasks).some(task => task.status === 'BLOCKED_RECOVERY')) { this.state.status = 'BLOCKED'; this.checkpoint(this.snapshot()); return this.snapshot(); }
    this.state.status = 'PLAN_APPROVED'; this.checkpoint(this.snapshot());
    for (;;) {
      const task = this.nextReady();
      if (!task) break;
      const current = this.state.tasks[task.id];
      if (this.requiresApproval(task) && !current.approval) {
        current.status = 'AWAITING_APPROVAL'; this.event('TASK_BLOCKED', task, { reason: 'HUMAN_APPROVAL_REQUIRED' }); continue;
      }
      await this.dispatch(task);
    }
    const statuses = Object.values(this.state.tasks).map(task => task.status);
    if (statuses.every(status => status === 'COMPLETED')) { this.state.status = this.simulated ? 'WORKFLOW_SIMULATION_COMPLETED' : 'WORKFLOW_COMPLETED'; this.event(this.simulated ? 'WORKFLOW_SIMULATION_COMPLETED' : 'WORKFLOW_COMPLETED', this.plan.tasks.at(-1)); }
    else if (statuses.some(status => terminal.has(status) || status === 'AWAITING_APPROVAL')) { this.state.status = 'BLOCKED'; this.checkpoint(this.snapshot()); }
    return this.snapshot();
  }

  nextReady() {
    return this.plan.tasks.find(task => this.state.tasks[task.id].status === 'PENDING' && task.depends_on.every(id => this.state.tasks[id].status === 'COMPLETED')) ?? null;
  }

  async dispatch(task) {
    const current = this.state.tasks[task.id];
    current.attempts += 1; current.execution_id = current.approval?.execution_id ?? `${task.id}:${current.attempts}`; current.status = 'READY'; this.event('TASK_READY', task);
    current.status = 'DISPATCHED'; this.event('TASK_DISPATCHED', task);
    let result;
    try {
      current.status = 'RUNNING'; this.event('TASK_RUNNING', task);
      result = await this.dispatcher.dispatch({ task: clone(task), execution_id: current.execution_id, attempt: current.attempts, approval: current.approval && clone(current.approval), journal: record => this.journal(task, record) });
    } catch (error) { return this.executionFailed(task, 'DISPATCH_ERROR', error); }
    if (!result || result.execution_id && result.execution_id !== current.execution_id) return this.executionFailed(task, 'EXECUTION_ID_MISMATCH');
    if (result.status === 'UNAUTHORIZED') { current.status = 'BLOCKED'; this.event('TASK_BLOCKED', task, { reason: 'UNAUTHORIZED' }); return; }
    if (result.status === 'CANCELLED') { current.status = 'BLOCKED'; this.event('TASK_BLOCKED', task, { reason: 'CANCELLED' }); return; }
    if (result.status === 'RECOVERY_REQUIRED') { current.status = 'BLOCKED_RECOVERY'; this.event('TASK_BLOCKED', task, { reason: 'RECOVERY_REQUIRED' }); return; }
    if (result.status !== 'COMPLETED') return this.executionFailed(task, result.status ?? 'EXECUTION_FAILED');
    current.status = 'VERIFYING'; this.event('TASK_VERIFYING', task);
    if (result.verification?.ok !== true) { current.status = 'BLOCKED'; this.event('VERIFICATION_FAILED', task, { reason: result.verification?.reason ?? 'VERIFICATION_FAILED' }); return; }
    if (result.verification?.state === 'VERIFIED_BY_TRUSTED_MECHANISM' && (current.journal?.phase !== 'COMPLETED' || current.journal.cleanup_status !== 'CONFIRMED' || current.journal.terminal_outcome !== 'COMPLETED' || current.journal.verification_status !== 'VERIFIED_BY_TRUSTED_MECHANISM')) {
      current.status = 'BLOCKED_RECOVERY'; this.event('TASK_BLOCKED', task, { reason: 'TRUSTED_TERMINAL_NOT_DURABLE' }); return;
    }
    current.status = 'COMPLETED'; this.event(this.simulated ? 'SIMULATED_TASK_COMPLETED' : 'TASK_COMPLETED', task); this.event('NEXT_TASK_READY', task);
  }

  journal(task, record) {
    const current = this.state.tasks[task.id];
    if (!record || typeof record !== 'object' || !journalPhases.has(record.phase) || record.execution_id !== current.execution_id) fail('JOURNAL_INVALID');
    if (current.journal?.phase === 'COMPLETED') fail('JOURNAL_TERMINAL');
    current.journal = { ...clone(record), dispatch_timestamp: current.journal?.dispatch_timestamp ?? record.dispatch_timestamp }; this.event('TASK_JOURNAL', task, { phase: record.phase, recovery: record.recovery_classification ?? null });
  }

  executionFailed(task, reason, detail) {
    const current = this.state.tasks[task.id];
    // A journal error follows an attempted side effect; retrying would replay it.
    if (current.journal?.phase === 'COMPLETED' || (reason === 'DISPATCH_ERROR' && detail?.code === 'SCHEDULER_CHECKPOINT_FAILED')) {
      current.status = 'BLOCKED_RECOVERY'; this.event('TASK_BLOCKED', task, { reason: 'PERSISTENCE_FAILURE', detail: detail?.code ?? detail }); return;
    }
    if (current.attempts <= this.retries) { current.status = 'PENDING'; this.event('TASK_BLOCKED', task, { reason, detail, retrying: true }); return; }
    current.status = 'ESCALATED'; this.event('TASK_BLOCKED', task, { reason, detail, escalated: true });
  }

  recoverUncertainWork() {
    for (const task of this.plan.tasks) {
      const current = this.state.tasks?.[task.id];
      if (!current || typeof current.attempts !== 'number') fail('STATE_INVALID');
      if (uncertain.has(current.status) || (current.journal && current.journal.phase !== 'COMPLETED')) { current.status = 'BLOCKED_RECOVERY'; this.event('TASK_BLOCKED', task, { reason: current.journal?.recovery_classification ?? 'UNCERTAIN_EXECUTION_RECOVERY' }); }
    }
  }

  task(taskId) {
    const task = this.plan.tasks.find(value => value.id === taskId);
    if (!task) fail('TASK_UNKNOWN'); return task;
  }
}
