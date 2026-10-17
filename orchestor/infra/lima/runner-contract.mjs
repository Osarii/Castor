// ORCHESTOR M1-A Disposable Linux Task Runner Adapter & Contract
// Host-side controller governing Lima instance lifecycle, state machine, and command bounds.
// Strictly isolated: Real provider invocations (Codex/Claude) are forbidden in this phase.
import { randomBytes } from 'node:crypto';
import { closeSync, constants, existsSync, fsyncSync, lstatSync, mkdirSync, openSync, readFileSync, renameSync, unlinkSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';

const executionIdentityIsValid = (executionId, sessionId, taskId) => {
  const parts = executionId?.split(':');
  return parts?.length === 3 && parts[0] === sessionId && parts[1] === taskId && /^[1-9][0-9]*$/.test(parts[2]);
};

export const RUNNER_STATES = {
  INITIALIZING: 'INITIALIZING',
  TRANSFERRING_IN: 'TRANSFERRING_IN',
  READY: 'READY',
  RUNNING: 'RUNNING',
  VERIFYING: 'VERIFYING',
  COLLECTING_OUT: 'COLLECTING_OUT',
  COMPLETED: 'COMPLETED',
  FAILED: 'FAILED',
  CANCELLED: 'CANCELLED',
  TIMED_OUT: 'TIMED_OUT',
  RECOVERY_REQUIRED: 'RECOVERY_REQUIRED',
};

export const TERMINAL_STATES = new Set([
  RUNNER_STATES.COMPLETED,
  RUNNER_STATES.FAILED,
  RUNNER_STATES.CANCELLED,
  RUNNER_STATES.TIMED_OUT,
  RUNNER_STATES.RECOVERY_REQUIRED,
]);

const ALLOWED_STATE_TRANSITIONS = {
  [RUNNER_STATES.INITIALIZING]: new Set([
    RUNNER_STATES.TRANSFERRING_IN,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
  [RUNNER_STATES.TRANSFERRING_IN]: new Set([
    RUNNER_STATES.READY,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
  [RUNNER_STATES.READY]: new Set([
    RUNNER_STATES.RUNNING,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
  [RUNNER_STATES.RUNNING]: new Set([
    RUNNER_STATES.VERIFYING,
    RUNNER_STATES.COLLECTING_OUT,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.TIMED_OUT,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
  [RUNNER_STATES.VERIFYING]: new Set([
    RUNNER_STATES.COLLECTING_OUT,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.TIMED_OUT,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
  [RUNNER_STATES.COLLECTING_OUT]: new Set([
    RUNNER_STATES.COMPLETED,
    RUNNER_STATES.FAILED,
    RUNNER_STATES.CANCELLED,
    RUNNER_STATES.RECOVERY_REQUIRED,
  ]),
};

// Strict allowlist of benign binaries for M1-A testing.
// Real AI provider executables, arbitrary shell interpreters, and network downloaders are explicitly refused.
export const BENIGN_COMMAND_ALLOWLIST = new Set([
  'echo',
  '/bin/echo',
  'node',
  '/usr/bin/node',
  'git',
  '/usr/bin/git',
  'pwd',
  '/bin/pwd',
  'whoami',
  '/usr/bin/whoami',
  'true',
  '/bin/true',
  'false',
  '/bin/false',
]);

const FORBIDDEN_COMMAND_PATTERNS = [
  /codex/i,
  /claude/i,
  /bash\s+-c/i,
  /sh\s+-c/i,
  /curl/i,
  /wget/i,
  /nc\b/i,
  /netcat/i,
  /python/i,
  /eval/i,
  /;\s*/,
  /\|\s*/,
  />\s*/,
  /<\s*/,
];

export function validateRunnerConfig(config) {
  if (!config || typeof config !== 'object') {
    throw new Error('CONFIG_INVALID: Configuration must be a non-null object');
  }

  const { instanceId, taskId, cpus = 2, memoryMb = 2560, timeoutMs = 30000, maxStdoutBytes = 65536, maxStderrBytes = 32768 } = config;

  if (!instanceId || typeof instanceId !== 'string' || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
    throw new Error(`INSTANCE_ID_INVALID: instanceId must match pattern /^orchestor-[a-z0-9_-]+$/, got "${instanceId}"`);
  }

  if (!taskId || typeof taskId !== 'string' || !/^[a-zA-Z0-9_-]+$/.test(taskId)) {
    throw new Error(`TASK_ID_INVALID: taskId must match pattern /^[a-zA-Z0-9_-]+$/, got "${taskId}"`);
  }

  if (!Number.isInteger(cpus) || cpus < 1 || cpus > 4) {
    throw new Error(`CPU_CONFIG_INVALID: cpus must be an integer between 1 and 4, got ${cpus}`);
  }

  if (!Number.isInteger(memoryMb) || memoryMb < 1024 || memoryMb > 3072) {
    throw new Error(`MEMORY_LIMIT_EXCEEDED: memoryMb must be between 1024 and 3072 MiB for 16 GB host safety, got ${memoryMb}`);
  }

  if (!Number.isInteger(timeoutMs) || timeoutMs < 1000 || timeoutMs > 600000) {
    throw new Error(`TIMEOUT_CONFIG_INVALID: timeoutMs must be between 1000 and 600000 ms, got ${timeoutMs}`);
  }

  if (!Number.isInteger(maxStdoutBytes) || maxStdoutBytes < 1024 || maxStdoutBytes > 1048576) {
    throw new Error(`STDOUT_LIMIT_INVALID: maxStdoutBytes must be between 1024 and 1048576, got ${maxStdoutBytes}`);
  }

  if (!Number.isInteger(maxStderrBytes) || maxStderrBytes < 1024 || maxStderrBytes > 1048576) {
    throw new Error(`STDERR_LIMIT_INVALID: maxStderrBytes must be between 1024 and 1048576, got ${maxStderrBytes}`);
  }

  return {
    instanceId,
    taskId,
    cpus,
    memoryMb,
    timeoutMs,
    maxStdoutBytes,
    maxStderrBytes,
  };
}

export function validateCommand(argv) {
  if (!Array.isArray(argv) || argv.length === 0) {
    throw new Error('COMMAND_EMPTY: Command argv must be a non-empty array of strings');
  }

  for (const arg of argv) {
    if (typeof arg !== 'string') {
      throw new Error(`ARG_TYPE_INVALID: Every command argument must be a string, got ${typeof arg}`);
    }
  }

  const binary = argv[0];
  if (!BENIGN_COMMAND_ALLOWLIST.has(binary)) {
    throw new Error(`UNSAFE_COMMAND_REJECTED: Executable "${binary}" is not in the M1-A benign command allowlist. Real provider execution is strictly forbidden in this phase.`);
  }

  const fullCommandString = argv.join(' ');
  for (const pattern of FORBIDDEN_COMMAND_PATTERNS) {
    if (pattern.test(fullCommandString)) {
      throw new Error(`UNSAFE_COMMAND_REJECTED: Command line matches forbidden pattern "${pattern}": "${fullCommandString}"`);
    }
  }

  return Object.freeze([...argv]);
}

// Strict Canary Execution Policy (Claude Security P4 remediation)
// For canary validation, ONLY the immutable canonical fixture is permitted.
// Arbitrary node -e expressions, user scripts, shell pipelines, and unapproved arguments are rejected.
export const CANARY_PAYLOAD_ID = 'ORCHESTOR_CANARY_V1';
export const CANARY_FIXTURE_PATH = '/tmp/orchestor-canary-v1.js';

export function validateCanaryCommand(argv) {
  if (!Array.isArray(argv) || argv.length === 0) {
    throw new Error('COMMAND_POLICY_VIOLATION: Canary command argv must be a non-empty array of strings');
  }

  // Exact binary must be node
  const binary = argv[0];
  if (binary !== 'node' && binary !== '/usr/bin/node' && binary !== '/bin/node') {
    throw new Error(`COMMAND_POLICY_VIOLATION: Canary requires Node runtime, got "${binary}"`);
  }

  // Must have exactly 2 elements: [binary, CANARY_FIXTURE_PATH]
  if (argv.length !== 2) {
    throw new Error(`COMMAND_POLICY_VIOLATION: Canary command must have exactly 2 arguments [node, fixturePath], got ${argv.length} arguments`);
  }

  // Must reference exact fixture path
  if (argv[1] !== CANARY_FIXTURE_PATH) {
    throw new Error(`COMMAND_POLICY_VIOLATION: Canary command target must be "${CANARY_FIXTURE_PATH}", got "${argv[1]}"`);
  }

  // Strictly reject any -e, --eval, or subshell arguments
  for (const arg of argv) {
    if (arg === '-e' || arg === '--eval' || arg.includes(';') || arg.includes('|') || arg.includes('&')) {
      throw new Error(`COMMAND_POLICY_VIOLATION: Arbitrary script execution or shell metacharacters forbidden in canary: "${arg}"`);
    }
  }

  return Object.freeze([...argv]);
}

// Host-Controlled VM Ownership Registry (Claude Security P2 & B4 remediation)
// Enforces that instance existence and name prefix do NOT equate to ownership proof.
// Deletion and lifecycle operations require validated cryptographic ownership binding.
export const OWNERSHIP_STATES = Object.freeze({
  RECORDED: 'RECORDED',
  ALLOCATING: 'ALLOCATING',
  ALLOCATED: 'ALLOCATED',
  STARTING: 'STARTING',
  RUNNING: 'RUNNING',
  TERMINATING: 'TERMINATING',
  DELETED: 'DELETED',
  QUARANTINED: 'QUARANTINED',
});

export class VmOwnershipRegistry {
  constructor({ statePath } = {}) {
    this.records = new Map(); // instanceId -> record
    this.quarantined = new Map(); // instanceId -> quarantineRecord
    this.statePath = statePath;
    this.lockFd = null;
    if (statePath && existsSync(statePath)) {
      const state = lstatSync(statePath); if (!state.isFile() || state.isSymbolicLink()) throw new Error('LEDGER_UNSAFE_PATH');
      const saved = JSON.parse(readFileSync(statePath, 'utf8'));
      if (!saved || !Array.isArray(saved.records) || !Array.isArray(saved.quarantined)) throw new Error('LEDGER_SCHEMA_INVALID');
      for (const record of saved.records) { if (!record?.instanceId || !Object.values(OWNERSHIP_STATES).includes(record.lifecycleState) || typeof record.created !== 'boolean') throw new Error('LEDGER_SCHEMA_INVALID'); this.records.set(record.instanceId, record); }
      for (const record of saved.quarantined) { if (!record?.instanceId || typeof record.reason !== 'string') throw new Error('LEDGER_SCHEMA_INVALID'); this.quarantined.set(record.instanceId, record); }
    }
  }

  acquireExclusiveLock() {
    if (!this.statePath || this.lockFd !== null) return;
    const dir = dirname(this.statePath); mkdirSync(dir, { recursive: true, mode: 0o700 });
    const info = lstatSync(dir); if (!info.isDirectory() || info.isSymbolicLink() || (info.mode & 0o077)) throw new Error('LEDGER_DIRECTORY_UNSAFE');
    const lock = `${this.statePath}.lock`;
    try { this.lockFd = openSync(lock, constants.O_RDWR | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, 0o600); fsyncSync(this.lockFd); }
    catch { throw new Error('LEDGER_LOCK_UNAVAILABLE'); }
    const next = `${this.statePath}.next`;
    if (existsSync(next)) { const stale = lstatSync(next); if (!stale.isFile() || stale.isSymbolicLink()) throw new Error('LEDGER_UNSAFE_PATH'); unlinkSync(next); }
  }

  close() { if (this.lockFd !== null) { closeSync(this.lockFd); unlinkSync(`${this.statePath}.lock`); this.lockFd = null; } }

  persist() {
    if (!this.statePath) return;
    this.acquireExclusiveLock();
    const next = `${this.statePath}.next`;
    const fd = openSync(next, constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL | constants.O_NOFOLLOW, 0o600);
    try { writeFileSync(fd, JSON.stringify({ records: [...this.records.values()], quarantined: [...this.quarantined.values()] })); fsyncSync(fd); } finally { closeSync(fd); }
    renameSync(next, this.statePath);
    const dir = openSync(dirname(this.statePath), 'r'); try { fsyncSync(dir); } finally { closeSync(dir); }
  }

  registerAttempt({ sessionId, planSha, taskId, attemptId, instanceId }) {
    if (!sessionId || typeof sessionId !== 'string') {
      throw new Error('OWNERSHIP_PARAM_INVALID: sessionId required');
    }
    if (!planSha || typeof planSha !== 'string' || !/^[0-9a-f]{64}$/i.test(planSha)) {
      throw new Error('OWNERSHIP_PARAM_INVALID: planSha must be 64-char hex string');
    }
    if (!taskId || typeof taskId !== 'string') {
      throw new Error('OWNERSHIP_PARAM_INVALID: taskId required');
    }
    if (!attemptId || typeof attemptId !== 'string') {
      throw new Error('OWNERSHIP_PARAM_INVALID: attemptId required');
    }
    if (!executionIdentityIsValid(attemptId, sessionId, taskId)) {
      throw new Error('OWNERSHIP_PARAM_INVALID: attemptId must match sessionId:taskId:attempt');
    }
    if (!instanceId || typeof instanceId !== 'string' || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
      throw new Error(`OWNERSHIP_PARAM_INVALID: instanceId must match pattern /^orchestor-[a-z0-9_-]+$/, got "${instanceId}"`);
    }

    if (this.records.has(instanceId)) {
      const prior = this.records.get(instanceId);
      if (prior.lifecycleState !== OWNERSHIP_STATES.DELETED) {
        throw new Error(`OWNERSHIP_COLLISION: Instance "${instanceId}" already registered under attempt "${prior.attemptId}"`);
      }
    }

    const creationToken = randomBytes(32).toString('hex');
    const record = {
      instanceId,
      sessionId,
      planSha,
      taskId,
      attemptId,
      creationToken,
      created: false,
      lifecycleState: OWNERSHIP_STATES.RECORDED,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };

    this.records.set(instanceId, record);
    this.persist();
    return Object.freeze({ ...record });
  }

  getRecord(instanceId) {
    return this.records.get(instanceId) ? { ...this.records.get(instanceId) } : null;
  }

  validateOwnership(instanceId, expectedAttemptId = null) {
    if (!instanceId || typeof instanceId !== 'string') {
      throw new Error('OWNERSHIP_CHECK_FAILED: instanceId must be a valid string');
    }

    if (this.quarantined.has(instanceId)) {
      const q = this.quarantined.get(instanceId);
      throw new Error(`OWNERSHIP_QUARANTINED: Instance "${instanceId}" is quarantined: ${q.reason}`);
    }

    const record = this.records.get(instanceId);
    if (!record) {
      throw new Error(`OWNERSHIP_NOT_PROVEN: Instance "${instanceId}" has no registered host ownership record. Deletion or modification is strictly forbidden.`);
    }

    if (expectedAttemptId && record.attemptId !== expectedAttemptId) {
      throw new Error(`OWNERSHIP_ATTEMPT_MISMATCH: Instance "${instanceId}" is owned by attempt "${record.attemptId}", expected "${expectedAttemptId}". Operation refused.`);
    }

    if (record.lifecycleState === OWNERSHIP_STATES.QUARANTINED) {
      throw new Error(`OWNERSHIP_QUARANTINED: Instance "${instanceId}" is marked as quarantined in ownership record.`);
    }

    if (record.created !== true) {
      throw new Error(`OWNERSHIP_CREATION_UNVERIFIED: Instance "${instanceId}" creation was not confirmed (created !== true). Deletion or modification refused.`);
    }

    return Object.freeze({ ...record });
  }

  updateState(instanceId, nextState, details = {}) {
    const record = this.records.get(instanceId);
    if (!record) {
      throw new Error(`OWNERSHIP_RECORD_MISSING: Cannot update state for unknown instance "${instanceId}"`);
    }

    if (record.lifecycleState === OWNERSHIP_STATES.QUARANTINED && nextState !== OWNERSHIP_STATES.QUARANTINED) {
      throw new Error(`OWNERSHIP_QUARANTINE_LOCKED: Cannot transition quarantined instance "${instanceId}" to "${nextState}"`);
    }

    record.lifecycleState = nextState;
    record.updatedAt = new Date().toISOString();
    Object.assign(record, details);
    this.persist();
    return Object.freeze({ ...record });
  }

  quarantine(instanceId, reason) {
    const record = this.records.get(instanceId) || {
      instanceId,
      lifecycleState: OWNERSHIP_STATES.QUARANTINED,
      createdAt: new Date().toISOString(),
    };

    record.lifecycleState = OWNERSHIP_STATES.QUARANTINED;
    record.quarantineReason = reason;
    record.updatedAt = new Date().toISOString();
    this.records.set(instanceId, record);

    this.quarantined.set(instanceId, {
      instanceId,
      reason,
      timestamp: new Date().toISOString(),
    });
    this.persist();

    return Object.freeze({ ...record });
  }

  isQuarantined(instanceId) {
    if (!instanceId || typeof instanceId !== 'string') return false;
    return this.quarantined.has(instanceId) || this.records.get(instanceId)?.lifecycleState === OWNERSHIP_STATES.QUARANTINED;
  }

  /**
   * Reconcile host instances against ownership records on startup/recovery.
   * Never automatically deletes unowned instances. Never silently adopts VMs.
   * Interrupted in-flight instances fail closed to QUARANTINED.
   */
  reconcileHostInstances(hostInstances) {
    if (!Array.isArray(hostInstances)) {
      throw new Error('RECONCILIATION_INVALID: hostInstances must be an array of instance objects');
    }

    const unownedInstances = [];
    const interruptedAttempts = [];

    const hostNames = new Set();
    for (const hostInst of hostInstances) {
      const name = hostInst?.name;
      if (!name) continue;
      hostNames.add(name);

      // Only check orchestor-prefixed instances
      if (name.startsWith('orchestor-')) {
        const record = this.records.get(name);
        if (!record) {
          // Unowned instance discovered on host: quarantine it, NEVER delete automatically
          this.quarantine(name, 'AMBIGUOUS_UNOWNED_HOST_INSTANCE: Found on host without registered ownership');
          unownedInstances.push(name);
        } else if (
          record.lifecycleState === OWNERSHIP_STATES.RECORDED ||
          record.lifecycleState === OWNERSHIP_STATES.ALLOCATING ||
          record.lifecycleState === OWNERSHIP_STATES.ALLOCATED ||
          record.lifecycleState === OWNERSHIP_STATES.STARTING ||
          record.lifecycleState === OWNERSHIP_STATES.RUNNING ||
          record.lifecycleState === OWNERSHIP_STATES.TERMINATING ||
          record.lifecycleState === OWNERSHIP_STATES.DELETED
        ) {
          // Interrupted attempt: quarantine it, mark recovery required, NEVER auto-adopt or auto-rerun
          const priorState = record.lifecycleState;
          this.quarantine(name, `INTERRUPTED_CRASH: Host restarted while instance was in state "${priorState}"`);
          interruptedAttempts.push({ instanceId: name, attemptId: record.attemptId, priorState });
        }
      }
    }

    // Missing inventory is not proof that an interrupted side effect did not occur.
    for (const record of this.records.values()) {
      if (!hostNames.has(record.instanceId) && [OWNERSHIP_STATES.RECORDED, OWNERSHIP_STATES.ALLOCATING, OWNERSHIP_STATES.ALLOCATED, OWNERSHIP_STATES.STARTING, OWNERSHIP_STATES.RUNNING, OWNERSHIP_STATES.TERMINATING].includes(record.lifecycleState)) {
        const priorState = record.lifecycleState;
        this.quarantine(record.instanceId, `INTERRUPTED_MISSING_FROM_INVENTORY: state "${priorState}" requires operator recovery`);
        interruptedAttempts.push({ instanceId: record.instanceId, attemptId: record.attemptId, priorState });
      }
    }

    return Object.freeze({
      reconciled: true,
      totalHostInstances: hostInstances.length,
      unownedCount: unownedInstances.length,
      unownedInstances: Object.freeze(unownedInstances),
      interruptedCount: interruptedAttempts.length,
      interruptedAttempts: Object.freeze(interruptedAttempts),
    });
  }
}


export function boundOutput(textOrBuffer, maxBytes) {
  if (!textOrBuffer) return '';
  const str = typeof textOrBuffer === 'string' ? textOrBuffer : textOrBuffer.toString('utf8');
  const buf = Buffer.from(str, 'utf8');
  if (buf.length <= maxBytes) {
    return str;
  }

  const truncated = buf.subarray(0, maxBytes).toString('utf8');
  return `${truncated}\n[ORCHESTOR: OUTPUT TRUNCATED AT ${maxBytes} BYTES]`;
}

/**
 * Format a documented `limactl shell` command invocation.
 * Replaces any undocumented `limactl exec` usage.
 * @param {string} instanceId Lima instance name (must match /^orchestor-[a-z0-9_-]+$/)
 * @param {string[]} argv Structured array of command arguments
 * @param {Object} [options]
 * @param {string} [options.workdir] Optional working directory inside guest
 * @param {boolean} [options.strictAllowlist=true] If true, validates argv against benign allowlist
 */
export function formatLimaShellCommand(instanceId, argv, options = {}) {
  if (!instanceId || typeof instanceId !== 'string' || !/^orchestor-[a-z0-9_-]+$/.test(instanceId)) {
    throw new Error(`INSTANCE_ID_INVALID: instanceId must match pattern /^orchestor-[a-z0-9_-]+$/, got "${instanceId}"`);
  }

  if (typeof argv === 'string') {
    throw new Error('COMMAND_STRING_REJECTED: Commands must be provided as structured argv array of strings, not a shell string');
  }

  if (!Array.isArray(argv) || argv.length === 0) {
    throw new Error('COMMAND_EMPTY: Command argv must be a non-empty array of strings');
  }

  const validatedArgv = options.strictAllowlist === false ? [...argv] : validateCommand(argv);

  const cmd = ['limactl', 'shell'];
  if (options.workdir) {
    if (typeof options.workdir !== 'string' || options.workdir.trim() === '') {
      throw new Error('WORKDIR_INVALID: workdir must be a non-empty string');
    }
    cmd.push('--workdir', options.workdir);
  }

  cmd.push(instanceId);
  cmd.push(...validatedArgv);

  return Object.freeze(cmd);
}

/**
 * Format a documented `limactl copy` command for host-guest file transfer.
 * @param {string} source Local file path or <instance>:<guest-path>
 * @param {string} target Destination path or <instance>:<guest-path>
 */
export function formatLimaCopyCommand(source, target) {
  if (!source || typeof source !== 'string' || source.trim() === '') {
    throw new Error('COPY_SOURCE_INVALID: Source path must be a non-empty string');
  }
  if (!target || typeof target !== 'string' || target.trim() === '') {
    throw new Error('COPY_TARGET_INVALID: Target path must be a non-empty string');
  }

  return Object.freeze(['limactl', 'copy', source, target]);
}

/**
 * Parse output from `limactl list --json` (handles single JSON, JSON lines, or JSON array).
 * @param {string} outputText Raw stdout from `limactl list --json`
 * @returns {Array<Object>} List of parsed instance objects
 */
export function parseLimaListJson(outputText) {
  if (typeof outputText !== 'string' || outputText.trim() === '') {
    return [];
  }

  const trimmed = outputText.trim();
  // Handle JSON array format
  if (trimmed.startsWith('[')) {
    try {
      const parsed = JSON.parse(trimmed);
      return Array.isArray(parsed) ? parsed : [parsed];
    } catch {
      throw new Error('LIMA_LIST_PARSE_ERROR: Failed to parse JSON array from limactl list');
    }
  }

  // Handle newline-delimited JSON objects
  const lines = trimmed.split('\n').map(l => l.trim()).filter(Boolean);
  const instances = [];
  for (const line of lines) {
    try {
      instances.push(JSON.parse(line));
    } catch {
      throw new Error(`LIMA_LIST_PARSE_ERROR: Failed to parse line as JSON: "${line}"`);
    }
  }

  return instances;
}

/**
 * Verify actual instance status from parsed instance data.
 * Does not assume instance creation or deletion is successful without verification.
 * @param {Array<Object>|Object} instanceData List of instances or single instance
 * @param {string} instanceId Target instance ID
 * @param {string} [expectedStatus='Running'] Expected status string (e.g. 'Running', 'Stopped')
 */
export function verifyInstanceStatus(instanceData, instanceId, expectedStatus = 'Running') {
  if (!instanceId || typeof instanceId !== 'string') {
    throw new Error('INSTANCE_ID_INVALID: instanceId must be a valid string');
  }

  const instances = Array.isArray(instanceData) ? instanceData : [instanceData];
  const instance = instances.find(inst => inst && inst.name === instanceId);

  if (!instance) {
    if (expectedStatus === 'DELETED') {
      return { verified: true, instanceId, status: 'DELETED' };
    }
    throw new Error(`INSTANCE_NOT_FOUND: Instance "${instanceId}" was not found in limactl list output`);
  }

  const actualStatus = instance.status;
  if (actualStatus !== expectedStatus) {
    throw new Error(`INSTANCE_STATUS_MISMATCH: Instance "${instanceId}" has status "${actualStatus}", expected "${expectedStatus}"`);
  }

  return {
    verified: true,
    instanceId,
    status: actualStatus,
    vmType: instance.vmType,
    arch: instance.arch,
  };
}

export class RunnerStateMachine {
  constructor(initialState = RUNNER_STATES.INITIALIZING) {
    this.currentState = initialState;
    this.history = [{ state: initialState, timestamp: new Date().toISOString(), reason: 'Initial state' }];
  }

  getState() {
    return this.currentState;
  }

  isTerminal() {
    return TERMINAL_STATES.has(this.currentState);
  }

  transitionTo(nextState, reason = '') {
    if (this.isTerminal()) {
      throw new Error(`TERMINAL_STATE_IMMUTABLE: Cannot transition from terminal state "${this.currentState}" to "${nextState}"`);
    }

    const allowed = ALLOWED_STATE_TRANSITIONS[this.currentState];
    if (!allowed || !allowed.has(nextState)) {
      throw new Error(`INVALID_STATE_TRANSITION: Transition from "${this.currentState}" to "${nextState}" is forbidden`);
    }

    this.currentState = nextState;
    this.history.push({ state: nextState, timestamp: new Date().toISOString(), reason });
    return this.currentState;
  }

  getHistory() {
    return [...this.history];
  }
}

export class LimaRunnerAdapter {
  constructor(config) {
    this.config = validateRunnerConfig(config);
    this.stateMachine = new RunnerStateMachine(RUNNER_STATES.INITIALIZING);
    this.cleanupCount = 0;
    this.cancelled = false;
    this.startedAt = null;
    this.completedAt = null;
  }

  getState() {
    return this.stateMachine.getState();
  }

  transitionTo(nextState, reason = '') {
    return this.stateMachine.transitionTo(nextState, reason);
  }

  requestCancel(reason = 'Operator cancellation requested') {
    if (this.stateMachine.isTerminal()) {
      return { cancelled: false, currentState: this.stateMachine.getState(), reason: 'Already in terminal state' };
    }
    this.cancelled = true;
    this.stateMachine.transitionTo(RUNNER_STATES.CANCELLED, reason);
    return { cancelled: true, currentState: RUNNER_STATES.CANCELLED, reason };
  }

  handleAmbiguousCrash(errorDetails) {
    if (this.stateMachine.isTerminal()) {
      return this.stateMachine.getState();
    }
    // Ambiguous crashes must fail closed to RECOVERY_REQUIRED. Never automatic retry.
    this.stateMachine.transitionTo(RUNNER_STATES.RECOVERY_REQUIRED, `Crash/Interruption: ${errorDetails}`);
    return RUNNER_STATES.RECOVERY_REQUIRED;
  }

  cleanup() {
    this.cleanupCount += 1;
    return {
      cleaned: true,
      instanceId: this.config.instanceId,
      taskId: this.config.taskId,
      finalState: this.stateMachine.getState(),
      cleanupInvocations: this.cleanupCount,
    };
  }
}
