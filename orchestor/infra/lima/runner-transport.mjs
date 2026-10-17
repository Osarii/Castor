// ORCHESTOR M1-C.0 Command Transport Seam
// Provides injectable process execution for the Lima runner controller.
// Allows complete deterministic testability without requiring a live VM, QEMU, or sudo.

import { spawn } from 'node:child_process';
import { Buffer } from 'node:buffer';
import { writeFile } from 'node:fs/promises';

export const TRANSPORT_TYPES = {
  PRODUCTION: 'LIMA_QEMU_DISPOSABLE',
  FAKE_TEST: 'TESTED_WITH_FAKE_LIMA',
};

/**
 * Base transport interface.
 */
export class LimaTransport {
  constructor(type = TRANSPORT_TYPES.FAKE_TEST) {
    this.type = type;
  }

  getType() {
    return this.type;
  }

  /**
   * Execute a command with structured argv.
   * @param {string} executable Path or name of binary
   * @param {string[]} argv Array of arguments
   * @param {Object} [options]
   * @param {number} [options.timeoutMs=30000] Timeout in milliseconds
   * @param {number} [options.maxStdoutBytes=65536] Maximum stdout bytes before truncation
   * @param {number} [options.maxStderrBytes=32768] Maximum stderr bytes before truncation
   * @param {AbortSignal} [options.signal] Optional abort signal
   * @param {string} [options.cwd] Optional working directory
   * @param {Object} [options.env] Optional environment variables
   * @returns {Promise<{ exitCode: number, stdout: string, stderr: string, durationMs: number, timedOut: boolean, aborted: boolean }>}
   */
  async execFile(executable, argv, options = {}) {
    throw new Error('NOT_IMPLEMENTED: execFile must be implemented by subclass');
  }
}

/**
 * Production transport: executes real child processes with shell: false and bounded buffers.
 */
export class ProductionLimaTransport extends LimaTransport {
  constructor(options = {}) {
    super(TRANSPORT_TYPES.PRODUCTION);
    this.defaultTimeoutMs = options.defaultTimeoutMs ?? 60000;
    this.limactlPath = options.limactlPath ?? 'limactl';
  }

  async execFile(executable, argv, options = {}) {
    if (typeof executable !== 'string' || executable.trim() === '') {
      throw new Error('TRANSPORT_EXECUTABLE_INVALID: Executable must be a non-empty string');
    }
    if (!Array.isArray(argv)) {
      throw new Error('TRANSPORT_ARGV_INVALID: argv must be an array of strings');
    }

    const timeoutMs = options.timeoutMs ?? this.defaultTimeoutMs;
    const maxStdout = options.maxStdoutBytes ?? 65536;
    const maxStderr = options.maxStderrBytes ?? 32768;
    const signal = options.signal;

    const startEpoch = Date.now();

    return new Promise((resolve, reject) => {
      let timedOut = false;
      let aborted = false;
      let timeoutHandle = null;

      const stdoutChunks = [];
      const stderrChunks = [];
      let stdoutBytes = 0;
      let stderrBytes = 0;
      let stdoutTruncated = false;
      let stderrTruncated = false;

      let child;
      try {
        child = spawn(executable, argv, {
          shell: false,
          cwd: options.cwd,
          // The Lima boundary must never inherit ambient credentials or agent config.
          // Callers provide the complete, documented environment.
          env: options.env ?? { PATH: '/opt/local/bin:/usr/local/bin:/usr/bin:/bin', HOME: process.env.HOME ?? '/nonexistent', LANG: 'C' },
          signal,
        });
      } catch (err) {
        return reject(new Error(`TRANSPORT_SPAWN_FAILED: Failed to spawn "${executable}": ${err.message}`));
      }

      if (timeoutMs > 0) {
        timeoutHandle = setTimeout(() => {
          timedOut = true;
          try {
            child.kill('SIGTERM');
            setTimeout(() => {
              try { child.kill('SIGKILL'); } catch {}
            }, 2000).unref();
          } catch {}
        }, timeoutMs);
      }

      if (signal) {
        signal.addEventListener('abort', () => {
          aborted = true;
          try {
            child.kill('SIGTERM');
            setTimeout(() => {
              try { child.kill('SIGKILL'); } catch {}
            }, 1000).unref();
          } catch {}
        }, { once: true });
      }

      child.stdout.on('data', chunk => {
        if (stdoutBytes < maxStdout) {
          const remaining = maxStdout - stdoutBytes;
          const slice = chunk.subarray(0, remaining);
          stdoutChunks.push(slice);
          stdoutBytes += slice.length;
          if (chunk.length > remaining) {
            stdoutTruncated = true;
          }
        } else {
          stdoutTruncated = true;
        }
      });

      child.stderr.on('data', chunk => {
        if (stderrBytes < maxStderr) {
          const remaining = maxStderr - stderrBytes;
          const slice = chunk.subarray(0, remaining);
          stderrChunks.push(slice);
          stderrBytes += slice.length;
          if (chunk.length > remaining) {
            stderrTruncated = true;
          }
        } else {
          stderrTruncated = true;
        }
      });

      child.on('error', err => {
        if (timeoutHandle) clearTimeout(timeoutHandle);
        if (err.name === 'AbortError' || aborted) {
          return resolve({
            exitCode: 130,
            stdout: Buffer.concat(stdoutChunks).toString('utf8'),
            stderr: Buffer.concat(stderrChunks).toString('utf8') + '\n[ABORTED_BY_SIGNAL]',
            durationMs: Date.now() - startEpoch,
            timedOut: false,
            aborted: true,
          });
        }
        reject(err);
      });

      child.on('close', code => {
        if (timeoutHandle) clearTimeout(timeoutHandle);
        const durationMs = Date.now() - startEpoch;

        let stdout = Buffer.concat(stdoutChunks).toString('utf8');
        let stderr = Buffer.concat(stderrChunks).toString('utf8');

        if (stdoutTruncated) {
          stdout += `\n[ORCHESTOR: STDOUT TRUNCATED AT ${maxStdout} BYTES]`;
        }
        if (stderrTruncated) {
          stderr += `\n[ORCHESTOR: STDERR TRUNCATED AT ${maxStderr} BYTES]`;
        }

        resolve({
          exitCode: code ?? (timedOut ? 124 : (aborted ? 130 : 1)),
          stdout,
          stderr,
          durationMs,
          timedOut,
          aborted,
        });
      });
    });
  }
}

/**
 * FakeLimaTransport: Deterministic, scriptable transport for unit and integration testing.
 * Records all invocations and allows custom handlers or mock response maps.
 */
export class FakeLimaTransport extends LimaTransport {
  constructor(options = {}) {
    super(TRANSPORT_TYPES.FAKE_TEST);
    this.invocations = [];
    this.handlers = [];
    this.defaultExitCode = options.defaultExitCode ?? 0;
    this.defaultStdout = options.defaultStdout ?? '';
    this.defaultStderr = options.defaultStderr ?? '';
    this.taskStdout = options.taskStdout ?? 'ORCHESTOR_CANARY_V1\n';
    this.guestReceiptStdout = options.guestReceiptStdout;
    this.instances = new Map(); // instanceId -> { status, config, files }
  }

  getInvocations() {
    return [...this.invocations];
  }

  clearInvocations() {
    this.invocations = [];
  }

  /**
   * Register a custom handler for matching command invocations.
   * Handler signature: (executable, argv, options) => { exitCode, stdout, stderr, delayMs, timedOut, error } | null
   */
  addHandler(handler) {
    this.handlers.unshift(handler);
    return () => {
      const idx = this.handlers.indexOf(handler);
      if (idx !== -1) this.handlers.splice(idx, 1);
    };
  }

  async execFile(executable, argv, options = {}) {
    const invocation = {
      executable,
      argv: Object.freeze([...argv]),
      options: Object.freeze({ ...options }),
      timestamp: new Date().toISOString(),
    };
    this.invocations.push(invocation);

    // Check custom handlers first
    for (const handler of this.handlers) {
      const response = await handler(executable, argv, options);
      if (response !== null && response !== undefined) {
        if (response.error) {
          throw response.error;
        }
        if (response.delayMs) {
          await new Promise(r => setTimeout(r, response.delayMs));
        }
        return {
          exitCode: response.exitCode ?? 0,
          stdout: response.stdout ?? '',
          stderr: response.stderr ?? '',
          durationMs: response.durationMs ?? 5,
          timedOut: response.timedOut ?? false,
          aborted: response.aborted ?? false,
        };
      }
    }

    // Built-in emulation of Lima CLI commands
    const cmd = argv[0];

    // 0. limactl --version
    if (cmd === '--version' || cmd === '-v') {
      return { exitCode: 0, stdout: 'limactl version 2.2.1\n', stderr: '', durationMs: 2, timedOut: false, aborted: false };
    }

    // 1. limactl validate <path>
    if (cmd === 'validate') {
      const yamlPath = argv[1];
      if (!yamlPath) {
        return { exitCode: 1, stdout: '', stderr: 'FATA[0000] no file specified', durationMs: 2, timedOut: false, aborted: false };
      }
      return { exitCode: 0, stdout: `INFO[0000] \`${yamlPath}\`: OK\n`, stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }

    // 2. limactl list --json
    if (cmd === 'list') {
      const list = [];
      for (const [name, inst] of this.instances.entries()) {
        list.push({
          name,
          status: inst.status,
          dir: `/mock/lima/${name}`,
          arch: 'x86_64',
          vmType: 'qemu',
          cpus: 2,
          memory: 2684354560,
          disk: 10737418240,
        });
      }
      return {
        exitCode: 0,
        stdout: JSON.stringify(list),
        stderr: '',
        durationMs: 3,
        timedOut: false,
        aborted: false,
      };
    }

    // 3. limactl create --name=<name> ...
    if (cmd === 'create') {
      let name = null;
      for (const arg of argv) {
        if (arg.startsWith('--name=')) {
          name = arg.slice(7);
        }
      }
      if (!name) {
        return { exitCode: 1, stdout: '', stderr: 'FATA[0000] instance name missing', durationMs: 2, timedOut: false, aborted: false };
      }
      if (this.instances.has(name)) {
        return { exitCode: 1, stdout: '', stderr: `FATA[0000] instance "${name}" already exists`, durationMs: 2, timedOut: false, aborted: false };
      }
      this.instances.set(name, { status: 'Stopped', files: new Map() });
      return { exitCode: 0, stdout: `INFO[0000] Created instance "${name}"\n`, stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }

    // 4. limactl start [--tty=false] <name>
    if (cmd === 'start') {
      let name = argv[argv.length - 1];
      for (const arg of argv) {
        if (arg.startsWith('--name=')) {
          name = arg.slice(7);
        }
      }
      let inst = this.instances.get(name);
      if (!inst) {
        // Automatically create and start if passing template path
        inst = { status: 'Stopped', files: new Map() };
        this.instances.set(name, inst);
      }
      inst.status = 'Running';
      return { exitCode: 0, stdout: `INFO[0000] READY. Instance "${name}" started.\n`, stderr: '', durationMs: 10, timedOut: false, aborted: false };
    }

    // 5. limactl shell [--workdir <dir>] <name> <argv...>
    if (cmd === 'shell') {
      let idx = 1;
      let workdir = null;
      if (argv[idx] === '--workdir') {
        workdir = argv[idx + 1];
        idx += 2;
      }
      const instanceId = argv[idx];
      idx += 1;
      const guestArgv = argv.slice(idx);

      const inst = this.instances.get(instanceId);
      if (!inst) {
        return { exitCode: 1, stdout: '', stderr: `FATA[0000] instance "${instanceId}" does not exist`, durationMs: 2, timedOut: false, aborted: false };
      }
      if (inst.status !== 'Running') {
        return { exitCode: 1, stdout: '', stderr: `FATA[0000] instance "${instanceId}" is not running (status: ${inst.status})`, durationMs: 2, timedOut: false, aborted: false };
      }

      // Guest readiness probe emulation
      if (guestArgv[0] === 'systemctl' && guestArgv[1] === 'is-system-running') {
        return { exitCode: 0, stdout: 'running\n', stderr: '', durationMs: 2, timedOut: false, aborted: false };
      }

      // Guest supervisor invocation emulation
      if (guestArgv.some(a => String(a).includes('guest-supervisor.sh'))) {
        const supervisorIndex = guestArgv.findIndex(a => String(a).includes('guest-supervisor.sh'));
        const taskIdArg = guestArgv[supervisorIndex + 1] ?? 'task-mock';
        const isCanary = guestArgv.some(a => String(a).includes('canary-v1.js') || String(a).includes('ORCHESTOR_CANARY_V1'));
        const taskStdout = isCanary ? this.taskStdout : 'M1_BENIGN_TASK_VERIFIED\n';
        inst.files.set(`/tmp/orchestor-task-${taskIdArg}.stdout`, taskStdout);

        const receipt = {
          task_id: taskIdArg,
          unit_name: `orchestor-task-${taskIdArg}.scope`,
          status: 'COMPLETED',
          error_code: 'NONE',
          exit_code: 0,
          stderr: '',
          started_at: new Date().toISOString(),
          ended_at: new Date().toISOString(),
          duration_ms: 25,
          cgroup_containment: 'VERIFIED_AT_RUNTIME',
          cgroup_cleanup_attempted: true,
        };
        if (this.guestReceiptStdout !== undefined) receipt.stdout = this.guestReceiptStdout;
        return {
          exitCode: 0,
          stdout: JSON.stringify(receipt, null, 2) + '\n',
          stderr: `Running scope as unit: orchestor-task-${taskIdArg}.scope\n`,
          durationMs: 15,
          timedOut: false,
          aborted: false,
        };
      }

      // Default shell response
      return {
        exitCode: this.defaultExitCode,
        stdout: this.defaultStdout || 'MOCK_SHELL_OK\n',
        stderr: this.defaultStderr,
        durationMs: 5,
        timedOut: false,
        aborted: false,
      };
    }

    // 6. limactl copy <src> <dst>
    if (cmd === 'copy') {
      const source = argv[1], target = argv[2];
      const separator = typeof source === 'string' && source.indexOf(':');
      if (separator > 0 && typeof target === 'string') {
        const instance = this.instances.get(source.slice(0, separator)); const file = instance?.files?.get(source.slice(separator + 1));
        if (file === undefined) return { exitCode: 1, stdout: '', stderr: 'missing guest file', durationMs: 5, timedOut: false, aborted: false };
        await writeFile(target, file);
      }
      return { exitCode: 0, stdout: '', stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }

    // 7. limactl stop <name>
    if (cmd === 'stop') {
      const name = argv[argv.length - 1];
      const inst = this.instances.get(name);
      if (inst) {
        inst.status = 'Stopped';
      }
      return { exitCode: 0, stdout: `INFO[0000] Instance "${name}" stopped.\n`, stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }

    // 8. limactl delete [-f] <name>
    if (cmd === 'delete') {
      const name = argv[argv.length - 1];
      this.instances.delete(name);
      return { exitCode: 0, stdout: `INFO[0000] Deleted "${name}"\n`, stderr: '', durationMs: 5, timedOut: false, aborted: false };
    }

    return {
      exitCode: this.defaultExitCode,
      stdout: this.defaultStdout,
      stderr: this.defaultStderr,
      durationMs: 2,
      timedOut: false,
      aborted: false,
    };
  }
}
