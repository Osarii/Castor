import { createHash } from 'node:crypto';

export const PLAN_SCHEMA = 'orchestor.plan/v2';
export const STATE_SCHEMA = 'orchestor.state/v2';
export const PROTECTED_PATHS = ['.git', '.osari', '.orchestor', '.worktrees', 'contracts', 'orchestor.md', 'agents.md', 'claude.md', '.cursorrules', 'docs/rules'];
const sha256 = value => createHash('sha256').update(value).digest('hex');
const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };

export function canonicalJson(value) {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(',')}]`;
  if (!value || typeof value !== 'object') return JSON.stringify(value);
  return `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${canonicalJson(value[key])}`).join(',')}}`;
}
export const planHash = plan => sha256(`orchestor.plan/v2\n${canonicalJson(plan)}\n`);
export const approvalHash = (planSha, baseSha) => sha256(`orchestor.approval/v2\n${planSha}\n${baseSha}\n`);
export const receiptHash = receipt => sha256(`orchestor.receipt/v2\n${canonicalJson(receipt)}\n`);
export const isGitSha = value => typeof value === 'string' && /^[0-9a-f]{40}$/.test(value);

function text(value, field, min = 1, max = 500) {
  if (typeof value !== 'string' || value !== value.trim() || value.length < min || value.length > max || /[\x00-\x1f\x7f]/.test(value)) fail(field);
  return value;
}
function budget(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value) || Object.keys(value).some(key => !['timeout_ms', 'context_bytes', 'output_bytes'].includes(key))) fail('BUDGET');
  for (const key of ['timeout_ms', 'context_bytes', 'output_bytes']) if (!Number.isInteger(value[key]) || value[key] < 1 || value[key] > (key === 'timeout_ms' ? 3_600_000 : 1_048_576)) fail('BUDGET');
  return { timeout_ms: value.timeout_ms, context_bytes: value.context_bytes, output_bytes: value.output_bytes };
}
function command(value) {
  if (!Array.isArray(value) || value.length < 1 || value.length > 24 || !value.every(part => typeof part === 'string' && part.length > 0 && part.length <= 500 && !/[\x00-\x1f\x7f]/.test(part))) fail('COMMAND');
  return [...value];
}
function safePath(value) {
  text(value, 'UNSAFE_PATH', 1, 240);
  if (value.startsWith('/') || value.includes('\\') || value.split('/').includes('..') || value.includes('//') || /[*?\[\]{}]/.test(value.replace(/\*\*$/,''))) fail('UNSAFE_PATH');
  const raw = value.endsWith('/**') ? value.slice(0, -3) : value;
  const normalized = raw.toLocaleLowerCase('en-US');
  if (PROTECTED_PATHS.some(path => normalized === path || normalized.startsWith(`${path}/`))) fail('PROTECTED_PATH');
  if (!raw || raw.split('/').some(part => !/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(part))) fail('UNSAFE_PATH');
  if (/(^|\/)(?:\.env(?:\.|$)|[^/]+\.(?:pem|key|p12|p8))$/i.test(raw)) fail('PROTECTED_PATH');
  return value;
}
function overlaps(a, b) {
  const left = a.replace(/\/\*\*$/, '').toLocaleLowerCase('en-US');
  const right = b.replace(/\/\*\*$/, '').toLocaleLowerCase('en-US');
  return left === right || left.startsWith(`${right}/`) || right.startsWith(`${left}/`);
}

export function validatePlan(input) {
  if (!input || typeof input !== 'object' || Array.isArray(input)) fail('PLAN_OBJECT');
  const allowed = ['schema', 'objective', 'disposable_only', 'tasks'];
  if (Object.keys(input).some(key => !allowed.includes(key)) || allowed.some(key => !(key in input))) fail('PLAN_FIELDS');
  if (input.schema !== PLAN_SCHEMA || input.disposable_only !== true) fail('PLAN_HEADER');
  const objective = text(input.objective, 'OBJECTIVE', 12, 1200);
  if (!Array.isArray(input.tasks) || input.tasks.length < 1 || input.tasks.length > 64) fail('TASK_COUNT');
  const ids = new Set(); const scopes = [];
  const tasks = input.tasks.map(task => {
    const taskFields = ['id', 'owner', 'write_scope', 'depends_on', 'acceptance_criteria', 'provider', 'verification_commands'];
    if (!task || typeof task !== 'object' || Array.isArray(task) || Object.keys(task).some(key => !taskFields.includes(key)) || taskFields.some(key => !(key in task))) fail('TASK_FIELDS');
    const id = text(task.id, 'TASK_ID', 3, 64);
    if (!/^[a-z0-9][a-z0-9-]*$/.test(id) || ids.has(id)) fail('TASK_ID');
    ids.add(id);
    const owner = text(task.owner, 'OWNER', 2, 128);
    if (!Array.isArray(task.write_scope) || task.write_scope.length < 1 || task.write_scope.length > 16) fail('WRITE_SCOPE');
    const write_scope = task.write_scope.map(safePath);
    if (new Set(write_scope).size !== write_scope.length) fail('WRITE_SCOPE');
    for (const path of write_scope) {
      if (scopes.some(existing => overlaps(existing.path, path))) fail('OWNERSHIP_OVERLAP');
      scopes.push({ id, path });
    }
    if (!Array.isArray(task.depends_on) || task.depends_on.length > 63 || !task.depends_on.every(value => typeof value === 'string')) fail('DEPENDENCIES');
    const depends_on = [...task.depends_on];
    if (new Set(depends_on).size !== depends_on.length || depends_on.includes(id)) fail('DEPENDENCIES');
    if (!Array.isArray(task.acceptance_criteria) || task.acceptance_criteria.length < 1 || task.acceptance_criteria.length > 16) fail('ACCEPTANCE');
    const acceptance_criteria = task.acceptance_criteria.map(value => text(value, 'ACCEPTANCE', 6, 500));
    if (!task.provider || typeof task.provider !== 'object' || Array.isArray(task.provider) || Object.keys(task.provider).some(key => !['name', 'model', 'budget'].includes(key))) fail('PROVIDER');
    const provider = { name: text(task.provider.name, 'PROVIDER', 4, 16), model: text(task.provider.model, 'MODEL', 1, 128), budget: budget(task.provider.budget) };
    if (!['codex', 'claude'].includes(provider.name)) fail('PROVIDER');
    if (!Array.isArray(task.verification_commands) || task.verification_commands.length < 1 || task.verification_commands.length > 12) fail('COMMAND');
    const verification_commands = task.verification_commands.map(command);
    return { id, owner, write_scope, depends_on, acceptance_criteria, provider, verification_commands };
  });
  for (const task of tasks) if (task.depends_on.some(id => !ids.has(id))) fail('MISSING_DEPENDENCY');
  return { schema: PLAN_SCHEMA, objective, disposable_only: true, tasks };
}
