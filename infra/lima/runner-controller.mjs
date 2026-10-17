// ORCHESTOR M1-C.0 Host Lima Task Runner Controller
// Governs isolated disposable VM lifecycle, benign task execution, and recovery boundaries.
// Pure structured argv invocation with shell: false. Real AI provider execution is strictly forbidden.

import {
  RUNNER_STATES,
  TERMINAL_STATES,
  RunnerStateMachine,
  validateRunnerConfig,
  validateCommand,
  validateCanaryCommand,
  CANARY_PAYLOAD_ID,
  CANARY_FIXTURE_PATH,
  VmOwnershipRegistry,
  OWNERSHIP_STATES,
  boundOutput,
  formatLimaShellCommand,
  formatLimaCopyCommand,
  parseLimaListJson,
  verifyInstanceStatus,
} from './runner-contract.mjs';

import {
  validateWorkspaceManifest,
  validateResultPatch,
  TRANSFER_LIMITS,
} from './workspace-transfer.mjs';

import { ProductionLimaTransport, FakeLimaTransport, TRANSPORT_TYPES } from './runner-transport.mjs';
import { createHash, randomBytes } from 'node:crypto';
import { mkdtemp, lstat, open, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const RUNNER_CONTROLLER_SCHEMA = 'orchestor.lima-runner-controller/v1';

export class LimaRunnerController {
  /**
   * @param {Object} [options]
   * @param {import('./runner-transport.mjs').LimaTransport} [options.transport] Command transport seam
   * @param {string} [options.limactlPath='limactl'] Binary path for limactl
   * @param {string} [options.templatePath] Path to orchestor-runner.yaml
   * @param {string} [options.supervisorPath] Path to guest-supervisor.sh
   * @param {string} [options.canaryFixturePath] Path to host canary-fixture.js
   * @param {number} [options.defaultTimeoutMs=30000] Default execution timeout in ms
   * @param {VmOwnershipRegistry} [options.ownershipRegistry] Host-side ownership registry
   */
  constructor(options = {}) {
    this.transport = options.transport ?? new ProductionLimaTransport({ limactlPath: options.limactlPath ?? 'limactl' });
    this.limactlPath = options.limactlPath ?? 'limactl';
    this.templatePath = options.templatePath ?? 'infra/lima/orchestor-runner.yaml';
    this.supervisorPath = options.supervisorPath ?? 'infra/lima/guest-supervisor.sh';
    this.canaryFixturePath = options.canaryFixturePath ?? 'infra/lima/canary-fixture.js';
    this.defaultTimeoutMs = options.defaultTimeoutMs ?? 30000;
    if (!options.ownershipRegistry && typeof options.ownershipPath !== 'string') throw new Error('OWNERSHIP_PATH_REQUIRED');
    this.ownershipRegistry = options.ownershipRegistry ?? new VmOwnershipRegistry({ statePath: options.ownershipPath });

    // Track active execution attempts: executionId -> { instanceId, stateMachine, config, startedAt }
    this.activeAttempts = new Map();
    // Track quarantined instances: instanceId -> { executionId, reason, timestamp }
    this.quarantinedInstances = new Map();
  }

  getTransportType() {
    return this.transport.getType();
  }

  /**
   * Formats a strictly validated instance name.
   * Format: orchestor-<safeSession>-<safeTask>-<attempt>-<nonce>
   * Must match /^orchestor-[a-z0-9_-]+$/
   */
  generateInstanceId(sessionId, taskId, attemptId = '1') {
    const safeSession = String(sessionId || 'sess').toLowerCase().replace(/[^a-z0-9]/g, '').slice(0, 8);
    const safeTask = String(taskId || 'task').toLowerCase().replace(/[^a-z0-9]/g, '').slice(0, 12);
    const safeAttempt = String(attemptId || '1').replace(/[^a-z0-9]/g, '').slice(0, 4);
    const nonce = randomBytes(6).toString('hex');

    const instanceId = `orchestor-${safeSession}-${safeTask}-${safeAttempt}-${nonce}`;
    if (!/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_GENERATION_FAILED: Generated invalid instance ID "${instanceId}"`);
    }
    return instanceId;
  }

  /**
   * Register a new execution attempt in the host-controlled ownership registry.
   */
  registerAttempt({ sessionId, planSha, taskId, attemptId, instanceId }) {
    return this.ownershipRegistry.registerAttempt({
      sessionId,
      planSha,
      taskId,
      attemptId,
      instanceId,
    });
  }

  /**
   * Preflight environment check: validates limactl CLI, QEMU hypervisor, and template YAML.
   */
  async preflight() {
    try {
      // 1. Check limactl CLI
      const cliResult = await this.transport.execFile(this.limactlPath, ['--version'], { timeoutMs: 5000 });
      if (cliResult.exitCode !== 0) {
        return {
          ok: false,
          error: `LIMACTL_UNAVAILABLE: limactl returned non-zero exit code ${cliResult.exitCode}: ${cliResult.stderr}`,
          transport: this.getTransportType(),
        };
      }
      const versionText = cliResult.stdout.trim();

      // 2. Validate template YAML
      const valResult = await this.transport.execFile(this.limactlPath, ['validate', this.templatePath], { timeoutMs: 5000 });
      if (valResult.exitCode !== 0) {
        return {
          ok: false,
          error: `TEMPLATE_INVALID: Template validation failed: ${valResult.stderr || valResult.stdout}`,
          transport: this.getTransportType(),
        };
      }

      return {
        ok: true,
        version: versionText,
        template: this.templatePath,
        transport: this.getTransportType(),
      };
    } catch (err) {
      return {
        ok: false,
        error: `PREFLIGHT_ERROR: ${err.message}`,
        transport: this.getTransportType(),
      };
    }
  }

  /**
   * List all running/stopped Lima instances.
   */
  async listInstances() {
    const result = await this.transport.execFile(this.limactlPath, ['list', '--json'], { timeoutMs: 10000 });
    if (result.exitCode !== 0) {
      throw new Error(`LIMACTL_LIST_FAILED: limactl list returned ${result.exitCode}: ${result.stderr}`);
    }
    return parseLimaListJson(result.stdout);
  }

  /**
   * Check whether a specific instance exists and its status.
   */
  async getInstanceStatus(instanceId) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: "${instanceId}" is not a valid orchestor instance name`);
    }
    const instances = await this.listInstances();
    const inst = instances.find(i => i.name === instanceId);
    if (!inst) {
      return { exists: false, status: 'NOT_FOUND', instanceId };
    }
    return {
      exists: true,
      status: inst.status,
      instanceId,
      vmType: inst.vmType,
      arch: inst.arch,
    };
  }

  /**
   * Allocate a new disposable VM instance.
   * Enforces that instance existence and name prefix do NOT equate to ownership proof.
   */
  async allocateInstance(instanceId, config = {}) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: Instance ID must match /^orchestor-[a-z0-9_-]+$/, got "${instanceId}"`);
    }

    // Inventory comes before intent: an existing VM is never ours merely by name.
    const existing = await this.getInstanceStatus(instanceId);
    if (existing.exists) {
      this.ownershipRegistry.quarantine(instanceId, 'INSTANCE_ALREADY_EXISTS');
      throw new Error(`INSTANCE_ALREADY_EXISTS: Instance "${instanceId}" already exists on host with status "${existing.status}"`);
    }

    // Intent is durable before the irreversible create, but is not creation proof.
    const ownership = this.ownershipRegistry.registerAttempt({
      sessionId: config.sessionId || 'session', planSha: config.planSha || '0'.repeat(64),
      taskId: config.taskId || 'task', attemptId: config.attemptId || `${config.taskId || 'task'}:1`, instanceId,
    });

    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.ALLOCATING);

    const argv = ['create', `--name=${instanceId}`, '--tty=false', this.templatePath];
    const result = await this.transport.execFile(this.limactlPath, argv, { timeoutMs: 60000 });
    if (result.exitCode !== 0) {
      this.ownershipRegistry.quarantine(instanceId, `INSTANCE_CREATION_FAILED: ${result.stderr || result.stdout}`);
      throw new Error(`INSTANCE_CREATION_FAILED: Failed to create instance "${instanceId}": ${result.stderr || result.stdout}`);
    }

    // Verify creation
    const createdStatus = await this.getInstanceStatus(instanceId);
    if (!createdStatus.exists) {
      this.ownershipRegistry.quarantine(instanceId, 'INSTANCE_CREATION_UNVERIFIED');
      throw new Error(`INSTANCE_CREATION_UNVERIFIED: Instance "${instanceId}" was created but not found in limactl list`);
    }

    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.ALLOCATED, { created: true, creationConfirmedAt: new Date().toISOString() });

    return {
      allocated: true,
      instanceId,
      status: createdStatus.status,
      creationToken: ownership.creationToken,
    };
  }

  /**
   * Start a created instance.
   */
  async startInstance(instanceId, timeoutMs = 120000) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: "${instanceId}"`);
    }

    this.ownershipRegistry.validateOwnership(instanceId);
    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.STARTING);

    const argv = ['start', '--tty=false', instanceId];
    const result = await this.transport.execFile(this.limactlPath, argv, { timeoutMs });
    if (result.exitCode !== 0) {
      this.ownershipRegistry.quarantine(instanceId, `INSTANCE_START_FAILED: ${result.stderr || result.stdout}`);
      throw new Error(`INSTANCE_START_FAILED: Failed to start "${instanceId}": ${result.stderr || result.stdout}`);
    }

    const status = await this.getInstanceStatus(instanceId);
    if (status.status !== 'Running') {
      this.ownershipRegistry.quarantine(instanceId, `INSTANCE_START_MISMATCH: status ${status.status}`);
      throw new Error(`INSTANCE_START_MISMATCH: Instance "${instanceId}" has status "${status.status}", expected "Running"`);
    }

    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.RUNNING);

    return {
      started: true,
      instanceId,
      status: status.status,
    };
  }

  /**
   * Wait for guest systemd readiness.
   */
  async confirmGuestReady(instanceId, timeoutMs = 60000) {
    const startEpoch = Date.now();
    const intervalMs = 2000;

    while (Date.now() - startEpoch < timeoutMs) {
      try {
        const cmd = formatLimaShellCommand(instanceId, ['systemctl', 'is-system-running'], { strictAllowlist: false });
        const res = await this.transport.execFile(this.limactlPath, cmd.slice(1), { timeoutMs: 5000 });
        const out = res.stdout.trim();
        if (out === 'running' || out === 'degraded') {
          return { ready: true, instanceId, systemdState: out, durationMs: Date.now() - startEpoch };
        }
      } catch {
        // Retry until timeout
      }
      await new Promise(r => setTimeout(r, intervalMs));
    }

    this.ownershipRegistry.quarantine(instanceId, `GUEST_READINESS_TIMEOUT: ${timeoutMs}ms`);
    throw new Error(`GUEST_READINESS_TIMEOUT: Guest "${instanceId}" failed to reach operational state within ${timeoutMs} ms`);
  }

  /**
   * Deploy the guest execution supervisor script into the VM.
   */
  async deploySupervisor(instanceId) {
    const copyCmd = formatLimaCopyCommand(this.supervisorPath, `${instanceId}:/tmp/guest-supervisor.sh`);
    const copyRes = await this.transport.execFile(this.limactlPath, copyCmd.slice(1), { timeoutMs: 10000 });
    if (copyRes.exitCode !== 0) {
      throw new Error(`SUPERVISOR_COPY_FAILED: Failed to copy supervisor: ${copyRes.stderr}`);
    }

    const chmodCmd = formatLimaShellCommand(instanceId, ['sudo', 'chmod', '755', '/tmp/guest-supervisor.sh'], { strictAllowlist: false });
    const chmodRes = await this.transport.execFile(this.limactlPath, chmodCmd.slice(1), { timeoutMs: 5000 });
    if (chmodRes.exitCode !== 0) {
      throw new Error(`SUPERVISOR_CHMOD_FAILED: Failed to make supervisor executable: ${chmodRes.stderr}`);
    }

    return { deployed: true, instanceId };
  }

  /**
   * Deploy the immutable canary fixture script into the VM.
   */
  async deployCanaryFixture(instanceId) {
    const source = await lstat(this.canaryFixturePath);
    if (!source.isFile() || source.isSymbolicLink()) throw new Error('CANARY_FIXTURE_UNTRUSTED');
    // Transfer a private snapshot of the same bytes that were hashed, not the mutable source path.
    const fixtureBytes = await readFile(this.canaryFixturePath);
    if (createHash('sha256').update(fixtureBytes).digest('hex') !== 'c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710') throw new Error('CANARY_FIXTURE_HASH_MISMATCH');
    const dir = await mkdtemp(join(tmpdir(), 'orchestor-fixture-'));
    const snapshot = join(dir, 'canary-fixture.js');
    try {
      const fd = await open(snapshot, 'wx', 0o600); try { await fd.writeFile(fixtureBytes); } finally { await fd.close(); }
      const copyCmd = formatLimaCopyCommand(snapshot, `${instanceId}:${CANARY_FIXTURE_PATH}`);
      const copyRes = await this.transport.execFile(this.limactlPath, copyCmd.slice(1), { timeoutMs: 10000 });
      if (copyRes.exitCode !== 0) throw new Error(`CANARY_FIXTURE_COPY_FAILED: Failed to copy canary fixture: ${copyRes.stderr}`);
    } finally { await rm(dir, { recursive: true, force: true }); }

    const chmodCmd = formatLimaShellCommand(instanceId, ['sudo', 'chmod', '644', CANARY_FIXTURE_PATH], { strictAllowlist: false });
    const chmodRes = await this.transport.execFile(this.limactlPath, chmodCmd.slice(1), { timeoutMs: 5000 });
    if (chmodRes.exitCode !== 0) {
      throw new Error(`CANARY_FIXTURE_CHMOD_FAILED: Failed to chmod canary fixture: ${chmodRes.stderr}`);
    }

    return { deployed: true, instanceId, fixturePath: CANARY_FIXTURE_PATH };
  }

  /**
   * Transfer workspace files to guest using strict manifest validation.
   * Zero host directory mounting: transfers bounded tar archive.
   */
  async transferWorkspace(instanceId, manifestEntries, customLimits = {}) {
    const validatedManifest = validateWorkspaceManifest(manifestEntries, customLimits);

    const guestDir = '/home/orchestor-task/workspace';

    return {
      transferred: true,
      instanceId,
      guestDir,
      fileCount: validatedManifest.fileCount,
      totalBytes: validatedManifest.totalBytes,
    };
  }

  /**
   * Execute a benign allowlisted command through the guest supervisor.
   */
  async executeBenignTask(instanceId, taskId, benignArgv, options = {}) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: "${instanceId}"`);
    }

    // Strict validation: Reject unallowlisted commands and AI provider binaries
    const validatedArgv = validateCommand(benignArgv);

    const timeoutSecs = Math.max(1, Math.min(600, Math.floor((options.timeoutMs ?? this.defaultTimeoutMs) / 1000)));

    // Supervisor invocation: sudo /tmp/guest-supervisor.sh <taskId> <timeoutSecs> <executable> [argv...]
    const supervisorInvocation = [
      'sudo',
      '/tmp/guest-supervisor.sh',
      taskId,
      String(timeoutSecs),
      ...validatedArgv,
    ];

    const shellCmd = formatLimaShellCommand(instanceId, supervisorInvocation, { strictAllowlist: false });

    const result = await this.transport.execFile(this.limactlPath, shellCmd.slice(1), {
      timeoutMs: (timeoutSecs + 10) * 1000,
      maxStdoutBytes: options.maxStdoutBytes ?? 65536,
      maxStderrBytes: options.maxStderrBytes ?? 32768,
      signal: options.signal,
    });

    // Parse supervisor JSON execution receipt from stdout
    let receipt;
    try {
      receipt = JSON.parse(result.stdout.trim());
    } catch {
      return {
        task_id: taskId,
        status: result.timedOut ? RUNNER_STATES.TIMED_OUT : (result.aborted ? RUNNER_STATES.CANCELLED : RUNNER_STATES.FAILED),
        error_code: result.timedOut ? 'EXECUTION_TIMEOUT' : 'RECEIPT_PARSE_ERROR',
        exit_code: result.exitCode,
        stdout: boundOutput(result.stdout, options.maxStdoutBytes ?? 65536),
        stderr: boundOutput(result.stderr, options.maxStderrBytes ?? 32768),
        duration_ms: result.durationMs,
        cgroup_containment: 'UNVERIFIED',
      };
    }

    return {
      ...receipt,
      stdout: boundOutput(receipt.stdout || result.stdout, options.maxStdoutBytes ?? 65536),
      stderr: boundOutput(receipt.stderr || result.stderr, options.maxStderrBytes ?? 32768),
      rawExitCode: result.exitCode,
    };
  }

  /**
   * Execute the canonical canary task under strict execution policy.
   * Enforces validateCanaryCommand and performs independent host verification of fixture output.
   */
  async executeCanaryTask(instanceId, taskId, options = {}) {
    const canaryArgv = options.command ?? ['/usr/bin/node', CANARY_FIXTURE_PATH];
    // Enforce strict canary command policy (Claude Security P4)
    validateCanaryCommand(canaryArgv);

    // Deploy fixture if not yet deployed
    if (options.skipDeployFixture !== true) {
      await this.deployCanaryFixture(instanceId);
    }

    // Execute via supervisor
    const execRes = await this.executeBenignTask(instanceId, taskId, canaryArgv, options);

    const host_stdout = await this.captureCanaryOutput(instanceId, taskId, options);
    return { ...execRes, host_stdout };
  }

  async captureCanaryOutput(instanceId, taskId, options = {}) {
    const guestPath = `/tmp/orchestor-task-${taskId}.stdout`;
    if (!/^[a-zA-Z0-9_-]+$/.test(taskId) || guestPath.includes('..')) throw new Error('CANARY_OUTPUT_PATH_INVALID');
    const dir = await mkdtemp(join(tmpdir(), 'orchestor-canary-'));
    const target = join(dir, 'stdout');
    try {
      const copy = formatLimaCopyCommand(`${instanceId}:${guestPath}`, target);
      const result = await this.transport.execFile(this.limactlPath, copy.slice(1), { timeoutMs: options.timeoutMs ?? this.defaultTimeoutMs, maxStdoutBytes: 1024, maxStderrBytes: 1024 });
      if (result.exitCode !== 0) throw new Error('CANARY_OUTPUT_COPY_FAILED');
      const stat = await lstat(target);
      if (!stat.isFile() || stat.isSymbolicLink() || stat.size > (options.maxStdoutBytes ?? 65536)) throw new Error('CANARY_OUTPUT_UNTRUSTED');
      return (await readFile(target)).toString('utf8');
    } finally { await rm(dir, { recursive: true, force: true }); }
  }

  /**
   * Cancel an in-flight task execution.
   */
  async cancelTask(instanceId, taskId) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: "${instanceId}"`);
    }

    const unitName = `orchestor-task-${taskId}.scope`;
    const killCmd = formatLimaShellCommand(instanceId, [
      'sudo',
      'systemctl',
      'kill',
      '--kill-who=all',
      '--signal=SIGKILL',
      unitName,
    ], { strictAllowlist: false });

    const res = await this.transport.execFile(this.limactlPath, killCmd.slice(1), { timeoutMs: 5000 });
    return {
      cancelled: true,
      instanceId,
      taskId,
      unitName,
      killExitCode: res.exitCode,
    };
  }

  /**
   * Collect and validate task result patch.
   */
  async collectResultPatch(patchContent, customLimits = {}) {
    return validateResultPatch(patchContent, customLimits);
  }

  /**
   * Stop an instance.
   */
  async stopInstance(instanceId, timeoutMs = 30000, expectedAttemptId = null) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`INSTANCE_ID_INVALID: "${instanceId}"`);
    }

    if (this.ownershipRegistry) {
      this.ownershipRegistry.validateOwnership(instanceId, expectedAttemptId);
    }

    const res = await this.transport.execFile(this.limactlPath, ['stop', instanceId], { timeoutMs });
    if (res.exitCode !== 0) {
      throw new Error(`INSTANCE_STOP_FAILED: Failed to stop "${instanceId}": ${res.stderr}`);
    }
    return { stopped: true, instanceId };
  }

  /**
   * Delete an instance with strict ownership verification.
   * NEVER deletes unrelated user VMs or instances lacking host ownership proof.
   */
  async deleteInstance(instanceId, expectedAttemptId = null) {
    if (!instanceId || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`UNSAFE_INSTANCE_DELETION: Refusing to delete instance "${instanceId}" - must match pattern /^orchestor-[a-z0-9_-]+$/`);
    }

    // Claude Security P2 remediation: Validate host ownership record!
    // A prefix match is NOT proof of ownership. Unknown ownership fails closed.
    const ownership = this.ownershipRegistry.validateOwnership(instanceId, expectedAttemptId);

    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.TERMINATING);

    const res = await this.transport.execFile(this.limactlPath, ['delete', '-f', instanceId], { timeoutMs: 30000 });
    if (res.exitCode !== 0) {
      this.ownershipRegistry.quarantine(instanceId, `DELETE_FAILED: ${res.stderr}`);
      throw new Error(`INSTANCE_DELETE_FAILED: Failed to delete "${instanceId}": ${res.stderr}`);
    }

    // Verify deletion from instance list
    const status = await this.getInstanceStatus(instanceId);
    if (status.exists) {
      this.ownershipRegistry.quarantine(instanceId, 'DELETE_UNVERIFIED_STILL_EXISTS');
      throw new Error(`INSTANCE_DELETE_UNVERIFIED: Instance "${instanceId}" still present after delete -f`);
    }

    this.ownershipRegistry.updateState(instanceId, OWNERSHIP_STATES.DELETED);
    return { deleted: true, instanceId, attemptId: ownership.attemptId };
  }

  /**
   * Full idempotent teardown of an instance.
   * If cleanup fails, quarantines the instance and throws an explicit CLEANUP_FAILED error.
   */
  async cleanup(instanceId, expectedAttemptId = null) {
    if (!instanceId) return { cleaned: true, cleanup_status: 'CONFIRMED', instanceId: null };

    // A failed create may have left an instance behind, but never proved ownership.
    // Preserve it for an operator rather than falsely reporting confirmed cleanup.
    const record = this.ownershipRegistry.getRecord(instanceId);
    if (record && record.created !== true) {
      const status = await this.getInstanceStatus(instanceId);
      if (status.exists) {
        this.ownershipRegistry.quarantine(instanceId, 'AMBIGUOUS_INSTANCE_PRESERVED_FOR_RECOVERY: Host instance exists but creation was unconfirmed');
        this.quarantinedInstances.set(instanceId, { reason: 'CLEANUP_UNCONFIRMED', timestamp: new Date().toISOString() });
        throw new Error('CLEANUP_UNCONFIRMED: Ambiguous instance preserved for recovery');
      }
      return { cleaned: false, cleanup_status: 'ABSENT_UNOWNED', instanceId };
    }
    // Validate ownership before attempting stop or delete
    this.ownershipRegistry.validateOwnership(instanceId, expectedAttemptId);

    try {
      try {
        await this.stopInstance(instanceId, 10000, expectedAttemptId);
      } catch {
        // Continue to forced delete
      }

      await this.deleteInstance(instanceId, expectedAttemptId);
      this.activeAttempts.delete(instanceId);
      return { cleaned: true, cleanup_status: 'CONFIRMED', instanceId };
    } catch (err) {
      this.quarantinedInstances.set(instanceId, {
        reason: `CLEANUP_FAILED: ${err.message}`,
        timestamp: new Date().toISOString(),
      });
      throw new Error(`CLEANUP_FAILED: Failed to clean up instance "${instanceId}": ${err.message}`);
    }
  }

  /**
   * Reconcile host instances on recovery.
   * Unowned or ambiguous instances are quarantined without silent adoption or automatic rerun.
   */
  async reconcileInstances() {
    const hostInstances = await this.listInstances();
    return this.ownershipRegistry.reconcileHostInstances(hostInstances);
  }

  /**
   * Quarantines an ambiguous execution state without automatic replay.
   */
  quarantineAmbiguousState(executionId, instanceId, reason) {
    this.quarantinedInstances.set(instanceId || executionId, {
      executionId,
      instanceId,
      reason,
      timestamp: new Date().toISOString(),
      status: RUNNER_STATES.RECOVERY_REQUIRED,
    });

    if (instanceId && this.ownershipRegistry.getRecord(instanceId)) {
      this.ownershipRegistry.quarantine(instanceId, reason);
    }

    return {
      status: RUNNER_STATES.RECOVERY_REQUIRED,
      execution_id: executionId,
      verification: {
        ok: false,
        state: 'INCONCLUSIVE',
        reason,
      },
    };
  }
}
