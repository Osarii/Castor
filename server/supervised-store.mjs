import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { canonicalJson, isGitSha, planHash, validatePlan } from '../src/contracts.mjs';
import { validateDag } from '../src/dag.mjs';

export const SUPERVISED_SCHEMA = 'orchestor.supervised/v1';
const now = () => new Date().toISOString();
const digest = value => createHash('sha256').update(value).digest('hex');
const fail = code => { throw new Error(`ORCH_MVP_SUPERVISED_${code}`); };
const protectedPath = path => ['.git', '.osari', '.orchestor', '.worktrees', 'contracts', 'orchestor.md', 'agents.md', 'claude.md', '.cursorrules', 'docs/rules'].some(value => path === value || path.startsWith(`${value}/`));
const safePath = value => {
  if (typeof value !== 'string' || value.length < 1 || value.length > 240 || value.startsWith('/') || value.includes('\\') || value.includes('//') || value.split('/').some(part => !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(part))) fail('REPORT_PATH');
  const path = value.toLocaleLowerCase('en-US');
  if (value.split('/').includes('..') || protectedPath(path) || /(^|\/)(?:\.env(?:\.|$)|[^/]+\.(?:pem|key|p12|p8))$/i.test(value)) fail('REPORT_PATH');
  return value;
};
const allows = (scope, path) => scope.some(rule => rule.endsWith('/**') ? path === rule.slice(0, -3) || path.startsWith(rule.slice(0, -2)) : path === rule);
const clean = (value, code, max) => { if (typeof value !== 'string' || value !== value.trim() || !value || value.length > max || /[\x00-\x1f\x7f]/.test(value)) fail(code); return value; };

export function handoffFor({ workflow, task }) {
  const payload = { schema: SUPERVISED_SCHEMA, workflow_id: workflow.id, project_id: workflow.project_id, base_sha: workflow.base_sha, specification_sha: workflow.specification_sha, task, execution_authorization: 'NOT_GRANTED', visual_design_owner: task.provider.name === 'claude' ? 'claude_code' : 'human_operator', technical_logic_owner: task.provider.name === 'codex' ? 'codex_cli' : 'human_operator', shared_entrypoint_owner: 'human_operator' };
  const sha = digest(`orchestor.supervised/handoff/v1\n${canonicalJson(payload)}\n`);
  const brief = task.provider.name === 'claude' ? `\nClaude visual brief: visual_design_owner=claude_code; technical_logic_owner=codex_cli; shared_entrypoint_owner=human_operator. Inspect locally available skills before use; when available, frontend-design and ui-ux-pro-max are required for this visual task. References (informational only): https://21st.dev/ https://uiverse.io/ https://github.com/Osarii/test_1 https://github.com/Osarii/test_1/blob/main/PROJECT.md https://www.facebook.com/people/Jovenes-contra-la-violencia-Honduras/100064690088664/?ref=1 https://www.facebook.com/permalink.php?story_fbid=pfbid02dWmtC6MwN6q9eSkZkVySsx5GHrjtff3J1bNJUGKH8o5dW4cqqZogzkTy5UmEaDNVl&id=100064690088664&rdid=CpJ36dcvXaFpgBQn https://news.un.org/es/story/2022/12/1517632 https://coolors.co/f08700-f49f0a-efca08-00a6a6-bbdef0. Do not fetch references unless the operator separately authorizes it; do not copy components/assets without reviewing license and provenance.\n` : '\nCodex CLI owns logic/data only; it does not own JCVH appearance, layout, CSS, branding, or visual assets.\n';
  const markdown = `# ORCHESTOR supervised operator handoff\n\nStatus: READY_FOR_OPERATOR (manual supervised MVP; no host sandbox attestation and no autonomous inference).\n\n- Task: ${task.id}\n- Provider: ${task.provider.name}; model: ${task.provider.model} (plan-declared, not provider-authenticated)\n- Registered disposable project: ${workflow.project_id}\n- Base Git SHA: ${workflow.base_sha}\n- Allowed paths: ${task.write_scope.join(', ')}\n- Forbidden: ORCHESTOR, shared entrypoints, configuration, protected paths, and every path outside the allowed scope.\n- Objective: ${workflow.objective}\n- Acceptance: ${task.acceptance_criteria.join(' | ')}\n- Verification commands to run personally: ${task.verification_commands.map(command => command.join(' ')).join(' ; ')}\n\nOpen a separate Terminal in the operator-approved disposable worktree, inspect the exact base SHA, and personally launch the official ${task.provider.name} CLI. ORCHESTOR must not launch it. After reviewing the diff, record only changed paths, test output, notes, and the operator-declared result in ORCHESTOR.\n${brief}\nHandoff SHA: ${sha}\n`;
  return { ...payload, handoff_sha: sha, markdown: markdown.replace('Status: READY_FOR_OPERATOR (manual supervised MVP; no host sandbox attestation and no autonomous inference).', 'Status: READY_FOR_OPERATOR (manual supervised MVP; no host sandbox attestation and no autonomous inference).\n\nThis document does not authorize ORCHESTOR or any provider to execute an agent.') };
}

export class SupervisedStore {
  constructor(dataDir, DatabaseSync) {
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    this.db = new DatabaseSync(join(dataDir, 'supervised.db'));
    this.db.exec('PRAGMA journal_mode = WAL; CREATE TABLE IF NOT EXISTS workflows (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, owner_digest TEXT NOT NULL, project_id TEXT NOT NULL, objective TEXT NOT NULL, plan_json TEXT NOT NULL, plan_sha TEXT NOT NULL, specification_sha TEXT NOT NULL, base_sha TEXT NOT NULL, created_at TEXT NOT NULL); CREATE TABLE IF NOT EXISTS reports (id TEXT PRIMARY KEY, workflow_id TEXT NOT NULL, task_id TEXT NOT NULL, report_json TEXT NOT NULL, report_sha TEXT NOT NULL, created_at TEXT NOT NULL, UNIQUE(workflow_id, task_id)); CREATE TABLE IF NOT EXISTS activity (seq INTEGER PRIMARY KEY AUTOINCREMENT, workflow_id TEXT NOT NULL, task_id TEXT, kind TEXT NOT NULL, payload_json TEXT NOT NULL, created_at TEXT NOT NULL); CREATE INDEX IF NOT EXISTS supervised_owner ON workflows(session_id, owner_digest, created_at DESC);');
  }
  close() { this.db.close(); }
  event(workflowId, taskId, kind, payload = {}) { const created_at = now(); this.db.prepare('INSERT INTO activity (workflow_id, task_id, kind, payload_json, created_at) VALUES (?, ?, ?, ?, ?)').run(workflowId, taskId, kind, canonicalJson(payload), created_at); return { task_id: taskId, kind, ...payload, created_at }; }
  workflow(row) { return row && { id: row.id, schema: SUPERVISED_SCHEMA, project_id: row.project_id, objective: row.objective, plan: JSON.parse(row.plan_json), plan_sha: row.plan_sha, specification_sha: row.specification_sha, base_sha: row.base_sha, created_at: row.created_at, reports: this.db.prepare('SELECT * FROM reports WHERE workflow_id=? ORDER BY created_at').all(row.id).map(report => ({ id: report.id, task_id: report.task_id, ...JSON.parse(report.report_json), report_sha: report.report_sha, created_at: report.created_at })), activity: this.db.prepare('SELECT task_id, kind, payload_json, created_at FROM activity WHERE workflow_id=? ORDER BY seq').all(row.id).map(event => ({ task_id: event.task_id, kind: event.kind, ...JSON.parse(event.payload_json), created_at: event.created_at })) }; }
  get(sessionId, owner) { return this.workflow(this.db.prepare('SELECT * FROM workflows WHERE session_id=? AND owner_digest=? ORDER BY created_at DESC LIMIT 1').get(sessionId, owner)) ?? null; }
  prepare({ sessionId, owner, projectId, objective, plan, specificationSha, baseSha }) {
    try { plan = validatePlan(plan); validateDag(plan); } catch { fail('PLAN_INVALID'); }
    if (!isGitSha(baseSha)) fail('BASE_SHA'); clean(specificationSha, 'SPECIFICATION_SHA', 64);
    const id = randomUUID(), createdAt = now(), hash = planHash(plan);
    this.db.prepare('INSERT INTO workflows VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)').run(id, sessionId, owner, projectId, objective, canonicalJson(plan), hash, specificationSha, baseSha, createdAt);
    this.event(id, null, 'PLAN_PREPARED', { plan_sha: hash, base_sha: baseSha });
    return this.get(sessionId, owner);
  }
  handoff(sessionId, owner, taskId) { const workflow = this.get(sessionId, owner); const task = workflow?.plan.tasks.find(value => value.id === taskId); if (!workflow || !task) fail('TASK_NOT_FOUND'); const handoff = handoffFor({ workflow, task }); if (!workflow.activity.some(event => event.task_id === taskId && event.kind === 'READY_FOR_OPERATOR')) this.event(workflow.id, taskId, 'READY_FOR_OPERATOR', { provider: task.provider.name, handoff_sha: handoff.handoff_sha }); return handoff; }
  report({ sessionId, owner, taskId, report, currentSha }) {
    const workflow = this.get(sessionId, owner); const task = workflow?.plan.tasks.find(value => value.id === taskId);
    if (!workflow || !task) fail('TASK_NOT_FOUND'); if (workflow.base_sha !== currentSha) fail('STALE_BASE_SHA');
    const allowed = ['provider', 'model', 'base_sha', 'commit_sha', 'changed_paths', 'test_output', 'notes', 'synthetic'];
    if (!report || typeof report !== 'object' || Array.isArray(report) || Object.keys(report).some(key => !allowed.includes(key))) fail('REPORT_INVALID');
    if (report.provider !== task.provider.name || clean(report.model, 'REPORT_MODEL', 128) === undefined || report.base_sha !== workflow.base_sha || !isGitSha(report.commit_sha)) fail('REPORT_BINDING');
    if (!Array.isArray(report.changed_paths) || !report.changed_paths.length || report.changed_paths.length > 256 || new Set(report.changed_paths).size !== report.changed_paths.length) fail('REPORT_PATH');
    const changed_paths = report.changed_paths.map(safePath); if (changed_paths.some(path => !allows(task.write_scope, path))) fail('REPORT_SCOPE');
    if (typeof report.test_output !== 'string' || Buffer.byteLength(report.test_output) > 32 * 1024 || typeof report.notes !== 'string' || Buffer.byteLength(report.notes) > 8 * 1024 || typeof report.synthetic !== 'boolean') fail('REPORT_INVALID');
    const record = { schema: SUPERVISED_SCHEMA, status: 'EXTERNAL_RUN_REPORTED', evidence: report.synthetic ? 'SYNTHETIC_OPERATOR_EVIDENCE_DEMO_NOT_A_PROVIDER_RECEIPT' : 'OPERATOR_SUPPLIED_EVIDENCE_NOT_A_PROVIDER_RECEIPT', ...report, changed_paths };
    const reportSha = digest(`orchestor.supervised/report/v1\n${canonicalJson(record)}\n`);
    try { this.db.prepare('INSERT INTO reports VALUES (?, ?, ?, ?, ?, ?)').run(randomUUID(), workflow.id, taskId, canonicalJson(record), reportSha, now()); } catch { fail('REPORT_CONFLICT'); }
    this.event(workflow.id, taskId, 'EXTERNAL_RUN_REPORTED', { provider: report.provider, model: report.model, changed_file_count: changed_paths.length, commit_sha: report.commit_sha, report_sha: reportSha, synthetic: report.synthetic }); this.event(workflow.id, taskId, 'VALIDATION_PENDING');
    return this.get(sessionId, owner);
  }
  review({ sessionId, owner, taskId, state, commitSha }) {
    const workflow = this.get(sessionId, owner); const report = workflow?.reports.find(value => value.task_id === taskId); if (!workflow || !report) fail('REPORT_REQUIRED');
    if (!['VERIFIED_BY_OPERATOR', 'INTEGRATED_LOCAL'].includes(state)) fail('REVIEW_STATE');
    if (state === 'INTEGRATED_LOCAL' && (!isGitSha(commitSha) || commitSha !== report.commit_sha)) fail('INTEGRATION_SHA');
    this.event(workflow.id, taskId, state, state === 'INTEGRATED_LOCAL' ? { commit_sha: commitSha, evidence: 'OPERATOR_DECLARED_HEAD_CHECK' } : { evidence: 'OPERATOR_REVIEW' });
    return this.get(sessionId, owner);
  }
}
