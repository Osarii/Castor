// Antigravity CLI (`agy`) provider for the live runner.
//
// Containment is enforced by the operating system, not by `agy --sandbox` (which only restricts its
// terminal). Every invocation runs under a sandbox-exec profile built here:
//  - exec allowlist: the pinned agy copy, system binaries, node/npm, agy's own helper directory.
//    Anything else (Serena and other MCP servers under ~/.local, uv, apps, cloudflared, ...) cannot start;
//    open/osascript/security/ssh-family/sudo/launchctl/crontab are denied explicitly.
//  - writes only to the agent worktree, agy's CLI state directory and a per-run temporary directory;
//    never to the pinned binary (no silent self-update) nor to ~/.gemini/config (shared with the IDE).
//  - reads denied for credentials of other tools, browser/app profiles, the IDE state and every other
//    project under the home directory; the agent worktree stays readable.
// The shared MCP configuration is NOT modified: agy still reads it, but its servers cannot be executed.
//
// Authentication (measured in MVP-REAL-001): agy reads its session from the login keychain by running
// /usr/bin/security and needs to write the per-user cache directory (DARWIN_USER_CACHE_DIR). Allowing
// /usr/bin/security lets every process in the sandbox query keychain items that trust that tool, so it
// is an explicit, operator-authorized option (`keychainCli`), off by default. Without it agy reports
// "Please sign in" and the run fails closed.
import { createHash } from 'node:crypto';
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, realpathSync, renameSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { basename, dirname, isAbsolute, join, resolve } from 'node:path';

export const AGY_VERSION = '1.5.6';
/** Google LLC Developer ID signed darwin-x64 build verified during AGY-CLI-001. */
export const AGY_EXPECTED_SHA256 = '8ae58fb7bee93357dc310c51319d32ca2b80699d381115df57534b585c8b9043';
export const AGY_SOURCE = join(homedir(), '.local/bin/agy');
export const SANDBOX_EXEC = '/usr/bin/sandbox-exec';
export const AGY_MODES = Object.freeze({ implementation: 'accept-edits', readOnly: 'plan' });
/** ORCHESTOR states an agy invocation can end in. */
export const AGY_STATES = Object.freeze(['RUNNING', 'COMPLETED', 'ERROR', 'WAITING', 'CANCELED', 'INTERRUPTED']);

const sha256File = path => createHash('sha256').update(readFileSync(path)).digest('hex');
const fail = (code, detail) => { const error = new Error(code); if (detail !== undefined) error.detail = detail; throw error; };
const absolute = (path, code) => { if (typeof path !== 'string' || !isAbsolute(path) || resolve(path) !== path || /["\\\x00-\x1f]/.test(path)) fail(code, path); return path; };

/**
 * Copies the verified agy build to a pinned location the agent can execute but never write, and
 * returns its path. A source or pinned copy with another digest is refused.
 */
export function pinAgyBinary({ source = AGY_SOURCE, pinnedDir, expectedSha256 = AGY_EXPECTED_SHA256 }) {
  absolute(pinnedDir, 'AGY_PIN_DIR');
  const pinned = join(pinnedDir, `agy-${expectedSha256.slice(0, 16)}`);
  if (!existsSync(pinned)) {
    if (sha256File(source) !== expectedSha256) fail('AGY_SOURCE_DIGEST_MISMATCH');
    mkdirSync(pinnedDir, { recursive: true, mode: 0o700 });
    const staging = `${pinned}.staging-${process.pid}`;
    copyFileSync(source, staging); chmodSync(staging, 0o555); renameSync(staging, pinned);
  }
  return verifyAgyBinary(pinned, expectedSha256);
}

/** Digest check before every invocation; returns the canonical path. */
export function verifyAgyBinary(path, expectedSha256 = AGY_EXPECTED_SHA256) {
  const real = realpathSync(path);
  const actual = sha256File(real);
  if (actual !== expectedSha256) fail('AGY_BINARY_DIGEST_MISMATCH', { expected: expectedSha256, actual });
  return real;
}

/** argv for one headless agy turn. The prompt is the only free text and is redacted in receipts. */
export function buildAgyArgv({ bin, prompt, mode, model = null, effort = null, timeoutSeconds }) {
  if (!Object.values(AGY_MODES).includes(mode)) fail('AGY_MODE_INVALID', mode);
  if (typeof prompt !== 'string' || !prompt.trim() || prompt.length > 60_000) fail('AGY_PROMPT_INVALID');
  if (!Number.isInteger(timeoutSeconds) || timeoutSeconds < 10 || timeoutSeconds > 3600) fail('AGY_TIMEOUT_INVALID');
  if (model !== null && !/^[a-z0-9][a-z0-9.-]{1,80}$/.test(model)) fail('AGY_MODEL_INVALID', model);
  if (effort !== null && !['low', 'medium', 'high', 'xhigh', 'max'].includes(effort)) fail('AGY_EFFORT_INVALID', effort);
  return [bin, '-p', prompt, '--output-format', 'stream-json', '--mode', mode, '--sandbox', '--disable-slash-commands',
    '--print-timeout', `${timeoutSeconds}s`, ...(model ? ['--model', model] : []), ...(effort ? ['--effort', effort] : [])];
}
export const AGY_PROMPT_INDEX = 2;

const q = path => JSON.stringify(absolute(path, 'AGY_PROFILE_PATH'));
/** Programs an agent may never start, even though they live in an allowed system directory. */
const DENIED_PROGRAMS = ['/usr/bin/open', '/usr/bin/osascript', '/usr/bin/security', '/usr/bin/ssh', '/usr/bin/scp', '/usr/bin/sftp', '/usr/bin/ssh-agent',
  '/usr/bin/sudo', '/usr/bin/su', '/bin/launchctl', '/usr/bin/crontab', '/usr/bin/defaults', '/usr/bin/screencapture', '/usr/sbin/screencapture'];
/** Home-relative paths an agent may never read. */
const DENIED_HOME_READS = ['.ssh', '.aws', '.gnupg', '.codex', '.claude', '.claude.json', '.config', '.netrc', '.npmrc', '.docker', '.kube', '.serena',
  '.local/share', 'Documents', 'Desktop', 'Downloads', 'Library/Application Support', 'Library/Cookies', 'Library/Mail', 'Library/Messages',
  '.gemini/antigravity', '.gemini/antigravity-ide', 'orchestor-phase-1d'];

/** sandbox-exec profile for one agy invocation. Later SBPL rules win over earlier ones. */
/** Canonical per-user cache directory (/private/var/folders/../C); sandbox rules match real paths only. */
export function userCacheDir(userTemp = tmpdir()) {
  // macOS lays out the per-user directory as /private/var/folders/<xx>/<id>/{T,C}; TMPDIR is T.
  const temp = realpathSync(userTemp);
  if (basename(temp) !== 'T' || !temp.startsWith('/private/var/folders/')) fail('AGY_USER_CACHE_UNKNOWN', temp);
  return realpathSync(join(dirname(temp), 'C'));
}

export function buildAgySandboxProfile({ home = homedir(), worktree, binary, stateDir = join(home, '.gemini/antigravity-cli'), tmpDir, node = process.execPath, readPaths = [], cacheDir = userCacheDir(), keychainCli = false, readOnlyWorktree = false, extraExec = [], extraWrite = [] }) {
  for (const [value, code] of [[home, 'AGY_HOME'], [worktree, 'AGY_WORKTREE'], [binary, 'AGY_BINARY'], [stateDir, 'AGY_STATE'], [tmpDir, 'AGY_TMP'], [node, 'AGY_NODE'], [cacheDir, 'AGY_CACHE'], ...readPaths.map(path => [path, 'AGY_READ_PATH']), ...extraExec.map(path => [path, 'AGY_EXTRA_EXEC']), ...extraWrite.map(path => [path, 'AGY_EXTRA_WRITE'])]) absolute(value, code);
  if (typeof keychainCli !== 'boolean') fail('AGY_KEYCHAIN_OPTION');
  const denied = keychainCli ? DENIED_PROGRAMS.filter(path => path !== '/usr/bin/security') : DENIED_PROGRAMS;
  // The worktree is granted read+write: it may never be the home directory or any ancestor of it.
  if (worktree === '/' || `${home}/`.startsWith(`${worktree}/`)) fail('AGY_WORKTREE', worktree);
  // The binary's directory is made read-only below; it must not contain the worktree or the temporary directory.
  if ([worktree, tmpDir].some(path => `${path}/`.startsWith(`${dirname(binary)}/`))) fail('AGY_BINARY_DIR', dirname(binary));
  const npm = '/usr/local/lib/node_modules/npm';
  return [
    '(version 1)', '(allow default)',
    '(deny process-exec*)',
    `(allow process-exec* (literal ${q(binary)}) (subpath "/bin") (subpath "/usr/bin") (subpath "/usr/sbin") (subpath "/sbin") (subpath "/usr/libexec") (subpath "/System") (subpath "/Library/Developer/CommandLineTools") (literal ${q(node)}) (literal "/usr/local/bin/node") (literal "/usr/local/bin/npm") (literal "/usr/local/bin/npx") (subpath ${q(npm)}) (subpath ${q(stateDir)})${extraExec.map(path => ` (literal ${q(path)})`).join('')})`,
    `(deny process-exec* ${denied.map(path => `(literal ${q(path)})`).join(' ')})`,
    '(deny file-write* (subpath "/"))',
    `(allow file-write* ${readOnlyWorktree ? '' : `(subpath ${q(worktree)}) `}(subpath ${q(stateDir)}) (subpath ${q(tmpDir)}) (subpath ${q(cacheDir)}) (literal "/dev/null") (literal "/dev/zero") (literal "/dev/tty") (literal "/dev/dtracehelper") (regex #"^/dev/fd/") (regex #"^/dev/ttys[0-9]+$")${extraWrite.map(path => ` (subpath ${q(path)})`).join('')})`,
    `(deny file-write* (literal ${q(binary)}) (subpath ${q(dirname(binary))}) (subpath ${q(join(home, '.gemini/config'))}))`,
    `(deny file-read* ${DENIED_HOME_READS.map(path => `(subpath ${q(join(home, path))})`).join(' ')})`,
    `(allow file-read* (subpath ${q(worktree)}) (subpath ${q(dirname(binary))}) (subpath ${q(tmpDir)})${readPaths.map(path => ` (subpath ${q(path)})`).join('')})`,
  ].join('\n') + '\n';
}

/** Minimal child environment: no inherited API keys, tokens or tool configuration. */
export function agyChildEnv({ home = homedir(), tmpDir }) {
  return { HOME: home, USER: process.env.USER ?? '', LOGNAME: process.env.LOGNAME ?? process.env.USER ?? '', SHELL: '/bin/zsh', TMPDIR: tmpDir,
    PATH: '/usr/bin:/bin:/usr/sbin:/sbin:/usr/local/bin', LANG: 'en_US.UTF-8', TERM: 'dumb', NO_COLOR: '1' };
}

const RESULT_STATES = Object.freeze({ SUCCESS: 'COMPLETED', COMPLETED: 'COMPLETED', ERROR: 'ERROR', FAILED: 'ERROR', FAILURE: 'ERROR',
  CANCELED: 'CANCELED', CANCELLED: 'CANCELED', INTERRUPTED: 'INTERRUPTED', WAITING: 'WAITING', WAITING_FOR_USER: 'WAITING', WAITING_FOR_PERMISSION: 'WAITING' });
const STEP_STATES = Object.freeze({ ACTIVE: 'RUNNING', RUNNING: 'RUNNING', PENDING: 'RUNNING', DONE: 'RUNNING', COMPLETED: 'RUNNING',
  WAITING: 'WAITING', WAITING_FOR_USER: 'WAITING', WAITING_FOR_PERMISSION: 'WAITING', ERROR: 'ERROR', FAILED: 'ERROR',
  CANCELED: 'CANCELED', CANCELLED: 'CANCELED', INTERRUPTED: 'INTERRUPTED' });

/**
 * Incremental parser for `--output-format stream-json`. Only the final `result` event can make a turn
 * COMPLETED; unknown states fail closed (ERROR) and a stream without a result is INTERRUPTED.
 */
export class AgyStream {
  constructor() { this.buffer = ''; this.state = 'RUNNING'; this.events = 0; this.invalidLines = 0; this.conversationId = null; this.result = null; this.response = ''; this.lastStep = null; this.waitingSeen = false; this.tools = null; this.permissionMode = null; }

  /** Feeds raw stdout text; returns the ORCHESTOR-level state changes it produced. */
  push(text) {
    this.buffer += text; const lines = this.buffer.split('\n'); this.buffer = lines.pop(); const changes = [];
    for (const line of lines) { const change = this.line(line); if (change) changes.push(change); }
    return changes;
  }

  line(raw) {
    const line = raw.trim(); if (!line) return null;
    let event; try { event = JSON.parse(line); } catch { this.invalidLines++; return null; }
    if (!event || typeof event !== 'object' || typeof event.event !== 'string') { this.invalidLines++; return null; }
    this.events++; this.conversationId ??= typeof event.conversation_id === 'string' ? event.conversation_id : null;
    if (event.event === 'init') {
      this.tools = Array.isArray(event.init?.tools) ? event.init.tools.length : null; this.permissionMode = event.init?.permission_mode ?? null;
      return { state: 'RUNNING', step_type: 'init', tools: this.tools, permission_mode: this.permissionMode };
    }
    if (event.event === 'step_update') {
      const step = event.step_update ?? {}; const state = STEP_STATES[step.state] ?? 'ERROR';
      if (typeof step.text_delta === 'string' && step.step_type === 'agent_response') this.response += step.text_delta;
      this.lastStep = { index: step.step_index ?? null, type: step.step_type ?? null, state: step.state ?? null };
      if (state === 'WAITING') this.waitingSeen = true;
      if (state === this.state && step.state === 'ACTIVE') return null;
      this.state = state === 'RUNNING' && this.state === 'WAITING' ? 'RUNNING' : state;
      return { state, step_type: step.step_type ?? null, step_state: step.state ?? null, step_index: step.step_index ?? null };
    }
    if (event.event === 'result') {
      const result = event.result ?? {}; this.result = result; this.state = RESULT_STATES[result.status] ?? 'ERROR';
      if (typeof result.response === 'string') this.response = result.response;
      return { state: this.state, step_type: 'result', status: result.status ?? null, num_turns: result.num_turns ?? null, usage: result.usage ?? null };
    }
    return null;
  }

  /** Final outcome after the process exited. */
  finish({ exitCode, stopReason = null }) {
    if (this.buffer.trim()) { this.line(this.buffer); this.buffer = ''; }
    let state = this.result ? this.state : 'INTERRUPTED';
    if (stopReason === 'CANCELLED') state = 'CANCELED';
    else if (stopReason) state = 'INTERRUPTED';
    else if (state === 'COMPLETED' && exitCode !== 0) state = 'ERROR';
    return { state, exit_code: exitCode, conversation_id: this.conversationId, status: this.result?.status ?? null, response: this.response,
      usage: this.result?.usage ?? null, num_turns: this.result?.num_turns ?? null, events: this.events, invalid_lines: this.invalidLines,
      waiting_seen: this.waitingSeen, tools_exposed: this.tools, permission_mode: this.permissionMode, model_reported: null };
  }
}
