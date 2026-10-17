import { randomUUID } from 'node:crypto';
import { mkdirSync, writeFileSync, readFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { repositoryIdentity, createSafeGit, restoreWorktreeIdentity } from '../src/safe-git.mjs';
import { auditWorktreeScope } from '../src/scope-audit.mjs';
import { provisionWorktree } from '../src/git-worktrees.mjs';
import { DagScheduler } from '../src/m0-dag-scheduler.mjs';
import { LiveProjects } from './live-projects.mjs';

const terminal = new Set(['VERIFIED', 'FAILED', 'CANCELLED']);
const finalText = (provider, output) => {
  if (provider === 'claude') { try { const value = JSON.parse(output); if (typeof value.result === 'string') return value.result; } catch {} }
  for (const line of output.trim().split('\n').reverse()) { try { const value = JSON.parse(line); if (typeof value.output === 'string') return value.output; if (typeof value.item?.text === 'string') return value.item.text; if (typeof value.item?.content === 'string') return value.item.content; } catch {} }
  return output;
};

export class LiveRunner {
  constructor(dataDir, { evidenceDir, providerTimeoutMs = 15 * 60_000, testTimeoutMs = 2 * 60_000, killGraceMs = 5_000, terminationConfirmMs = 2_000 } = {}) {
    const labRoot = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
    this.evidenceDir = evidenceDir ?? join(labRoot, 'evidence');
    this.providerTimeoutMs = providerTimeoutMs; this.testTimeoutMs = testTimeoutMs; this.killGraceMs = killGraceMs; this.terminationConfirmMs = terminationConfirmMs;
    this.projects = new LiveProjects(dataDir);
    this.runs = new Map();
    this.children = new Set();
    this.providerInvocations = 0;
  }

  listProjects() { return this.projects.list(); }
  createProject(name) { return this.projects.create(name); }

  start({ projectId, provider = 'codex', text, owner, sessionId, onFinish }) {
    if (!['codex', 'claude'].includes(provider)) throw new Error('PROVIDER_INVALID');
    const project = this.projects.get(projectId);
    const sourceGit = createSafeGit(repositoryIdentity({ repo: project.repoPath }));
    const baseSha = sourceGit.run(['rev-parse', 'HEAD']).trim();
    const taskId = `task-${randomUUID().replaceAll('-', '')}`;
    const worktree = provisionWorktree({ repo: project.repoPath, disposableRoot: project.root, worktreeRoot: project.worktreeRoot, taskId, baseSha });
    const identity = restoreWorktreeIdentity(worktree.git_identity, { repo: project.repoPath, worktree: worktree.path, name: taskId });
    const repoPath = worktree.path;
    const run = { id: randomUUID(), projectId, project, provider, repoPath, sourceRoot: project.repoPath, baseSha, taskId, worktree, gitIdentity: identity, packageJson: readFileSync(join(project.repoPath, 'package.json'), 'utf8'), prompt: text, owner, sessionId, onFinish, events: [], listeners: new Set(), cliReceipts: [], status: 'RUNNING', abort: null, children: new Set(), stopRequested: false, invocations: 0, started_at: new Date().toISOString() };
    this.runs.set(run.id, run);
    this.emit(run, 'run_started', { run_id: run.id, project_id: projectId, provider });
    run.plan = { schema: 'orchestor.plan/v2', objective: text, repository_root: project.repoPath, worktree_root: repoPath, allowed_paths: ['src/**', 'tests/**'], test_command: 'npm test', implementer: provider, auditor: provider === 'codex' ? 'claude' : 'codex' };
    this.emit(run, 'plan_created', run.plan);
    this.emit(run, 'worktree_created', { repository_root: project.repoPath, worktree_path: repoPath, base_sha: baseSha, branch: worktree.branch });
    this.schedule(run).then(({ state, result }) => {
      const status = state.status === 'WORKFLOW_COMPLETED' && result?.verified ? 'VERIFIED' : run.status === 'CANCELLED' ? 'CANCELLED' : 'FAILED';
      this.finish(run, status, { ...result, scheduler_status: state.status, provider_invocations: run.invocations });
    }).catch(error => this.finish(run, run.status === 'CANCELLED' ? 'CANCELLED' : 'FAILED', { error: error.message }));
    return run;
  }

  async schedule(run) {
    const provider = run.provider;
    const plan = { schema: 'orchestor.plan/v2', objective: run.prompt, disposable_only: true, tasks: [{
      id: run.taskId, owner: 'live-provider-dispatcher', write_scope: ['src/**', 'tests/**'], depends_on: [], acceptance_criteria: ['The requested behavior is implemented, independently audited, and deterministically verified.'],
      provider: { name: provider, model: 'cli-default', budget: { timeout_ms: 900000, context_bytes: 1048576, output_bytes: 1048576 } }, verification_commands: [['npm', 'test']],
    }] };
    const dispatcher = { dispatch: async () => {
      let result; try { result = await this.execute(run); } catch (error) { result = { error: error.message }; }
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
  spawnGroup(run, command, args, { timeoutMs, maxBytes = Infinity, tailBytes = Infinity, onChunk = () => {}, onStop = () => {} }) {
    const settled = new Promise(resolvePromise => {
      const child = spawn(command, args, { cwd: run.repoPath, env: { ...process.env, HOME: process.env.HOME }, detached: process.platform !== 'win32', stdio: ['ignore', 'pipe', 'pipe'] });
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

  async tests(run, phase) {
    if (terminal.has(run.status)) throw new Error(run.status);
    if (readFileSync(join(run.repoPath, 'package.json'), 'utf8') !== run.packageJson) throw new Error('PROJECT_TEST_COMMAND_CHANGED');
    this.emit(run, 'tests_started', { phase, command: 'npm test' });
    let eventBudget = 64_000;
    const result = await this.spawnGroup(run, 'npm', ['test'], { timeoutMs: this.testTimeoutMs, tailBytes: 64_000, onChunk: (stream, text) => {
      if (eventBudget <= 0) return;
      eventBudget -= Math.min(text.length, 500);
      this.emit(run, 'test_output', { phase, text: eventBudget > 0 ? text.slice(0, 500) : '[test output truncated]' });
    } });
    if (result.error) throw result.error;
    if (terminal.has(run.status)) throw new Error(run.status);
    if (result.termination === 'UNCONFIRMED') throw new Error('PROCESS_TERMINATION_UNCONFIRMED');
    // The runner prints its own summary last; earlier "# tests" text may come from the tests themselves.
    const summary = [...result.output.matchAll(/^# tests (\d+)$[\s\S]*?^# pass (\d+)$[\s\S]*?^# fail (\d+)$/gm)].at(-1);
    const report = { phase, command: 'npm test', exit_code: result.code, termination: result.termination, leaked_descendants: result.leaked_descendants, total: summary ? Number(summary[1]) : null, passed: summary ? Number(summary[2]) : null, failed: summary ? Number(summary[3]) : null, output: result.output.slice(-6000) };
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
    mkdirSync(this.evidenceDir, { recursive: true });
    writeFileSync(join(this.evidenceDir, `${run.id}.json`), JSON.stringify({ run_id: run.id, project_id: run.projectId, repo: run.sourceRoot, worktree: run.repoPath, plan: run.plan, implementer: result.implementer, auditor: result.auditor, provider_invocations: run.invocations, cli_receipts: run.cliReceipts, result, started_at: run.started_at, finished_at: run.finished_at, chat_message_persisted: run.chatMessagePersisted, events: run.events }, null, 2));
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
