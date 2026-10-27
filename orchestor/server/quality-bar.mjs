import { createHash } from 'node:crypto';

const FILE = 'castor.quality.json';
const fail = (reason, detail = {}) => { const error = new Error('QUALITY_BAR_INVALID'); error.detail = { reason, ...detail }; throw error; };
const exact = (value, keys) => value && typeof value === 'object' && !Array.isArray(value) &&
  Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));

export function validateQualityBar(raw) {
  const bytes = Buffer.isBuffer(raw) ? raw : Buffer.from(String(raw ?? ''));
  if (bytes.length > 8192) fail('SIZE', { bytes: bytes.length, max_bytes: 8192 });
  let value;
  try { value = JSON.parse(bytes.toString('utf8')); } catch { fail('JSON'); }
  if (!exact(value, ['schema', 'rules']) || value.schema !== 'castor.quality/v1' ||
    !Array.isArray(value.rules) || value.rules.length > 25) fail('FORMAT');
  const ids = new Set();
  const rules = value.rules.map((rule, index) => {
    if (!exact(rule, ['id', 'applies_to', 'text', 'severity']) ||
      typeof rule.id !== 'string' || !/^[A-Z][A-Z0-9_]{2,40}$/.test(rule.id) ||
      !['backend', 'frontend', 'all'].includes(rule.applies_to) ||
      !['blocking', 'advisory'].includes(rule.severity) ||
      typeof rule.text !== 'string' || rule.text.length < 10 || rule.text.length > 300 ||
      rule.text !== rule.text.trim() || /[\x00-\x1f\x7f]/.test(rule.text)) fail('RULE', { index });
    if (ids.has(rule.id)) fail('DUPLICATE_ID', { id: rule.id });
    ids.add(rule.id);
    return Object.freeze({ ...rule });
  });
  return Object.freeze({ sha256: createHash('sha256').update(bytes).digest('hex'), rules: Object.freeze(rules) });
}

export function loadQualityBar(git, baseSha, { required = false } = {}) {
  if (git.run(['ls-tree', '--name-only', baseSha, '--', FILE]).trim() !== FILE) {
    if (required) fail('MISSING');
    return null;
  }
  const size = Number(git.run(['cat-file', '-s', `${baseSha}:${FILE}`]).trim());
  if (!Number.isSafeInteger(size) || size > 8192) fail('SIZE', { bytes: size, max_bytes: 8192 });
  return validateQualityBar(git.run(['show', `${baseSha}:${FILE}`], { encoding: 'buffer' }));
}

export const qualityForScope = (quality, writeScope) => quality?.rules.filter(rule => rule.applies_to === 'all' ||
  writeScope.some(file => file.toLowerCase().startsWith(`${rule.applies_to}/`))) ?? [];
export const qualityForPhase = (quality, phase) => quality?.rules.filter(rule =>
  phase.assignments.some(assignment => qualityForScope({ rules: [rule] }, assignment.write_scope).length)) ?? [];
export const qualityLines = rules => rules.map(rule => `${rule.id} [${rule.severity}]: ${rule.text}`).join('\n');

export function qualityFindings(answers, rules, assignments) {
  return answers.filter(answer => !answer.ok).map(answer => {
    const rule = rules.find(item => item.id === answer.id);
    const scopes = assignments.filter(item => qualityForScope({ rules: [rule] }, item.write_scope).length).flatMap(item => item.write_scope);
    const file = scopes.includes(answer.file) ? answer.file : scopes[0];
    return { file, problem: `QUALITY:${rule.id}: ${answer.note}`, fix: rule.text, severity: rule.severity };
  });
}
