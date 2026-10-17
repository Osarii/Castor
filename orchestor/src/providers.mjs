import { createHash } from 'node:crypto';
import { existsSync, lstatSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { runCommand } from './broker.mjs';
import { isGitSha } from './contracts.mjs';
import { auditWorktreeScope, scopeAllows } from './scope-audit.mjs';

const fail = (code, detail) => { const error = new Error(`ORCH_M05B2_${code}`); if (detail !== undefined) error.detail = detail; throw error; };
const hash = value => createHash('sha256').update(value).digest('hex');
const inside = (root, path) => { const rel = relative(root, path); return rel && !rel.startsWith('..') && !rel.includes(`..${process.sep}`); };
function regularFile(root, target) {
  for (let current = target;; current = dirname(current)) { if (lstatSync(current).isSymbolicLink()) fail('PROPOSAL_SYMLINK'); if (current === root) break; }
  const stat = lstatSync(target); if (!stat.isFile() || realpathSync(target) !== target) fail('PROPOSAL_FILE_TYPE');
}
export const providerAdapter = name => {
  if (name === 'codex') return { version: ['--version'], args: ({ model, prompt }) => ['exec', '--json', '--sandbox', 'workspace-write', '--model', model, prompt], parse: output => {
    for (const line of output.trim().split('\n').reverse()) { try { const event = JSON.parse(line); if (typeof event.output === 'string') return event.output; if (typeof event.item?.text === 'string') return event.item.text; } catch {} } fail('PROVIDER_OUTPUT');
  } };
  if (name === 'claude') return { version: ['--version'], args: ({ model, prompt }) => ['-p', prompt, '--output-format', 'stream-json', '--model', model], parse: output => {
    for (const line of output.trim().split('\n').reverse()) { try { const event = JSON.parse(line); if (event.type === 'result' && typeof event.result === 'string') return event.result; } catch {} } fail('PROVIDER_OUTPUT');
  } };
  fail('PROVIDER');
};
function executable(path) {
  if (typeof path !== 'string' || !path.startsWith('/') || !existsSync(path) || lstatSync(path).isSymbolicLink()) fail('EXECUTABLE_IDENTITY');
  const canonical = realpathSync(path); if (canonical !== path) fail('EXECUTABLE_IDENTITY');
  return canonical;
}
export async function discoverProvider({ provider, executable: file, cwd, allowedRoot }) {
  const spec = providerAdapter(provider); const binary = executable(file); const result = await runCommand([binary, ...spec.version], { cwd, allowedRoot, timeoutMs: 5_000, maxOutputBytes: 4_096 });
  if (result.outcome !== 'COMPLETED' || !result.stdout.trim()) fail('PROVIDER_UNAVAILABLE');
  return { provider, executable: binary, executable_sha256: hash(readFileSync(binary)), version: result.stdout.trim().slice(0, 512) };
}
/**
 * `git` is a safe-git client bound to the worktree identity pinned at provisioning (pinnedWorktreeIdentity),
 * never one captured after the provider ran. The changed-file inventory is scope-audit's filesystem walk
 * against the base tree, so ignored files, index flags and unsafe file types cannot hide a change.
 * Acceptance describes the final worktree state only; it is not evidence of provider isolation.
 */
export function validateProposal({ proposalText, planSha, task, attemptId, baseSha, git }) {
  if (git?.identity?.kind !== 'worktree' || typeof git.run !== 'function') fail('PROPOSAL_UNVERIFIABLE');
  if (typeof proposalText !== 'string' || Buffer.byteLength(proposalText) > task.provider.budget.output_bytes) fail('PROPOSAL_OUTPUT');
  let proposal; try { proposal = JSON.parse(proposalText); } catch { fail('PROPOSAL_MALFORMED'); }
  const fields = ['schema', 'plan_sha', 'task_id', 'attempt_id', 'provider', 'model', 'base_sha', 'files', 'execution_receipt'];
  if (!proposal || typeof proposal !== 'object' || Array.isArray(proposal) || Object.keys(proposal).length !== fields.length || fields.some(key => !(key in proposal)) || proposal.schema !== 'orchestor.proposal/v1') fail('PROPOSAL_MALFORMED');
  if (proposal.plan_sha !== planSha || proposal.task_id !== task.id || proposal.attempt_id !== attemptId || proposal.provider !== task.provider.name || proposal.model !== task.provider.model || proposal.base_sha !== baseSha || !isGitSha(baseSha)) fail('PROPOSAL_BINDING');
  if (!proposal.execution_receipt || typeof proposal.execution_receipt !== 'object' || Array.isArray(proposal.execution_receipt)) fail('PROPOSAL_RECEIPT');
  if (!Array.isArray(proposal.files) || proposal.files.length < 1 || proposal.files.length > 256) fail('PROPOSAL_FILES');
  const root = git.identity.workTree; const listed = new Map();
  for (const file of proposal.files) {
    if (!file || typeof file !== 'object' || Object.keys(file).length !== 2 || typeof file.path !== 'string' || !/^[0-9a-f]{64}$/.test(file.sha256) || file.path.startsWith('/') || file.path.includes('..') || !scopeAllows(task.write_scope, file.path) || listed.has(file.path)) fail('PROPOSAL_SCOPE');
    listed.set(file.path, file.sha256); const target = resolve(root, file.path); if (!inside(root, target) || !existsSync(target)) fail('PROPOSAL_FILE_MISSING'); regularFile(root, target); const bytes = readFileSync(target); if (bytes.includes(0) || hash(bytes) !== file.sha256) fail('PROPOSAL_CONTENT');
  }
  // Identity tampering and unverifiable states propagate as ORCH_M0S_* errors (fail closed).
  const report = auditWorktreeScope({ git, baseSha, writeScope: task.write_scope });
  if (!report.ok) fail('PROPOSAL_FILES', report.violations);
  // Every change, including empty directories and mode-only changes, must be a listed regular file with the listed content.
  if (report.changes.length !== listed.size || report.changes.some(change => change.kind !== 'file' || !listed.has(change.path))) fail('PROPOSAL_FILES', report.changes.map(change => change.path));
  if (report.changes.some(change => change.sha256 !== listed.get(change.path))) fail('PROPOSAL_CONTENT');
  return proposal;
}
export async function executeProvider({ task, planSha, attemptId, baseSha, worktree, executable: file, prompt, isolation, signal }) {
  if (!isolation || isolation.status !== 'VERIFIED' || typeof isolation.wrap !== 'function') fail('ISOLATION_UNAVAILABLE');
  if (typeof prompt !== 'string' || Buffer.byteLength(prompt) > task.provider.budget.context_bytes) fail('CONTEXT_BUDGET');
  const spec = providerAdapter(task.provider.name); const binary = executable(file); const argv = isolation.wrap([binary, ...spec.args({ model: task.provider.model, prompt })], { worktree });
  if (!Array.isArray(argv) || !argv.length || argv.some(value => typeof value !== 'string' || !value)) fail('ISOLATION_UNAVAILABLE');
  const result = await runCommand(argv, { cwd: worktree, allowedRoot: worktree, timeoutMs: task.provider.budget.timeout_ms, maxOutputBytes: task.provider.budget.output_bytes, signal });
  const receipt = { provider: task.provider.name, model: task.provider.model, executable_sha256: hash(readFileSync(binary)), outcome: result.outcome, exit_code: result.code, signal: result.signal, stdout_bytes: result.stdout_bytes, stderr_bytes: result.stderr_bytes };
  if (result.outcome !== 'COMPLETED') return { ok: false, error: result.outcome, receipt };
  return { ok: true, proposalText: spec.parse(result.stdout), receipt };
}
