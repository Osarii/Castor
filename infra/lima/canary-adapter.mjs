// Offline-only compatibility layer for Antigravity's LimaRunnerController contract.
import { createHash } from 'node:crypto';
import { canonicalJson } from '../../src/contracts.mjs';

const fail = code => { throw new Error(`ORCH_M1C2_${code}`); };
export const ORCHESTOR_CANARY_V1 = Object.freeze({
  id: 'ORCHESTOR_CANARY_V1',
  argv: Object.freeze(['/usr/bin/node', '/tmp/orchestor-canary-v1.js']),
  output: 'ORCHESTOR_CANARY_V1\n',
  digest: '5d930609782d8222c31490a30e62a10c0a5899d77c19c1336bebe9043094aa68',
  fixture_sha256: 'c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710',
  timeout_ms: 30000,
});
const hash = value => createHash('sha256').update(value).digest('hex');
const fixtureEvidence = (request, instanceId, run) => canonicalJson({ schema: 'orchestor.canary-evidence/v1', fixture_id: ORCHESTOR_CANARY_V1.id, session_id: request.session_id, plan_sha: request.plan_sha, base_sha: request.base_sha, task_id: request.task.id, attempt_id: request.execution_id, runner_id: canaryRunnerId(request), instance_id: instanceId, exit_code: run?.exit_code, output: run?.stdout, output_digest: hash(run?.stdout ?? '') });
export const canaryRunnerId = request => `lima-canary:${request.session_id}:${request.execution_id}`;

function validRequest(request) {
  return request && request.schema === 'orchestor.runner-request/v1' && typeof request.execution_id === 'string' && request.attempt_id === undefined && request.task?.id && request.authorization?.task_id === request.task.id && canonicalJson(request.authorization.write_scope) === canonicalJson(request.task.write_scope);
}
function receipt(request, status, verification, transport, evidence = undefined) {
  return { execution_id: request.execution_id, attempt_id: request.execution_id, session_id: request.session_id, plan_sha: request.plan_sha, base_sha: request.base_sha, task_id: request.task.id, runner_id: canaryRunnerId(request), authorized_scopes: request.authorization.write_scope, status, verification, transport, ...(evidence === undefined ? {} : { evidence }) };
}

/**
 * Maps only the six already-established adapter calls to an injected Lima host
 * controller. The caller controls whether the injected transport is permitted.
 */
export class LimaCanaryAdapter {
  constructor({ controller } = {}) {
    if (!controller || ['preflight', 'generateInstanceId', 'allocateInstance', 'startInstance', 'confirmGuestReady', 'deploySupervisor', 'executeCanaryTask', 'cleanup'].some(method => typeof controller[method] !== 'function')) fail('CONTROLLER_REQUIRED');
    // The fixture expectation is registered by host code before any execution.
    this.controller = controller; this.fixture = ORCHESTOR_CANARY_V1; this.executions = new Map();
  }
  async preflight() { const result = await this.controller.preflight(); return { ok: result?.ok === true, transport: this.controller.getTransportType() }; }
  async execute(request) {
    if (!validRequest(request)) fail('REQUEST_BINDING');
    const previous = this.executions.get(request.execution_id); if (previous) return previous.receipt ?? fail('DUPLICATE_ACTIVE');
    const attempt = request.execution_id.split(':').at(-1);
    const instanceId = this.controller.generateInstanceId(request.session_id, request.task.id, attempt);
    const record = { instanceId, created: false, attempted: true, receipt: null }; this.executions.set(request.execution_id, record);
    try {
      await this.controller.allocateInstance(instanceId, { sessionId: request.session_id, planSha: request.plan_sha, taskId: request.task.id, attemptId: request.execution_id }); record.created = true;
      await this.controller.startInstance(instanceId); await this.controller.confirmGuestReady(instanceId); await this.controller.deploySupervisor(instanceId);
      const run = await this.controller.executeCanaryTask(instanceId, request.task.id, { timeoutMs: 30000 });
      record.receipt = run?.status === 'COMPLETED' && run.exit_code === 0
        ? receipt(request, 'COMPLETED', { status: 'PENDING', mechanism: 'HOST_VERIFICATION_REQUIRED' }, this.controller.getTransportType(), fixtureEvidence(request, instanceId, { exit_code: run.exit_code, stdout: run.host_stdout }))
        : receipt(request, run?.status === 'TIMED_OUT' ? 'TIMED_OUT' : run?.status === 'CANCELLED' ? 'CANCELLED' : 'FAILED', { status: 'FAILED', mechanism: 'HOST_VERIFICATION_REQUIRED' }, this.controller.getTransportType());
      return record.receipt;
    } catch (error) {
      record.receipt = receipt(request, 'RECOVERY_REQUIRED', { status: 'INCONCLUSIVE', mechanism: 'INDEPENDENT_VERIFIER' }, this.controller.getTransportType()); return record.receipt;
    }
  }
  async status(request) { const record = this.executions.get(request?.execution_id); return record?.receipt ? { receipt: record.receipt } : { status: 'RECOVERY_REQUIRED' }; }
  async cancel({ execution_id }) { const record = this.executions.get(execution_id); if (!record) fail('EXECUTION_UNKNOWN'); if (typeof this.controller.cancelTask === 'function') await this.controller.cancelTask(record.instanceId, execution_id.split(':')[0]); }
  async cleanup(request) {
    const record = this.executions.get(request?.execution_id);
    if (record?.attempted) {
      const res = await this.controller.cleanup(record.instanceId, request.execution_id);
      if (res && (res.cleaned === false || res.cleanup_status !== 'CONFIRMED')) {
        fail('CLEANUP_FAILED');
      }
    }
  }
  async classifyRecovery({ execution_id }) { const record = this.executions.get(execution_id); if (!record?.receipt) fail('RECOVERY_UNKNOWN'); return { ...record.receipt, status: 'RECOVERY_REQUIRED', verification: { status: 'INCONCLUSIVE', mechanism: 'INDEPENDENT_VERIFIER' } }; }
}

// Host-side verification uses registered expectations and captured transport evidence.
// It is not guest or VM cryptographic attestation.
export async function verifyCanaryReceipt(candidate, request, fixture = ORCHESTOR_CANARY_V1) {
  request = candidate?.request ?? request; candidate = candidate?.receipt ?? candidate;
  if (!candidate || !request || candidate.status !== 'COMPLETED' || candidate.verification?.status !== 'PENDING' || candidate.runner_id !== canaryRunnerId(request) || fixture.id !== ORCHESTOR_CANARY_V1.id || fixture.digest !== hash(fixture.output)) return { status: 'FAILED', mechanism: 'HOST_INDEPENDENT_VERIFIER' };
  let evidence; try { evidence = JSON.parse(candidate.evidence); } catch { return { status: 'FAILED', mechanism: 'HOST_INDEPENDENT_VERIFIER' }; }
  const bound = evidence?.schema === 'orchestor.canary-evidence/v1' && evidence.fixture_id === fixture.id && evidence.session_id === request.session_id && evidence.plan_sha === request.plan_sha && evidence.base_sha === request.base_sha && evidence.task_id === request.task.id && evidence.attempt_id === request.execution_id && evidence.runner_id === canaryRunnerId(request);
  if (!bound || evidence.exit_code !== 0 || evidence.output !== fixture.output || evidence.output_digest !== fixture.digest) return { status: 'FAILED', mechanism: 'HOST_INDEPENDENT_VERIFIER' };
  return { status: 'VERIFIED_TRUSTED', mechanism: 'HOST_INDEPENDENT_VERIFIER' };
}
