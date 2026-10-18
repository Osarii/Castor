import { createHash, randomUUID } from 'node:crypto';
import { accessSync, chmodSync, constants as fsConstants, mkdirSync, realpathSync, writeFileSync, readFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { delimiter, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { repositoryIdentity, createSafeGit, restoreWorktreeIdentity } from '../src/safe-git.mjs';
import { auditWorktreeScope } from '../src/scope-audit.mjs';
import { provisionWorktree } from '../src/git-worktrees.mjs';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';
import { LiveProjects } from './live-projects.mjs';
import { AGY_EXPECTED_SHA256, AGY_MODES, AGY_PROMPT_INDEX, AgyStream, SANDBOX_EXEC, agyChildEnv, buildAgyArgv, buildAgySandboxProfile, pinAgyBinary, userCacheDir, verifyAgyBinary } from './agy-provider.mjs';
import { MAX_REPAIRS, MISSION_IMPLEMENTERS, auditorPrompt, implementerPrompt, invocationBudget, manifestSha256, missionVerdict, parseAuditVerdict, parseSupervisorPlan, repairPrompt, routeRepairs, supervisorPrompt } from './mission-orchestration.mjs';

const terminal = new Set(['VERIFIED', 'FAILED', 'CANCELLED', 'BLOCKED']);
const sha256 = value => createHash('sha256').update(value).digest('hex');
const replyError = (code, detail) => Object.assign(new Error(code), { detail });

/**
 * Final text of a Claude CLI reply, taken only from its `result` field: the `--output-format json` object,
 * a JSON array of messages, or the last `type:"result"` line of NDJSON output. Errors and missing results fail closed.
 */
export function claudeFinalText(output) {
  const trimmed = String(output ?? '').trim();
  const accept = (value, responseType) => {
    if (!value || typeof value !== 'object' || Array.isArray(value) || value.type !== 'result') return null;
    if (value.is_error === true || (value.subtype !== undefined && value.subtype !== 'success')) throw replyError('CLAUDE_RESULT_ERROR', { response_type: responseType, subtype: value.subtype ?? null });
    if (typeof value.result !== 'string') throw replyError('CLAUDE_RESULT_MISSING', { response_type: responseType });
    return { text: value.result, response_type: responseType, extracted_from: 'result' };
  };
  let whole; try { whole = JSON.parse(trimmed); } catch {}
  if (Array.isArray(whole)) { for (const value of [...whole].reverse()) { const reply = accept(value, 'json_array'); if (reply) return reply; } throw replyError('CLAUDE_RESULT_MISSING', { response_type: 'json_array' }); }
  if (whole !== undefined) { const reply = accept(whole, 'json'); if (reply) return reply; throw replyError('CLAUDE_RESULT_MISSING', { response_type: 'json' }); }
  for (const line of trimmed.split('\n').reverse()) { let value; try { value = JSON.parse(line); } catch { continue; } const reply = accept(value, 'ndjson'); if (reply) return reply; }
  throw replyError('CLAUDE_RESULT_MISSING', { response_type: trimmed ? 'unparsed' : 'empty' });
}

const SENSITIVE = [[/[\w.+-]+@[\w-]+(?:\.[\w-]+)+/g, '[email]'], [/\bBearer\s+[A-Za-z0-9._~+/=-]{8,}/gi, 'Bearer [redacted]'], [/\b(?:sk|pk|rk)-[A-Za-z0-9_-]{16,}/g, '[api-key]'],
  [/\b(?:gh[pousr]|xox[abprs])[-_][A-Za-z0-9_-]{16,}/g, '[token]'], [/\beyJ[\w-]{8,}\.[\w-]{8,}\.[\w-]{8,}/g, '[jwt]'], [/\bya29\.[\w.-]{20,}/g, '[google-token]']];
/** Bounded, sanitized diagnostic copy. content_sha256 covers the full original text; persisted_sha256 only the stored fragment. */
export function diagnosticText(text, limit = 20_000) {
  const original = String(text ?? ''); let clean = original, redactions = 0;
  for (const [pattern, replacement] of SENSITIVE) clean = clean.replace(pattern, () => { redactions++; return replacement; });
  const persisted = clean.slice(0, limit);
  return { length: original.length, content_sha256: sha256(original), persisted, persisted_length: persisted.length, persisted_sha256: sha256(persisted), truncated: clean.length > limit, redactions };
}
const sanitized = text => diagnosticText(text, Infinity).persisted;
/** Resolves a CLI on PATH to its canonical file and digest, so every receipt names the exact executable. */
export function resolveExecutable(name, pathValue = process.env.PATH ?? '') {
  for (const dir of pathValue.split(delimiter)) {
    if (!dir) continue; const candidate = join(dir, name);
    try { accessSync(candidate, fsConstants.X_OK); const real = realpathSync(candidate); return { path: real, sha256: sha256(readFileSync(real)) }; } catch {}
  }
  throw new Error(`EXECUTABLE_NOT_FOUND:${name}`);
}
const baseEnv = () => ({ HOME: process.env.HOME, USER: process.env.USER ?? '', LOGNAME: process.env.LOGNAME ?? process.env.USER ?? '', PATH: process.env.PATH ?? '/usr/bin:/bin', LANG: process.env.LANG ?? 'en_US.UTF-8', TMPDIR: process.env.TMPDIR ?? '/tmp', TERM: 'dumb', NO_COLOR: '1' });
/**
 * Read-only Claude session flags shared by Supervisor and Auditor: fresh session (no persistence), no MCP,
 * no user/project settings, CLAUDE.md, hooks, plugins or skills (--restricted --safe-mode), file tools
 * confined to the working directory, and only Read/Glob/Grep. These are enforced by Claude Code itself;
 * the OS guarantee is the write-deny profile below.
 */
const CLAUDE_READ_ONLY = ['--output-format', 'json', '--permission-mode', 'plan', '--no-session-persistence', '--restricted', '--safe-mode', '--disable-slash-commands', '--strict-mcp-config', '--mcp-config', '{"mcpServers":{}}', '--tools', 'Read', 'Glob', 'Grep'];
/**
 * OS write-deny profile for Claude Supervisor/Auditor. Reads stay open (Claude reads its session from the
 * login keychain), but nothing outside Claude's own state, a per-invocation tmp and the user cache can be
 * written: not the repository, not any worktree, not the candidate.
 */
export function buildClaudeReadOnlyProfile({ home = process.env.HOME, tmpDir, cacheDir = userCacheDir() }) {
  for (const path of [home, tmpDir, cacheDir]) if (typeof path !== 'string' || !path.startsWith('/') || resolve(path) !== path || /["\\\x00-\x1f]/.test(path)) throw new Error('CLAUDE_PROFILE_PATH');
  const escaped = home.replace(/[.^$*+?()[\]{}|]/g, '\\$&');
  return ['(version 1)', '(allow default)', '(deny file-write* (subpath "/"))',
    `(allow file-write* (subpath ${JSON.stringify(join(home, '.claude'))}) (regex #"^${escaped}/\\.claude\\.json") (subpath ${JSON.stringify(join(home, 'Library/Caches/claude-cli-nodejs'))}) (subpath ${JSON.stringify(tmpDir)}) (subpath ${JSON.stringify(cacheDir)}) (literal "/dev/null") (literal "/dev/tty") (regex #"^/dev/fd/"))`].join('\n') + '\n';
}
const finalText = (provider, output) => {
  if (provider === 'claude') { try { const value = JSON.parse(output); if (typeof value.result === 'string') return value.result; } catch {} }
  for (const line of output.trim().split('\n').reverse()) { try { const value = JSON.parse(line); if (typeof value.output === 'string') return value.output; if (typeof value.item?.text === 'string') return value.item.text; if (typeof value.item?.content === 'string') return value.item.content; } catch {} }
  return output;
};

export class LiveRunner {
  constructor(dataDir, { evidenceDir, providerTimeoutMs = 15 * 60_000, testTimeoutMs = 2 * 60_000, killGraceMs = 5_000, terminationConfirmMs = 2_000, mission = {} } = {}) {
    const labRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
    this.evidenceDir = evidenceDir ?? join(labRoot, 'evidence');
    this.providerTimeoutMs = providerTimeoutMs; this.testTimeoutMs = testTimeoutMs; this.killGraceMs = killGraceMs; this.terminationConfirmMs = terminationConfirmMs;
    this.projects = new LiveProjects(dataDir);
    this.runs = new Map();
    this.children = new Set();
    this.providerInvocations = 0;
    this.dataDir = resolve(dataDir);
    // Mission mode is off unless the operator enables it; Codex writes need an isolated CODEX_HOME, AGY needs the pinned build.
    this.mission = { enabled: false, implementers: [...MISSION_IMPLEMENTERS], codexHome: null, maxRepairs: MAX_REPAIRS, ...mission,
      agy: { expectedSha256: AGY_EXPECTED_SHA256, pinnedDir: join(this.dataDir, 'tools', 'agy'), keychainCli: false, model: null, effort: null, ...(mission.agy ?? {}) } };
  }

  /** Refuses a mission before anything is provisioned unless every enabled implementer can run under its contract. */
  missionPreflight() {
    const cfg = this.mission;
    if (!cfg.enabled) throw new Error('MISSION_DISABLED');
    if (!Array.isArray(cfg.implementers) || !cfg.implementers.length || cfg.implementers.some(agent => !MISSION_IMPLEMENTERS.includes(agent)) || new Set(cfg.implementers).size !== cfg.implementers.length) throw new Error('MISSION_IMPLEMENTERS_INVALID');
    if (!Number.isInteger(cfg.maxRepairs) || cfg.maxRepairs < 0 || cfg.maxRepairs > MAX_REPAIRS) throw new Error('MISSION_REPAIRS_INVALID');
    const executables = { claude: resolveExecutable('claude') };
    if (cfg.implementers.includes('codex')) {
      // Never the operator's global ~/.codex for writing work.
      if (typeof cfg.codexHome !== 'string' || !cfg.codexHome.startsWith('/') || resolve(cfg.codexHome) === resolve(process.env.HOME ?? '/', '.codex')) throw new Error('MISSION_CODEX_HOME_REQUIRED');
      executables.codex = resolveExecutable('codex');
    }
    if (cfg.implementers.includes('antigravity')) {
      const path = pinAgyBinary({ source: cfg.agy.source, pinnedDir: cfg.agy.pinnedDir, expectedSha256: cfg.agy.expectedSha256 });
      executables.antigravity = { path, sha256: cfg.agy.expectedSha256 };
    }
    return executables;
  }

  listProjects() { return this.projects.list(); }
  createProject(name) { return this.projects.create(name); }

  start({ projectId, provider = 'codex', text, owner, sessionId, onFinish, mode = 'single' }) {
    if (!['single', 'mission'].includes(mode)) throw new Error('MODE_INVALID');
    const executables = mode === 'mission' ? this.missionPreflight() : null;
    if (mode === 'single' && !['codex', 'claude'].includes(provider)) throw new Error('PROVIDER_INVALID');
    if (mode === 'mission') provider = 'mission';
    const project = this.projects.get(projectId);
    const sourceGit = createSafeGit(repositoryIdentity({ repo: project.repoPath }));
    const baseSha = sourceGit.run(['rev-parse', 'HEAD']).trim();
    const taskId = `task-${randomUUID().replaceAll('-', '')}`;
    const worktree = provisionWorktree({ repo: project.repoPath, disposableRoot: project.root, worktreeRoot: project.worktreeRoot, taskId, baseSha });
    const identity = restoreWorktreeIdentity(worktree.git_identity, { repo: project.repoPath, worktree: worktree.path, name: taskId });
    const repoPath = worktree.path;
    const run = { id: randomUUID(), mode, executables, budget: mode === 'mission' ? invocationBudget(this.mission.implementers.length, this.mission.maxRepairs) : null, projectId, project, provider, repoPath, sourceRoot: project.repoPath, baseSha, taskId, worktree, gitIdentity: identity, packageJson: readFileSync(join(project.repoPath, 'package.json'), 'utf8'), prompt: text, owner, sessionId, onFinish, events: [], listeners: new Set(), cliReceipts: [], status: 'RUNNING', abort: null, children: new Set(), stopRequested: false, invocations: 0, started_at: new Date().toISOString() };
    this.runs.set(run.id, run);
    this.emit(run, 'run_started', { run_id: run.id, project_id: projectId, provider, mode, provenance: 'RUNTIME', invocation_budget: run.budget });
    run.plan = mode === 'mission'
      ? { schema: 'orchestor.plan/v2', mode, objective: text, repository_root: project.repoPath, worktree_root: repoPath, allowed_paths: ['src/**', 'tests/**'], test_command: 'npm test', supervisor: 'claude', implementers: [...this.mission.implementers], auditor: 'claude', max_repairs: this.mission.maxRepairs, invocation_budget: run.budget, executables: Object.fromEntries(Object.entries(executables).map(([name, value]) => [name, { path: value.path, sha256: value.sha256 }])) }
      : { schema: 'orchestor.plan/v2', objective: text, repository_root: project.repoPath, worktree_root: repoPath, allowed_paths: ['src/**', 'tests/**'], test_command: 'npm test', implementer: provider, auditor: provider === 'codex' ? 'claude' : 'codex' };
    this.emit(run, 'plan_created', run.plan);
    this.emit(run, 'worktree_created', { repository_root: project.repoPath, worktree_path: repoPath, base_sha: baseSha, branch: worktree.branch });
    this.schedule(run).then(({ state, result }) => {
      const status = state.status === 'WORKFLOW_COMPLETED' && result?.verified ? 'VERIFIED' : run.status === 'CANCELLED' ? 'CANCELLED' : result?.mission_status === 'BLOCKED' ? 'BLOCKED' : 'FAILED';
      this.finish(run, status, { ...result, scheduler_status: state.status, provider_invocations: run.invocations });
    }).catch(error => this.finish(run, run.status === 'CANCELLED' ? 'CANCELLED' : 'FAILED', { error: error.message }));
    return run;
  }

  async schedule(run) {
    // The scheduler contract names codex|claude; a mission task is owned by Claude Supervisor.
    const provider = run.mode === 'mission' ? 'claude' : run.provider;
    const plan = { schema: 'orchestor.plan/v2', objective: run.prompt, disposable_only: true, tasks: [{
      id: run.taskId, owner: run.mode === 'mission' ? 'live-mission-supervisor' : 'live-provider-dispatcher', write_scope: ['src/**', 'tests/**'], depends_on: [], acceptance_criteria: ['The requested behavior is implemented, independently audited, and deterministically verified.'],
      provider: { name: provider, model: 'cli-default', budget: { timeout_ms: 900000, context_bytes: 1048576, output_bytes: 1048576 } }, verification_commands: [['npm', 'test']],
    }] };
    const dispatcher = { dispatch: async () => {
      let result; try { result = run.mode === 'mission' ? await this.executeMission(run) : await this.execute(run); } catch (error) { result = { error: error.message, ...(error.detail !== undefined ? { error_detail: error.detail } : {}), ...(run.mode === 'mission' ? { mission_status: 'FAILED', mission: run.missionSummary ?? null } : {}) }; }
      // A run that was already cancelled or interrupted keeps the result it finished with.
      if (!terminal.has(run.status)) run.result = result;
      return result.error ? { status: 'FAILED', verification: { ok: false, reason: result.error } } : { status: 'COMPLETED', verification: { ok: result.verified } };
    } };
    const scheduler = new DagScheduler({ plan, dispatcher, requiresApproval: () => true, checkpoint: state => this.emit(run, 'scheduler_state', { status: state.status, tasks: Object.fromEntries(Object.entries(state.tasks).map(([id, task]) => [id, task.status])) }) });
    scheduler.approvePlan({ status: 'APPROVED', plan_sha: scheduler.snapshot().plan_sha });
    let state = await scheduler.run();
    const task = plan.tasks[0];
    scheduler.approveTask(task.id, { status: 'APPROVED', operator_authorized: true, session_id: run.id, plan_sha: scheduler.snapshot().plan_sha, base_sha: run.baseSha, task_id: task.id, execution_id: `${run.id}:${task.id}:1`, write_scope: task.write_scope });
    state = await scheduler.run(); run.schedulerState = state;
    return { state, result: run.result };
  }

  emit(run, type, data = {}) {
    // run_finished is the last event of a run; late scheduler or child output is dropped.
    if (terminal.has(run.status)) return null;
    const event = { id: run.events.length + 1, type, at: new Date().toISOString(), ...data };
    run.events.push(event);
    for (const listener of run.listeners) listener(event);
    return event;
  }

  /**
   * Runs one host subprocess in its own process group and settles exactly once,
   * only after the leader has exited and no member of its group is left alive.
   * A timeout, cancellation, shutdown or output limit sends SIGTERM to the group
   * and SIGKILL after killGraceMs; that escalation is never cancelled by the
   * leader exiting or its pipes closing. Group members left behind by a leader
   * that exited on its own are leaked descendants and are SIGKILLed at once.
   * If the group still answers terminationConfirmMs after SIGKILL, the outcome
   * is settled with termination 'UNCONFIRMED' instead of waiting forever.
   */
  spawnGroup(run, command, args, { timeoutMs, maxBytes = Infinity, tailBytes = Infinity, onChunk = () => {}, onStop = () => {}, cwd = run.repoPath, env = { ...process.env, HOME: process.env.HOME } }) {
    const settled = new Promise(resolvePromise => {
      const child = spawn(command, args, { cwd, env, detached: process.platform !== 'win32', stdio: ['ignore', 'pipe', 'pipe'] });
      const outcome = { code: null, signal: null, reason: null, error: null, termination: null, leaked_descendants: false, stdout: '', output: '', bytes: 0 };
      let done = false, exited = false, drained = false, killSent = false;
      let killTimer = null, drainTimer = null, confirmTimer = null, pollTimer = null;
      const signal = name => { try { process.platform === 'win32' ? child.kill(name) : process.kill(-child.pid, name); } catch {} };
      // EPERM means a member exists that we may not signal: still alive, not confirmed gone.
      const groupAlive = () => { if (process.platform === 'win32') return !exited; try { process.kill(-child.pid, 0); return true; } catch (error) { return error.code === 'EPERM'; } };
      const finalize = termination => {
        if (done) return; done = true;
        for (const timer of [timeout, killTimer, drainTimer, confirmTimer, pollTimer]) clearTimeout(timer);
        child.stdout.destroy(); child.stderr.destroy();
        outcome.termination = termination;
        if (run.abort === abort) run.abort = null;
        resolvePromise(outcome);
      };
      const kill = () => {
        if (done || killSent) return; killSent = true;
        clearTimeout(killTimer); signal('SIGKILL');
        confirmTimer = setTimeout(() => finalize('UNCONFIRMED'), this.terminationConfirmMs);
        reap();
      };
      // Settles once the leader is gone, its pipes are closed (or stopped draining), and its group is empty.
      const reap = () => {
        clearTimeout(pollTimer);
        if (done || !exited || !drained) return;
        if (!groupAlive()) return finalize('CONFIRMED');
        if (!outcome.reason && !killSent) { outcome.leaked_descendants = true; kill(); }
        pollTimer = setTimeout(reap, 25);
      };
      const stop = reason => {
        if (done || outcome.reason) return;
        outcome.reason = reason; onStop(reason); signal('SIGTERM');
        killTimer = setTimeout(kill, this.killGraceMs);
      };
      const abort = (reason = 'CANCELLED') => stop(reason);
      const timeout = setTimeout(() => stop('TIMEOUT'), timeoutMs);
      run.abort = abort;
      const collect = (stream, text) => {
        if (done || outcome.reason) return;
        outcome.bytes += Buffer.byteLength(text);
        if (stream === 'stdout') outcome.stdout = (outcome.stdout + text).slice(-tailBytes);
        outcome.output = (outcome.output + text).slice(-tailBytes);
        onChunk(stream, text);
        if (outcome.bytes > maxBytes) stop('OUTPUT_LIMIT');
      };
      for (const stream of ['stdout', 'stderr']) { child[stream].setEncoding('utf8'); child[stream].on('data', text => collect(stream, text)); }
      // Without a pid nothing was started; any later error leaves exit/close to settle.
      child.on('error', error => { outcome.error ??= error; if (child.pid === undefined) finalize('NOT_STARTED'); });
      // A descendant in another group may hold the pipes open; stop waiting for them after the grace.
      child.on('exit', (code, signalName) => { exited = true; outcome.code = code; outcome.signal = signalName; drainTimer = setTimeout(() => { drained = true; reap(); }, this.killGraceMs); reap(); });
      child.on('close', (code, signalName) => { outcome.code = code; outcome.signal = signalName; drained = true; reap(); });
    });
    this.children.add(settled); run.children.add(settled);
    settled.then(() => { this.children.delete(settled); run.children.delete(settled); });
    return settled;
  }

  /** Overall process termination for a set of spawnGroup outcomes. */
  static termination(outcomes) {
    return outcomes.some(outcome => outcome.termination === 'UNCONFIRMED') ? 'UNCONFIRMED' : 'CONFIRMED';
  }

  /**
   * Stops a run that is being ended from outside (cancel or shutdown) and finishes
   * it at once, so it can never become VERIFIED. Its process_termination stays
   * PENDING until every process group it owns is confirmed gone or reported
   * UNCONFIRMED; the evidence file is then rewritten with the outcome.
   */
  terminate(run, reason, status, result) {
    run.stopRequested = true;
    run.abort?.(reason);
    const pending = [...run.children];
    this.finish(run, status, { ...result, process_termination: pending.length ? 'PENDING' : 'CONFIRMED' });
    run.terminated = Promise.all(pending).then(outcomes => {
      if (!pending.length) return run.result.process_termination;
      run.result.process_termination = LiveRunner.termination(outcomes);
      // cancel() does not await this promise, so a failed rewrite must not become an unhandled rejection.
      try { this.writeEvidence(run); } catch { run.result.process_termination_persisted = false; }
      return run.result.process_termination;
    });
    return run.terminated;
  }

  async command(run, provider, args, phase) {
    if (terminal.has(run.status)) throw new Error(run.status);
    this.providerInvocations++; run.invocations++;
    const receipt = { provider, phase, command: provider, arguments: args.map((value, index) => (provider === 'codex' ? index === args.length - 1 : index === 1) ? '[PROMPT]' : value), started_at: new Date().toISOString(), exit_code: null };
    run.cliReceipts.push(receipt);
    this.emit(run, 'provider_started', { provider, phase, command: provider, provider_invocations: this.providerInvocations });
    const result = await this.spawnGroup(run, provider, args, {
      timeoutMs: this.providerTimeoutMs, maxBytes: 8_000_000, onStop: reason => { receipt.outcome = reason; },
      onChunk: (stream, text) => { for (const value of text.split(/\r?\n/).filter(Boolean).slice(-4)) this.emit(run, 'provider_output', { provider, phase, stream, bytes: Buffer.byteLength(value) }); },
    });
    Object.assign(receipt, { exit_code: result.code, signal: result.signal, finished_at: new Date().toISOString(), outcome: result.reason ?? (result.error ? 'SPAWN_ERROR' : 'EXITED'), termination: result.termination, leaked_descendants: result.leaked_descendants });
    if (result.error) throw result.error;
    if (terminal.has(run.status)) throw new Error(run.status);
    if (result.termination === 'UNCONFIRMED') throw new Error('PROCESS_TERMINATION_UNCONFIRMED');
    if (result.reason === 'OUTPUT_LIMIT') throw new Error('PROVIDER_OUTPUT_LIMIT');
    if (result.reason === 'TIMEOUT') throw new Error(`${provider} ${phase} timed out`);
    if (result.code !== 0) throw new Error(`${provider} ${phase} exited ${result.code ?? result.signal}`);
    this.emit(run, 'provider_completed', { provider, phase });
    return result.stdout;
  }

  async tests(run, phase, { cwd = run.repoPath } = {}) {
    if (terminal.has(run.status)) throw new Error(run.status);
    if (readFileSync(join(cwd, 'package.json'), 'utf8') !== run.packageJson) throw new Error('PROJECT_TEST_COMMAND_CHANGED');
    this.emit(run, 'tests_started', { phase, command: 'npm test', cwd });
    let eventBudget = 64_000;
    const result = await this.spawnGroup(run, 'npm', ['test'], { cwd, timeoutMs: this.testTimeoutMs, tailBytes: 64_000, onChunk: (stream, text) => {
      if (eventBudget <= 0) return;
      eventBudget -= Math.min(text.length, 500);
      this.emit(run, 'test_output', { phase, text: eventBudget > 0 ? text.slice(0, 500) : '[test output truncated]' });
    } });
    if (result.error) throw result.error;
    if (terminal.has(run.status)) throw new Error(run.status);
    if (result.termination === 'UNCONFIRMED') throw new Error('PROCESS_TERMINATION_UNCONFIRMED');
    // The runner prints its own summary last; earlier "# tests" text may come from the tests themselves.
    const summary = [...result.output.matchAll(/^# tests (\d+)$[\s\S]*?^# pass (\d+)$[\s\S]*?^# fail (\d+)$/gm)].at(-1);
    const report = { phase, command: 'npm test', cwd, exit_code: result.code, termination: result.termination, leaked_descendants: result.leaked_descendants, total: summary ? Number(summary[1]) : null, passed: summary ? Number(summary[2]) : null, failed: summary ? Number(summary[3]) : null, output: result.output.slice(-6000) };
    this.emit(run, 'tests_completed', report);
    return report;
  }

  async execute(run) {
    const implementer = run.provider;
    const auditor = implementer === 'claude' ? 'codex' : 'claude';
    const git = createSafeGit(run.gitIdentity);
    const baseSha = run.baseSha;
    const scope = () => auditWorktreeScope({ git, baseSha, writeScope: ['src/**', 'tests/**'] });
    const implPrompt = `Implement this programming task in the isolated Git worktree at ${run.repoPath}. The original disposable repository is ${run.sourceRoot}. Write implementation only under src/** and automated tests under tests/**. Do not modify any other path and do not commit. Task: ${run.prompt}`;
    const impl = () => implementer === 'codex'
      ? this.command(run, 'codex', ['exec', '--json', '--ignore-user-config', '--sandbox', 'workspace-write', '--cd', run.repoPath, '--ephemeral', '--skip-git-repo-check', implPrompt], 'implementation')
      : this.command(run, 'claude', ['-p', implPrompt, '--output-format', 'stream-json', '--verbose', '--permission-mode', 'acceptEdits', '--allowedTools', 'Read', 'Edit', 'Write', 'Glob', 'Grep', 'Bash(npm test)'], 'implementation');
    await impl();
    let initial = await this.tests(run, 'implementation'); const testRuns = [initial];
    const corrections = []; let auditPassed = false;
    for (let cycle = 0; cycle < 3; cycle++) {
      const scopeReport = scope();
      const auditPrompt = `Independently audit this implementation in ${run.repoPath} against the user task and the automated test output. Do not edit files. Only src/** and tests/** are approved. The deterministic test exit code is ${initial.exit_code}. The host scope audit found: ${JSON.stringify(scopeReport.violations)}. Treat any scope violation, missing requested behavior, or incorrect tests as a FAIL finding with a concrete file and correction. Return ONLY one JSON object: {"verdict":"PASS"|"FAIL","findings":[{"file":"relative/path","problem":"...","fix":"..."}]}. Use PASS and an empty findings array only when correct.\nRequest: ${run.prompt}`;
      const auditRaw = auditor === 'claude'
        ? await this.command(run, 'claude', ['-p', auditPrompt, '--output-format', 'json', '--permission-mode', 'plan', '--tools', 'Read', 'Glob', 'Grep'], 'audit')
        : await this.command(run, 'codex', ['exec', '--json', '--ignore-user-config', '--sandbox', 'read-only', '--cd', run.repoPath, '--ephemeral', '--skip-git-repo-check', auditPrompt], 'audit');
      const auditText = finalText(auditor, auditRaw);
      let audit; try { audit = JSON.parse(auditText); } catch { const match = auditText.match(/\{\s*"verdict"[\s\S]*\}\s*$/); if (!match) throw new Error('AUDIT_JSON_INVALID'); audit = JSON.parse(match[0]); }
      if (!['PASS', 'FAIL'].includes(audit.verdict) || !Array.isArray(audit.findings)) throw new Error('AUDIT_JSON_INVALID');
      auditPassed = audit.verdict === 'PASS' && audit.findings.length === 0 && scopeReport.ok;
      this.emit(run, 'audit_completed', { provider: auditor, verdict: auditPassed ? 'PASS' : 'FAIL', findings: audit.findings, scope_violations: scopeReport.violations });
      if (auditPassed && initial.exit_code === 0) break;
      if (cycle === 2) { corrections.push({ cycle: cycle + 1, outcome: 'LIMIT_REACHED' }); break; }
      corrections.push({ cycle: cycle + 1, findings: audit.findings, scope_violations: scopeReport.violations, test_exit_code: initial.exit_code });
      const repairPrompt = `Correct the implementation and tests using the independent audit, scope violations, and test results. You may modify only src/** and tests/**. Remove every out-of-scope file you created. Make only necessary changes and do not commit. Audit: ${JSON.stringify(audit)}. Scope violations: ${JSON.stringify(scopeReport.violations)}. Test exit code: ${initial.exit_code}. User task: ${run.prompt}`;
      if (implementer === 'codex') await this.command(run, 'codex', ['exec', '--json', '--ignore-user-config', '--sandbox', 'workspace-write', '--cd', run.repoPath, '--ephemeral', '--skip-git-repo-check', repairPrompt], 'correction');
      else await this.command(run, 'claude', ['-p', repairPrompt, '--output-format', 'stream-json', '--verbose', '--permission-mode', 'acceptEdits', '--allowedTools', 'Read', 'Edit', 'Write', 'Glob', 'Grep', 'Bash(npm test)'], 'correction');
      initial = await this.tests(run, `correction-${cycle + 1}`); testRuns.push(initial);
    }
    const finalTests = await this.tests(run, 'final'); testRuns.push(finalTests);
    const finalScope = scope();
    const auditPassedFinal = auditPassed && finalScope.ok;
    return { verified: finalTests.exit_code === 0 && finalTests.total > 0 && auditPassedFinal, audit_passed: auditPassedFinal, implementer, auditor, changed_files: finalScope.changes.filter(change => change.in_scope).map(change => change.path), scope_violations: finalScope.violations, tests: { attempts: testRuns, final: finalTests }, corrections, repository_root: run.sourceRoot, worktree_path: run.repoPath, plan: run.plan, provider_invocations: run.invocations };
  }

  /**
   * One mission provider invocation with a full receipt: role, executable path and SHA-256, redacted argv,
   * prompt hash, cwd, exit code, termination and (for Antigravity) the translated stream outcome.
   * Enforces the mission invocation budget before anything is started.
   */
  async invoke(run, { provider, role, agent = provider, phase, command, args, promptIndex, cwd, env, executable, stream = null, sandboxProfile = null }) {
    if (terminal.has(run.status)) throw new Error(run.status);
    if (run.budget !== null && run.invocations >= run.budget) throw new Error('MISSION_BUDGET_EXHAUSTED');
    this.providerInvocations++; run.invocations++;
    const receipt = { provider, role, agent, phase, command: executable.path, executable_sha256: executable.sha256, cwd,
      arguments: args.map((value, index) => index === promptIndex ? '[PROMPT]' : value.length > 400 ? `[${value.length} chars, sha256 ${sha256(value)}]` : value),
      prompt_sha256: sha256(args[promptIndex]), sandbox_profile_sha256: sandboxProfile ? sha256(sandboxProfile) : null, started_at: new Date().toISOString(), exit_code: null, provenance: 'RUNTIME' };
    run.cliReceipts.push(receipt);
    this.emit(run, 'provider_started', { provider, role, agent, phase, command: provider, provider_invocations: this.providerInvocations, invocation: run.invocations, invocation_budget: run.budget });
    const result = await this.spawnGroup(run, command, args, { cwd, env, timeoutMs: this.providerTimeoutMs, maxBytes: 8_000_000, onStop: reason => { receipt.outcome = reason; },
      onChunk: (channel, text) => {
        if (stream && channel === 'stdout') { for (const change of stream.push(text)) this.emit(run, 'provider_state', { provider, role, agent, phase, ...change }); return; }
        for (const value of text.split(/\r?\n/).filter(Boolean).slice(-4)) this.emit(run, 'provider_output', { provider, role, agent, phase, stream: channel, bytes: Buffer.byteLength(value) });
      } });
    Object.assign(receipt, { exit_code: result.code, signal: result.signal, finished_at: new Date().toISOString(), outcome: result.reason ?? (result.error ? 'SPAWN_ERROR' : 'EXITED'), termination: result.termination, leaked_descendants: result.leaked_descendants, stdout_bytes: Buffer.byteLength(result.stdout), stdout_sha256: sha256(result.stdout), output_tail: sanitized(result.output.slice(-1500)) });
    let outcome = null;
    if (stream) {
      const { response, ...summary } = stream.finish({ exitCode: result.code, stopReason: result.reason });
      outcome = { ...summary, response }; receipt.agent_outcome = { ...summary, response_sha256: sha256(response) };
      this.emit(run, 'provider_state', { provider, role, agent, phase, state: summary.state, final: true, conversation_id: summary.conversation_id, usage: summary.usage, exit_code: result.code });
    }
    const failure = result.error ? `SPAWN_ERROR:${result.error.code ?? result.error.message}` : terminal.has(run.status) ? run.status : result.termination === 'UNCONFIRMED' ? 'PROCESS_TERMINATION_UNCONFIRMED'
      : result.reason === 'OUTPUT_LIMIT' ? 'PROVIDER_OUTPUT_LIMIT' : result.reason === 'TIMEOUT' ? `${provider} ${phase} timed out`
      : outcome && outcome.state !== 'COMPLETED' ? `${provider} ${phase} ${outcome.state}` : result.code !== 0 ? `${provider} ${phase} exited ${result.code ?? result.signal}` : null;
    if (failure) { receipt.failure = failure; this.emit(run, 'provider_failed', { provider, role, agent, phase, error: failure, exit_code: result.code, output_tail: sanitized(result.output.slice(-600)) }); throw new Error(failure); }
    this.emit(run, 'provider_completed', { provider, role, agent, phase, exit_code: result.code });
    return { stdout: result.stdout, outcome };
  }

  /** Claude Supervisor or Auditor: a fresh, read-only Claude session without MCP servers. */
  async claudeReadOnly(run, { role, phase, cwd, prompt }) {
    const tmpDir = join(this.dataDir, 'claude-tmp', `${run.id}-${phase}`); mkdirSync(tmpDir, { recursive: true, mode: 0o700 });
    const profile = buildClaudeReadOnlyProfile({ tmpDir: realpathSync(tmpDir) });
    const args = ['-p', profile, run.executables.claude.path, '-p', prompt, ...CLAUDE_READ_ONLY];
    this.emit(run, 'sandbox_applied', { agent: 'claude', role, phase, profile_sha256: sha256(profile), kind: 'write-deny', worktree: cwd });
    const { stdout } = await this.invoke(run, { provider: 'claude', role, phase, command: SANDBOX_EXEC, args, promptIndex: 4, cwd, env: { ...baseEnv(), TMPDIR: realpathSync(tmpDir) }, executable: run.executables.claude, sandboxProfile: profile });
    // Invocations are sequential, so the last receipt is this one.
    const receipt = run.cliReceipts.at(-1); const output = { bytes: Buffer.byteLength(stdout), sha256: sha256(stdout) };
    try {
      const reply = claudeFinalText(stdout);
      receipt.reply = { output, response_type: reply.response_type, extracted_from: reply.extracted_from, text: diagnosticText(reply.text) };
      return { text: reply.text, receipt };
    } catch (error) {
      receipt.reply = { output, response_type: error.detail?.response_type ?? 'unknown', extracted_from: null, error: error.message, raw: diagnosticText(stdout) };
      throw error;
    }
  }

  /** Records why a Claude reply was refused, on its receipt and as a bounded event (head/tail only). */
  rejectReply(run, receipt, error, eventType, extra = {}) {
    const reason = error.detail?.reason ?? null; const text = receipt?.reply?.text ?? receipt?.reply?.raw ?? null;
    if (receipt?.reply) receipt.reply.rejection = { error: error.message, reason, detail: error.detail ?? null };
    this.emit(run, eventType, { error: error.message, reason, detail: error.detail ?? null, ...extra,
      reply: text ? { response_type: receipt.reply.response_type, extracted_from: receipt.reply.extracted_from, length: text.length, content_sha256: text.content_sha256, head: text.persisted.slice(0, 300), tail: text.persisted.slice(-300) } : null });
  }

  /** Runs one implementer in its own worktree under its own contract. */
  async implementer(run, agent, slot, prompt, phase) {
    const worktree = slot.worktree.path;
    if (agent === 'codex') {
      const args = ['exec', '--json', '--ignore-user-config', '--sandbox', 'workspace-write', '--cd', worktree, '--ephemeral', '--skip-git-repo-check', prompt];
      return this.invoke(run, { provider: 'codex', role: 'implementer', agent, phase, command: run.executables.codex.path, args, promptIndex: args.length - 1, cwd: worktree,
        env: { ...baseEnv(), CODEX_HOME: this.mission.codexHome }, executable: run.executables.codex });
    }
    if (agent === 'antigravity') {
      const cfg = this.mission.agy; const binary = verifyAgyBinary(run.executables.antigravity.path, cfg.expectedSha256);
      const tmpDir = join(this.dataDir, 'agy-tmp', `${run.id}-${phase}`); mkdirSync(tmpDir, { recursive: true, mode: 0o700 });
      const profile = buildAgySandboxProfile({ worktree: realpathSync(worktree), binary, tmpDir: realpathSync(tmpDir), readPaths: [realpathSync(run.project.repoPath)], keychainCli: cfg.keychainCli === true });
      const argv = buildAgyArgv({ bin: binary, prompt, mode: AGY_MODES.implementation, model: cfg.model, effort: cfg.effort, timeoutSeconds: Math.floor(this.providerTimeoutMs / 1000) });
      this.emit(run, 'sandbox_applied', { agent, phase, profile_sha256: sha256(profile), keychain_cli: cfg.keychainCli === true, worktree });
      return this.invoke(run, { provider: 'antigravity', role: 'implementer', agent, phase, command: SANDBOX_EXEC, args: ['-p', profile, ...argv], promptIndex: 2 + AGY_PROMPT_INDEX, cwd: worktree,
        env: agyChildEnv({ tmpDir: realpathSync(tmpDir) }), executable: run.executables.antigravity, stream: new AgyStream(), sandboxProfile: profile });
    }
    throw new Error('MISSION_IMPLEMENTER_INVALID');
  }

  /** Assembles the in-scope work of every implementer into one engine-made commit: the immutable candidate. */
  buildCandidate(run, slots, plan, cycle) {
    const name = `${run.taskId}-candidate-${cycle}`;
    const worktree = provisionWorktree({ repo: run.project.repoPath, disposableRoot: run.project.root, worktreeRoot: run.project.worktreeRoot, taskId: name, baseSha: run.baseSha });
    const git = createSafeGit(restoreWorktreeIdentity(worktree.git_identity, { repo: run.project.repoPath, worktree: worktree.path, name }));
    const files = [];
    for (const { agent } of plan.assignments) for (const change of slots[agent].scope.changes) {
      if (!change.in_scope || change.kind !== 'file' || !['added', 'modified'].includes(change.change)) continue;
      const bytes = readFileSync(join(slots[agent].worktree.path, change.path));
      if (sha256(bytes) !== change.sha256) throw new Error('CANDIDATE_SOURCE_CHANGED');
      mkdirSync(dirname(join(worktree.path, change.path)), { recursive: true }); writeFileSync(join(worktree.path, change.path), bytes, { mode: 0o644 });
      files.push({ path: change.path, sha256: change.sha256, agent });
    }
    if (!files.length) throw new Error('MISSION_NO_CHANGES');
    git.run(['add', '--', ...files.map(file => file.path)]);
    git.run(['commit', '-q', '-m', `ORCHESTOR mission candidate ${run.id} cycle ${cycle}`], { config: { 'user.name': 'ORCHESTOR Engine', 'user.email': 'engine@orchestor.invalid' } });
    const candidateSha = git.run(['rev-parse', 'HEAD']).trim();
    const union = plan.assignments.flatMap(assignment => assignment.write_scope);
    const scope = auditWorktreeScope({ git, baseSha: run.baseSha, writeScope: union });
    const diff = git.run(['diff', run.baseSha, candidateSha]);
    const implementerViolations = plan.assignments.flatMap(({ agent }) => slots[agent].scope.violations.map(violation => ({ agent, ...violation })));
    const candidate = { cycle, path: worktree.path, branch: worktree.branch, base_sha: run.baseSha, candidate_sha: candidateSha, files, manifest_sha256: manifestSha256(files), diff, diff_sha256: sha256(diff),
      scope_ok: scope.ok && !implementerViolations.length && git.run(['status', '--porcelain']).trim() === '', scope_violations: [...scope.violations, ...implementerViolations], git };
    this.emit(run, 'candidate_created', { cycle, candidate_sha: candidateSha, branch: worktree.branch, worktree_path: worktree.path, files, manifest_sha256: candidate.manifest_sha256, diff_sha256: candidate.diff_sha256, scope_ok: candidate.scope_ok, scope_violations: candidate.scope_violations });
    return candidate;
  }

  /** Fingerprint proving the candidate did not change while it was tested and audited. */
  candidateFingerprint(candidate) {
    const head = candidate.git.run(['rev-parse', 'HEAD']).trim(); const status = candidate.git.run(['status', '--porcelain', '--untracked-files=all']);
    const scope = auditWorktreeScope({ git: candidate.git, baseSha: candidate.base_sha, writeScope: candidate.files.map(file => file.path) });
    return sha256(JSON.stringify([head, status, scope.changes.map(change => [change.path, change.change, change.sha256 ?? null])]));
  }

  /**
   * Claude Supervisor plans; Codex and Antigravity implement disjoint scopes in separate worktrees; the engine
   * scope-audits each worktree, builds and tests one immutable candidate commit; a separate read-only Claude
   * Auditor session judges it. At most maxRepairs REPAIR cycles; the engine alone decides VERIFIED.
   */
  async executeMission(run) {
    const cfg = this.mission; const implementers = [...cfg.implementers];
    const baseGit = createSafeGit(run.gitIdentity);
    const files = baseGit.run(['ls-files', '-z']).split('\0').filter(Boolean);
    const summary = run.missionSummary = { implementers, cycles: [], plan: null };
    let supervisor;
    try { supervisor = await this.claudeReadOnly(run, { role: 'supervisor', phase: 'planning', cwd: run.repoPath, prompt: supervisorPrompt({ objective: run.prompt, implementers, files }) }); }
    catch (error) { if (error.message.startsWith('CLAUDE_RESULT')) this.rejectReply(run, run.cliReceipts.at(-1), error, 'mission_plan_rejected'); throw error; }
    let plan; try { plan = parseSupervisorPlan(supervisor.text, { implementers }); } catch (error) { this.rejectReply(run, supervisor.receipt, error, 'mission_plan_rejected'); throw error; }
    summary.plan = { plan_sha256: plan.plan_sha256, assignments: plan.assignments.map(({ agent, write_scope }) => ({ agent, write_scope })), integration_notes: plan.integration_notes };
    this.emit(run, 'mission_planned', { role: 'supervisor', ...summary.plan });
    const slots = {};
    for (const assignment of plan.assignments) {
      const name = `${run.taskId}-${assignment.agent}`;
      const worktree = provisionWorktree({ repo: run.project.repoPath, disposableRoot: run.project.root, worktreeRoot: run.project.worktreeRoot, taskId: name, baseSha: run.baseSha });
      slots[assignment.agent] = { assignment, worktree, git: createSafeGit(restoreWorktreeIdentity(worktree.git_identity, { repo: run.project.repoPath, worktree: worktree.path, name })), scope: null };
      this.emit(run, 'worktree_created', { agent: assignment.agent, worktree_path: worktree.path, base_sha: run.baseSha, branch: worktree.branch, write_scope: assignment.write_scope });
    }
    const implement = async (agent, prompt, phase) => {
      await this.implementer(run, agent, slots[agent], prompt, phase);
      const report = auditWorktreeScope({ git: slots[agent].git, baseSha: run.baseSha, writeScope: [...slots[agent].assignment.write_scope] });
      slots[agent].scope = report;
      this.emit(run, 'scope_checked', { agent, phase, ok: report.ok, changed_files: report.changes.map(change => ({ path: change.path, change: change.change, sha256: change.sha256 ?? null, in_scope: change.in_scope })), violations: report.violations });
    };
    for (const assignment of plan.assignments) await implement(assignment.agent, implementerPrompt({ objective: run.prompt, assignment, worktree: slots[assignment.agent].worktree.path }), 'implementation');

    let candidate = null, tests = null, audit = null, immutable = false;
    for (let cycle = 0; ; cycle++) {
      candidate = this.buildCandidate(run, slots, plan, cycle);
      const before = this.candidateFingerprint(candidate);
      tests = await this.tests(run, `candidate-${cycle}`, { cwd: candidate.path });
      audit = null; immutable = this.candidateFingerprint(candidate) === before;
      let findings;
      if (!immutable) { audit = { verdict: 'BLOCK', findings: [], engine_reason: 'CANDIDATE_CHANGED_DURING_TESTS' }; }
      else if (!candidate.scope_ok) {
        // Out-of-scope work never reaches the candidate; the owner must remove it before an audit is spent.
        findings = candidate.scope_violations.filter(violation => violation.agent).map(violation => ({ file: slots[violation.agent].assignment.write_scope[0], problem: `${violation.code} at ${violation.path}`, fix: `Remove or revert ${violation.path}; stay inside your scope.` , agent: violation.agent }));
        audit = { verdict: findings.length ? 'REPAIR' : 'BLOCK', findings, engine_reason: 'IMPLEMENTER_SCOPE_VIOLATION' };
      } else {
        let auditor = null, refusal = null;
        try { auditor = await this.claudeReadOnly(run, { role: 'auditor', phase: `audit-${cycle}`, cwd: candidate.path, prompt: auditorPrompt({ objective: run.prompt, plan, candidate, tests }) }); }
        catch (error) { if (!error.message.startsWith('CLAUDE_RESULT')) throw error; refusal = error; this.rejectReply(run, run.cliReceipts.at(-1), error, 'audit_reply_rejected', { cycle }); }
        if (auditor) { try { audit = { ...parseAuditVerdict(auditor.text) }; } catch (error) { refusal = error; this.rejectReply(run, auditor.receipt, error, 'audit_reply_rejected', { cycle }); } }
        if (refusal) audit = { verdict: 'BLOCK', findings: [], engine_reason: refusal.detail?.reason ? `${refusal.message}:${refusal.detail.reason}` : refusal.message };
        immutable = this.candidateFingerprint(candidate) === before;
        if (!immutable) audit = { verdict: 'BLOCK', findings: [], engine_reason: 'CANDIDATE_CHANGED_DURING_AUDIT' };
        // The engine, not the Auditor, owns the test gate: a PASS on a failing candidate is sent back for repair.
        if (audit.verdict === 'PASS' && !(tests.exit_code === 0 && tests.total > 0 && tests.failed === 0)) audit = { verdict: 'REPAIR', findings: plan.assignments.map(({ write_scope }) => ({ file: write_scope[0], problem: 'Deterministic tests fail on the integrated candidate.', fix: 'Make npm test pass.' })), engine_reason: 'TESTS_FAILED_AFTER_AUDIT_PASS' };
      }
      this.emit(run, 'audit_completed', { provider: candidate.scope_ok && immutable && !audit.engine_reason?.startsWith('IMPLEMENTER') ? 'claude' : 'engine', role: 'auditor', cycle, verdict: audit.verdict, findings: audit.findings, engine_reason: audit.engine_reason ?? null, candidate_sha: candidate.candidate_sha, immutable, scope_violations: candidate.scope_violations });
      summary.cycles.push({ cycle, candidate_sha: candidate.candidate_sha, manifest_sha256: candidate.manifest_sha256, diff_sha256: candidate.diff_sha256, tests: { exit_code: tests.exit_code, total: tests.total, passed: tests.passed, failed: tests.failed }, audit: { verdict: audit.verdict, findings: audit.findings, engine_reason: audit.engine_reason ?? null }, immutable });
      if (audit.verdict !== 'REPAIR' || cycle >= cfg.maxRepairs) break;
      const { routes, unroutable } = routeRepairs(audit.findings, plan);
      if (unroutable.length) { audit = { verdict: 'BLOCK', findings: unroutable, engine_reason: 'UNROUTABLE_FINDINGS' }; summary.cycles.at(-1).audit = { verdict: 'BLOCK', findings: unroutable, engine_reason: 'UNROUTABLE_FINDINGS' }; break; }
      this.emit(run, 'repair_requested', { cycle: cycle + 1, routes: Object.fromEntries(Object.entries(routes).map(([agent, list]) => [agent, list.length])) });
      for (const assignment of plan.assignments) if (routes[assignment.agent]) await implement(assignment.agent, repairPrompt({ objective: run.prompt, assignment, findings: routes[assignment.agent], testReport: tests }), `repair-${cycle + 1}`);
    }
    const decision = missionVerdict({ tests, candidate, audit, immutable });
    const { git: _git, diff, ...candidateRecord } = candidate;
    return { verified: decision.status === 'VERIFIED', mission_status: decision.status, mission_reason: decision.reason, mode: 'mission', supervisor: 'claude', implementers, auditor: 'claude',
      plan: summary.plan, candidate: { ...candidateRecord, diff_excerpt: diff.slice(0, 20_000) }, audit, tests: { final: tests }, cycles: summary.cycles,
      changed_files: candidate.files.map(file => file.path), scope_violations: candidate.scope_violations, repository_root: run.sourceRoot, worktrees: Object.fromEntries(Object.entries(slots).map(([agent, slot]) => [agent, slot.worktree.path])),
      provider_invocations: run.invocations, invocation_budget: run.budget };
  }

  finish(run, status, result = {}) {
    if (terminal.has(run.status)) return;
    // A run that was cancelled or interrupted is never VERIFIED, whatever its last step returned.
    if (status === 'VERIFIED' && run.stopRequested) status = 'FAILED';
    run.status = status; run.finished_at = new Date().toISOString(); run.result = result; run.abort = null;
    const finalEvent = { id: run.events.length + 1, type: 'run_finished', at: new Date().toISOString(), status, result, provider_invocations: run.invocations };
    try { run.onFinish?.(finalEvent); run.chatMessagePersisted = true; } catch { run.chatMessagePersisted = false; }
    run.events.push(finalEvent);
    for (const listener of run.listeners) listener(finalEvent);
    this.writeEvidence(run);
    for (const listener of run.listeners) listener(null);
    run.listeners.clear();
    return finalEvent;
  }

  writeEvidence(run) {
    const result = run.result;
    mkdirSync(this.evidenceDir, { recursive: true, mode: 0o700 });
    const file = join(this.evidenceDir, `${run.id}.json`);
    writeFileSync(file, JSON.stringify({ run_id: run.id, mode: run.mode ?? 'single', provenance: 'RUNTIME', project_id: run.projectId, repo: run.sourceRoot, worktree: run.repoPath, plan: run.plan, implementer: result.implementer, implementers: result.implementers, supervisor: result.supervisor, auditor: result.auditor, provider_invocations: run.invocations, invocation_budget: run.budget ?? null, cli_receipts: run.cliReceipts, result, started_at: run.started_at, finished_at: run.finished_at, chat_message_persisted: run.chatMessagePersisted, events: run.events }, null, 2), { mode: 0o600 });
    chmodSync(file, 0o600);
  }

  /** Ends a run at once; its process groups are reaped in the background (see run.terminated). */
  cancel(id) {
    const run = this.runs.get(id); if (!run || terminal.has(run.status)) return false;
    this.terminate(run, 'CANCELLED', 'CANCELLED', { provider_invocations: run.invocations }); return true;
  }

  /**
   * Ends every active run before the API exits and resolves only once every
   * process group the runner started is confirmed gone or reported UNCONFIRMED
   * (bounded by killGraceMs + terminationConfirmMs), so nothing is orphaned silently.
   */
  async shutdown() {
    for (const run of this.runs.values()) {
      if (terminal.has(run.status)) continue;
      this.terminate(run, 'INTERRUPTED', 'FAILED', { error: 'RUN_INTERRUPTED_BY_SHUTDOWN', provider_invocations: run.invocations });
    }
    const outcomes = await Promise.all(this.children);
    await Promise.all([...this.runs.values()].map(run => run.terminated));
    return { process_termination: LiveRunner.termination(outcomes) };
  }
}
