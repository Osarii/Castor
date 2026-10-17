import { spawn } from 'node:child_process';
import { existsSync, lstatSync, realpathSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };
const OUTPUT_LIMIT = 64 * 1024;
function physical(path) { const absolute = resolve(path); if (!existsSync(absolute)) fail('CWD_ESCAPE'); for (let current = absolute;; current = dirname(current)) { if (lstatSync(current).isSymbolicLink()) fail('CWD_ESCAPE'); if (dirname(current) === current) break; } const canonical = realpathSync(absolute); if (canonical !== absolute) fail('CWD_ESCAPE'); return canonical; }
const inside = (root, target) => { const rel = relative(root, target); return !rel.startsWith('..') && !rel.includes(`..${process.sep}`); };

export async function runCommand(argv, { cwd, allowedRoot, timeoutMs, maxOutputBytes = OUTPUT_LIMIT, signal } = {}) {
  if (!Array.isArray(argv) || !argv.length || !argv.every(value => typeof value === 'string' && value)) fail('COMMAND');
  if (!Number.isInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 3_600_000 || !Number.isInteger(maxOutputBytes) || maxOutputBytes < 1 || maxOutputBytes > OUTPUT_LIMIT) fail('TIMEOUT');
  const root = physical(allowedRoot); const workdir = physical(cwd);
  if (!inside(root, workdir)) fail('CWD_ESCAPE');
  return await new Promise(resolveResult => {
    const child = spawn(argv[0], argv.slice(1), { cwd: workdir, shell: false, detached: process.platform !== 'win32', stdio: ['ignore', 'pipe', 'pipe'], env: { PATH: process.env.PATH ?? '/usr/bin:/bin', LANG: 'C', LC_ALL: 'C' } });
    let stdout = ''; let stderr = ''; let stdoutBytes = 0; let stderrBytes = 0; let timedOut = false; let cancelled = false; let outputLimited = false;
    const kill = signal => { try { process.platform === 'win32' ? child.kill(signal) : process.kill(-child.pid, signal); } catch {} };
    const timer = setTimeout(() => { timedOut = true; kill('SIGTERM'); setTimeout(() => kill('SIGKILL'), 100).unref(); }, timeoutMs);
    const limit = () => { if (!outputLimited) { outputLimited = true; kill('SIGTERM'); setTimeout(() => kill('SIGKILL'), 100).unref(); } };
    const cancel = () => { cancelled = true; kill('SIGTERM'); setTimeout(() => kill('SIGKILL'), 100).unref(); };
    if (signal?.aborted) cancel(); else signal?.addEventListener('abort', cancel, { once: true });
    child.stdout.on('data', chunk => { stdoutBytes += chunk.length; if (stdoutBytes <= maxOutputBytes) stdout += chunk; else limit(); });
    child.stderr.on('data', chunk => { stderrBytes += chunk.length; if (stderrBytes <= maxOutputBytes) stderr += chunk; else limit(); });
    child.on('close', (code, closeSignal) => { clearTimeout(timer); signal?.removeEventListener('abort', cancel); resolveResult({ outcome: outputLimited ? 'OUTPUT_LIMIT' : cancelled ? 'CANCELLED' : timedOut ? 'TIMED_OUT' : code === 0 ? 'COMPLETED' : 'FAILED', code, signal: closeSignal, stdout, stderr, stdout_bytes: stdoutBytes, stderr_bytes: stderrBytes }); });
    child.on('error', () => { clearTimeout(timer); signal?.removeEventListener('abort', cancel); resolveResult({ outcome: 'FAILED', code: null, signal: null, stdout, stderr, stdout_bytes: stdoutBytes, stderr_bytes: stderrBytes }); });
  });
}
