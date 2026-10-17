// Changed-file inventory and write-scope audit for a provider worktree (M0-S1, contract C6).
//
// The inventory is built from a no-follow filesystem walk compared with the base commit's tree.
// It never trusts the provider-writable index, so ignored, assume-unchanged, skip-worktree and
// intent-to-add tricks cannot hide a change. `.gitignore` is used only to label entries, never to
// exclude them. A clean report is NOT evidence of sandbox isolation: it only describes the final
// worktree state after the provider has exited.
import { createHash } from 'node:crypto';
import { closeSync, constants, fstatSync, lstatSync, openSync, readdirSync, readlinkSync, readSync } from 'node:fs';
import { join } from 'node:path';
import { PROTECTED_PATHS } from './contracts.mjs';
import { verifyIdentity } from './safe-git.mjs';

const fail = (code, detail) => { const error = new Error(`ORCH_M0S_${code}`); if (detail !== undefined) error.detail = detail; throw error; };
export const SCOPE_AUDIT_SCHEMA = 'orchestor.scope-audit/v1';
export const VIOLATION_CODES = Object.freeze(['GIT_METADATA', 'NESTED_GIT_METADATA', 'UNEXPECTED_SYMLINK', 'UNSAFE_FILE_TYPE', 'UNSAFE_PATH', 'PROTECTED_PATH', 'SENSITIVE_PATH', 'OUT_OF_SCOPE', 'DELETION_NOT_ALLOWED']);
const DEFAULT_LIMITS = Object.freeze({ maxEntries: 50_000, maxFileBytes: 64 * 1024 * 1024, maxTotalBytes: 512 * 1024 * 1024 });
const SENSITIVE = /(^|\/)(?:\.env(?:\.[^/]*)?|[^/]+\.(?:pem|key|p12|p8|pfx)|id_(?:rsa|dsa|ecdsa|ed25519)(?:\.pub)?|[^/]*credentials[^/]*|\.netrc|\.npmrc|\.pypirc)$/i;
const SPECIAL_BITS = 0o7000;

/** Same semantics as the engine's rule set: `dir/**` covers `dir` and everything below it; otherwise exact. */
export function scopeAllows(scope, path) {
  return scope.some(rule => rule.endsWith('/**') ? path === rule.slice(0, -3) || path.startsWith(rule.slice(0, -2)) : path === rule);
}
function checkScope(scope) {
  if (!Array.isArray(scope) || scope.length < 1 || scope.length > 64) fail('SCOPE_RULES');
  for (const rule of scope) {
    const raw = typeof rule === 'string' && rule.endsWith('/**') ? rule.slice(0, -3) : rule;
    if (typeof rule !== 'string' || !raw || raw.startsWith('/') || raw.includes('\\') || raw.includes('//') || /[\x00-\x1f*?[\]{}]/.test(raw) || raw.split('/').some(part => part === '.' || part === '..' || part === '')) fail('SCOPE_RULES', rule);
  }
  return [...scope];
}
const isProtected = path => { const lower = path.toLocaleLowerCase('en-US'); return PROTECTED_PATHS.some(value => lower === value || lower.startsWith(`${value}/`)); };
const unsafeName = name => /[\x00-\x1f\x7f\\]/.test(name) || name !== name.normalize('NFC');

function blobId(format, bytes) {
  return createHash(format).update(`blob ${bytes.length}\0`).update(bytes).digest('hex');
}
function readRegular(path, stat, maxBytes) {
  if (stat.size > maxBytes) fail('SCOPE_UNVERIFIABLE', { reason: 'FILE_TOO_LARGE', path });
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK);
  try {
    const opened = fstatSync(fd);
    if (!opened.isFile() || opened.ino !== stat.ino || opened.dev !== stat.dev || opened.size !== stat.size) fail('SCOPE_UNVERIFIABLE', { reason: 'CONCURRENT_MODIFICATION', path });
    const bytes = Buffer.alloc(opened.size); let offset = 0;
    while (offset < bytes.length) { const read = readSync(fd, bytes, offset, bytes.length - offset, offset); if (!read) break; offset += read; }
    if (offset !== bytes.length) fail('SCOPE_UNVERIFIABLE', { reason: 'SHORT_READ', path });
    return bytes;
  } finally { closeSync(fd); }
}

function baseTree(git, baseSha) {
  if (typeof baseSha !== 'string' || !/^(?:[0-9a-f]{40}|[0-9a-f]{64})$/.test(baseSha)) fail('SCOPE_BASE', baseSha);
  const format = git.run(['rev-parse', '--show-object-format']).trim();
  if (!['sha1', 'sha256'].includes(format) || baseSha.length !== (format === 'sha1' ? 40 : 64)) fail('SCOPE_BASE', format);
  if (git.run(['cat-file', '-t', baseSha]).trim() !== 'commit') fail('SCOPE_BASE', baseSha);
  const entries = new Map();
  for (const record of git.run(['ls-tree', '-r', '-z', '--full-tree', baseSha]).split('\0').filter(Boolean)) {
    const match = /^(\d{6}) (blob|commit|tree) ([0-9a-f]+)\t(.+)$/s.exec(record); if (!match) fail('SCOPE_UNVERIFIABLE', { reason: 'BASE_TREE_FORMAT' });
    const [, mode, type, oid, path] = match;
    if (type !== 'blob' || !['100644', '100755', '120000'].includes(mode)) fail('SCOPE_UNVERIFIABLE', { reason: 'BASE_ENTRY_TYPE', path, mode });
    entries.set(path, { mode, oid });
  }
  return { format, entries };
}

// No-follow walk. Returns every entry except the identity's own top-level `.git`.
function walk(identity, limits) {
  const root = identity.workTree; const found = []; const stack = [''];
  while (stack.length) {
    const directory = stack.pop(); let names;
    try { names = readdirSync(directory ? join(root, directory) : root); } catch (error) { fail('SCOPE_UNVERIFIABLE', { reason: error.code ?? 'READDIR', path: directory || '.' }); }
    if (directory && !names.length) found.push({ path: directory, kind: 'empty_directory' });
    for (const name of names.sort()) {
      const path = directory ? `${directory}/${name}` : name; const absolute = join(root, path);
      if (found.length >= limits.maxEntries) fail('SCOPE_UNVERIFIABLE', { reason: 'TOO_MANY_ENTRIES' });
      let stat; try { stat = lstatSync(absolute); } catch (error) { fail('SCOPE_UNVERIFIABLE', { reason: error.code ?? 'LSTAT', path }); }
      if (!directory && name === '.git') {
        const expected = identity.kind === 'worktree' ? stat.isFile() && !stat.isSymbolicLink() : stat.isDirectory() && absolute === identity.gitDir;
        if (!expected) found.push({ path, kind: 'git_metadata', stat });
        continue;
      }
      if (stat.isDirectory()) { found.push({ path, kind: 'directory', stat }); stack.push(path); }
      else found.push({ path, kind: stat.isFile() ? 'file' : stat.isSymbolicLink() ? 'symlink' : 'other', stat });
    }
  }
  return found;
}
const shape = entries => entries.map(entry => `${entry.path}\0${entry.kind}\0${entry.stat?.ino ?? ''}\0${entry.stat?.size ?? ''}\0${entry.stat?.mtimeMs ?? ''}\0${entry.stat?.ctimeMs ?? ''}`).join('\n');

/**
 * Audits the worktree bound to `git.identity` against `baseSha` and `writeScope`.
 * Fails closed (throws) when the state cannot be verified; returns a report whose
 * `ok` is true only when there are no violations. The caller must ensure the provider has exited.
 */
export function auditWorktreeScope({ git, baseSha, writeScope, allowDeletions = false, limits: overrides = {} } = {}) {
  if (!git?.identity || typeof git.run !== 'function') fail('SCOPE_OPTIONS');
  const limits = { ...DEFAULT_LIMITS, ...overrides }; if (Object.values(limits).some(value => !Number.isInteger(value) || value < 1)) fail('SCOPE_OPTIONS');
  const scope = checkScope(writeScope); const identity = git.identity;
  verifyIdentity(identity);
  const base = baseTree(git, baseSha);
  const first = walk(identity, limits); const seen = new Set(); const changes = []; const violations = []; let total = 0;
  const violate = (code, path, detail) => violations.push(detail === undefined ? { code, path } : { code, path, detail });
  const prefixOfBase = path => { for (const key of base.entries.keys()) if (key.startsWith(`${path}/`)) return true; return false; };

  for (const entry of first) {
    const { path } = entry; const before = base.entries.get(path);
    if (path.split('/').some(unsafeName)) violate('UNSAFE_PATH', path);
    if (entry.kind === 'git_metadata') { violate('GIT_METADATA', path); continue; }
    if (path.split('/').some(part => part.toLowerCase() === '.git')) violate('NESTED_GIT_METADATA', path);
    if (entry.kind === 'directory') { if (before) changes.push({ path, change: 'type_changed', kind: 'directory' }); continue; }
    if (entry.kind === 'empty_directory') { if (!prefixOfBase(path)) changes.push({ path, change: 'added', kind: 'directory' }); continue; }
    seen.add(path);
    if (entry.kind === 'other') { violate('UNSAFE_FILE_TYPE', path, 'special_file'); changes.push({ path, change: before ? 'type_changed' : 'added', kind: 'other' }); continue; }
    if (entry.kind === 'symlink') {
      let target; try { target = readlinkSync(join(identity.workTree, path)); } catch { fail('SCOPE_UNVERIFIABLE', { reason: 'READLINK', path }); }
      const oid = blobId(base.format, Buffer.from(target));
      if (before?.mode === '120000' && before.oid === oid) continue;
      violate('UNEXPECTED_SYMLINK', path); changes.push({ path, change: before ? (before.mode === '120000' ? 'modified' : 'type_changed') : 'added', kind: 'symlink' }); continue;
    }
    const { stat } = entry;
    if (stat.nlink !== 1) violate('UNSAFE_FILE_TYPE', path, 'hard_link');
    if (stat.mode & SPECIAL_BITS) violate('UNSAFE_FILE_TYPE', path, 'special_mode_bits');
    total += stat.size; if (total > limits.maxTotalBytes) fail('SCOPE_UNVERIFIABLE', { reason: 'TOTAL_TOO_LARGE' });
    const bytes = readRegular(join(identity.workTree, path), stat, limits.maxFileBytes);
    const mode = stat.mode & 0o111 ? '100755' : '100644'; const oid = blobId(base.format, bytes);
    const record = { path, kind: 'file', mode, size: bytes.length, sha256: createHash('sha256').update(bytes).digest('hex') };
    if (!before) changes.push({ ...record, change: 'added' });
    else if (before.mode === '120000') changes.push({ ...record, change: 'type_changed' });
    else if (before.oid !== oid) changes.push({ ...record, change: 'modified' });
    else if (before.mode !== mode) changes.push({ ...record, change: 'mode_changed' });
  }
  for (const [path, before] of base.entries) if (!seen.has(path)) changes.push({ path, change: 'deleted', kind: before.mode === '120000' ? 'symlink' : 'file' });

  // Stability: the walk must be identical after hashing, otherwise something is still writing.
  if (shape(walk(identity, limits)) !== shape(first)) fail('SCOPE_UNVERIFIABLE', { reason: 'CONCURRENT_MODIFICATION' });

  // Labelling only: which changed paths the worktree's own ignore rules would hide from `git status`.
  const candidates = changes.filter(change => change.change !== 'deleted').map(change => change.path);
  const ignored = new Set(candidates.length ? git.run(['check-ignore', '--no-index', '-z', '--stdin'], { input: `${candidates.join('\0')}\0`, allowExitCodes: [1] }).split('\0').filter(Boolean) : []);

  for (const change of changes) {
    change.ignored = ignored.has(change.path); change.in_scope = scopeAllows(scope, change.path);
    if (isProtected(change.path)) violate('PROTECTED_PATH', change.path);
    if (SENSITIVE.test(change.path)) violate('SENSITIVE_PATH', change.path);
    if (!change.in_scope) violate('OUT_OF_SCOPE', change.path);
    if (change.change === 'deleted' && !allowDeletions) violate('DELETION_NOT_ALLOWED', change.path);
  }
  verifyIdentity(identity);
  changes.sort((a, b) => a.path < b.path ? -1 : a.path > b.path ? 1 : 0);
  const order = code => VIOLATION_CODES.indexOf(code);
  violations.sort((a, b) => order(a.code) - order(b.code) || (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
  return Object.freeze({ schema: SCOPE_AUDIT_SCHEMA, ok: violations.length === 0, base_sha: baseSha, object_format: base.format, write_scope: scope, changes, violations, proves_isolation: false });
}

/** Throws ORCH_M0S_SCOPE_VIOLATION unless the report is clean. */
export function assertScopeClean(report) {
  if (!report || report.schema !== SCOPE_AUDIT_SCHEMA || report.ok !== true || report.violations.length) fail('SCOPE_VIOLATION', report?.violations ?? null);
  return report;
}
