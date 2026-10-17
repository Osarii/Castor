// M0 Codex provider readiness — PREFLIGHT ONLY.
// This module never spawns processes (no child_process import), never reads credential material,
// and never writes to the filesystem. It inspects metadata (lstat/realpath/readdir) and hashes
// only the provider executable and a caller-pinned config.toml.
import { createHash } from 'node:crypto';
import { closeSync, constants, lstatSync, openSync, readdirSync, readSync, realpathSync } from 'node:fs';
import { userInfo } from 'node:os';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';
import { canonicalJson } from './contracts.mjs';
import { verifyRuntimeIsolation } from './isolation.mjs';

export const READINESS_SCHEMA = 'orchestor.codex-readiness/v1';
export const AUTHORIZATION_TOKEN = 'I_AUTHORIZE_ORCHESTOR_INFERENCE';
export const DEFAULT_MANAGED_CONFIG_PATHS = Object.freeze(['/etc/codex']);
export const ALLOWED_CODEX_HOME_ENTRIES = Object.freeze(['auth.json', 'config.toml']);
export const ALLOWED_LAUNCH_ENV_KEYS = Object.freeze(['PATH', 'LANG', 'LC_ALL', 'HOME', 'CODEX_HOME', 'TMPDIR', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_STATE_HOME', 'XDG_CACHE_HOME', 'OPENAI_API_KEY', 'CODEX_API_KEY']);
const PATH_ENV_KEYS = ['HOME', 'CODEX_HOME', 'TMPDIR', 'XDG_CONFIG_HOME', 'XDG_DATA_HOME', 'XDG_STATE_HOME', 'XDG_CACHE_HOME'];
const API_KEY_ENV_KEYS = ['OPENAI_API_KEY', 'CODEX_API_KEY'];
const AUTH_METHODS = ['isolated_login', 'api_key_env'];

// Catalog order is the deterministic sort order of reported reasons.
export const REASON_CODES = Object.freeze([
  'INPUT_INVALID',
  'ISOLATION_ROOT_INVALID',
  'WORKTREE_INVALID',
  'EXECUTABLE_PATH_INVALID', 'EXECUTABLE_MISSING', 'EXECUTABLE_SYMLINK', 'EXECUTABLE_NOT_CANONICAL', 'EXECUTABLE_NOT_REGULAR', 'EXECUTABLE_NOT_EXECUTABLE',
  'EXECUTABLE_UNSAFE_OWNER', 'EXECUTABLE_UNSAFE_PERMISSIONS', 'EXECUTABLE_LOCATION_MISMATCH', 'EXECUTABLE_DIGEST_UNPINNED', 'EXECUTABLE_DIGEST_MISMATCH', 'EXECUTABLE_INTERPRETER_UNPINNED',
  'CODEX_HOME_PATH_INVALID', 'CODEX_HOME_MISSING', 'CODEX_HOME_SYMLINK', 'CODEX_HOME_NOT_CANONICAL', 'CODEX_HOME_NOT_DIRECTORY', 'CODEX_HOME_UNSAFE_OWNER', 'CODEX_HOME_UNSAFE_PERMISSIONS',
  'CODEX_HOME_IS_GLOBAL', 'CODEX_HOME_OUTSIDE_ISOLATION_ROOT', 'CODEX_HOME_OVERLAPS_WORKTREE', 'CODEX_HOME_UNEXPECTED_ENTRY', 'CODEX_HOME_ENTRY_SYMLINK', 'CODEX_HOME_ENTRY_UNSAFE',
  'CODEX_CONFIG_UNPINNED', 'CODEX_CONFIG_MISMATCH',
  'LAUNCH_ENV_UNEXPECTED_VARIABLE', 'LAUNCH_ENV_CODEX_HOME_UNBOUND', 'LAUNCH_ENV_HOME_NOT_ISOLATED', 'LAUNCH_ENV_INHERITED_CONFIG_PATH',
  'GLOBAL_CONFIG_DEPENDENCY', 'GLOBAL_CONFIG_UNVERIFIABLE',
  'AUTH_UNVERIFIED', 'AUTH_MATERIAL_MISSING', 'AUTH_MATERIAL_UNSAFE', 'AUTH_MATERIAL_SHARED',
  'ISOLATION_UNVERIFIED',
]);
export const PERMISSION_CODES = Object.freeze(['READINESS_NOT_MET', 'AUTHORIZATION_REQUIRED', 'AUTHORIZATION_INVALID']);

const sha256Hex = value => createHash('sha256').update(value).digest('hex');
const inside = (root, target) => { const rel = relative(root, target); return Boolean(rel) && !rel.startsWith('..') && !isAbsolute(rel); };
const overlaps = (a, b) => a === b || inside(a, b) || inside(b, a);
const absoluteNormalized = value => typeof value === 'string' && value.length > 0 && !/[\x00-\x1f]/.test(value) && isAbsolute(value) && resolve(value) === value;
const isPlainObject = value => Boolean(value) && typeof value === 'object' && !Array.isArray(value);
const lstatOrNull = path => { try { return lstatSync(path); } catch (error) { if (error.code === 'ENOENT' || error.code === 'ENOTDIR') return null; throw error; } };
const currentUid = () => (typeof process.getuid === 'function' ? process.getuid() : -1);

// Walks every path component; returns 'missing' | 'symlink' | 'not_canonical' | 'ok' (never follows links).
function physicalState(path) {
  const leaf = lstatOrNull(path); if (!leaf) return { state: 'missing' };
  for (let current = path;; current = dirname(current)) {
    const stat = lstatOrNull(current); if (!stat) return { state: 'missing' };
    if (stat.isSymbolicLink()) return { state: 'symlink' };
    if (dirname(current) === current) break;
  }
  if (realpathSync(path) !== path) return { state: 'not_canonical' };
  return { state: 'ok', stat: leaf };
}

function fileDigest(path) {
  const hash = createHash('sha256'); const buffer = Buffer.alloc(1 << 20); const fd = openSync(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  try { for (let read; (read = readSync(fd, buffer, 0, buffer.length, null)) > 0;) hash.update(buffer.subarray(0, read)); } finally { closeSync(fd); }
  return hash.digest('hex');
}

function shebang(path) {
  const buffer = Buffer.alloc(256); const fd = openSync(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  let read; try { read = readSync(fd, buffer, 0, buffer.length, 0); } finally { closeSync(fd); }
  if (read < 2 || buffer[0] !== 0x23 || buffer[1] !== 0x21) return null;
  return buffer.subarray(2, read).toString('latin1').split('\n')[0].trim().slice(0, 128);
}

// Metadata-only fingerprint of global Codex state, for before/after mutation detection. Never reads file contents.
export function fingerprintGlobalCodexState({ realHome = userInfo().homedir, managedConfigPaths = DEFAULT_MANAGED_CONFIG_PATHS } = {}) {
  const roots = [join(realHome, '.codex'), ...managedConfigPaths].sort();
  const describe = stat => stat ? { type: stat.isSymbolicLink() ? 'symlink' : stat.isDirectory() ? 'dir' : stat.isFile() ? 'file' : 'other', mode: stat.mode & 0o7777, size: stat.isDirectory() ? 0 : stat.size, mtime_ms: Math.trunc(stat.mtimeMs), ino: stat.ino } : null;
  return roots.map(root => {
    const stat = lstatOrNull(root);
    const entries = stat?.isDirectory() ? readdirSync(root).sort().map(name => ({ name, ...describe(lstatOrNull(join(root, name))) })) : [];
    return { path: root, ...(describe(stat) ?? { type: 'absent' }), entries };
  });
}

export function compareGlobalFingerprints(before, after) {
  const index = list => new Map(list.flatMap(root => [[root.path, canonicalJson({ ...root, entries: undefined })], ...root.entries.map(entry => [join(root.path, entry.name), canonicalJson(entry)])]));
  const a = index(before); const b = index(after); const changed = [];
  for (const key of new Set([...a.keys(), ...b.keys()])) if (a.get(key) !== b.get(key)) changed.push(key);
  return { mutated: changed.length > 0, changed: changed.sort() };
}

function checkExecutable(input, add) {
  const report = { path: input.executable ?? null, expected_path: input.expectedExecutable?.path ?? null, sha256: null, interpreter: null };
  const path = input.executable;
  if (!absoluteNormalized(path)) { add('EXECUTABLE_PATH_INVALID', 'executable'); return report; }
  const { state, stat } = physicalState(path);
  if (state === 'missing') { add('EXECUTABLE_MISSING', 'executable'); return report; }
  if (state === 'symlink') { add('EXECUTABLE_SYMLINK', 'executable'); return report; }
  if (state === 'not_canonical') { add('EXECUTABLE_NOT_CANONICAL', 'executable'); return report; }
  if (!stat.isFile()) { add('EXECUTABLE_NOT_REGULAR', 'executable'); return report; }
  if ((stat.mode & 0o111) === 0) add('EXECUTABLE_NOT_EXECUTABLE', 'executable');
  const parent = lstatSync(dirname(path)); const uid = currentUid();
  if (![0, uid].includes(stat.uid) || ![0, uid].includes(parent.uid)) add('EXECUTABLE_UNSAFE_OWNER', 'executable');
  if ((stat.mode & 0o022) || (parent.mode & 0o022) || (stat.mode & 0o6000)) add('EXECUTABLE_UNSAFE_PERMISSIONS', 'executable');
  const expected = input.expectedExecutable;
  if (!isPlainObject(expected) || expected.path !== path) add('EXECUTABLE_LOCATION_MISMATCH', 'executable');
  report.sha256 = fileDigest(path);
  if (!isPlainObject(expected) || typeof expected.sha256 !== 'string' || !/^[0-9a-f]{64}$/.test(expected.sha256)) add('EXECUTABLE_DIGEST_UNPINNED', 'executable');
  else if (expected.sha256 !== report.sha256) add('EXECUTABLE_DIGEST_MISMATCH', 'executable');
  report.interpreter = shebang(path);
  // A script's identity depends on an interpreter the digest does not cover (e.g. `/usr/bin/env node` resolves via PATH).
  if (report.interpreter !== null) add('EXECUTABLE_INTERPRETER_UNPINNED', 'executable');
  return report;
}

function checkPhysicalDir(path, add, code, subject) {
  if (!absoluteNormalized(path)) { add(code, subject); return false; }
  const { state, stat } = physicalState(path);
  if (state !== 'ok' || !stat.isDirectory()) { add(code, subject); return false; }
  return stat;
}

function checkCodexHome(input, ctx, add) {
  const report = { path: input.codexHome ?? null, entries: [] };
  const path = input.codexHome;
  if (!absoluteNormalized(path)) { add('CODEX_HOME_PATH_INVALID', 'codex_home'); return report; }
  const globalHome = join(ctx.realHome, '.codex');
  if (overlaps(path, globalHome) || path === ctx.realHome) add('CODEX_HOME_IS_GLOBAL', 'codex_home');
  if (ctx.isolationRoot && !inside(ctx.isolationRoot, path)) add('CODEX_HOME_OUTSIDE_ISOLATION_ROOT', 'codex_home');
  if (ctx.worktree && overlaps(path, ctx.worktree)) add('CODEX_HOME_OVERLAPS_WORKTREE', 'codex_home');
  const { state, stat } = physicalState(path);
  if (state === 'missing') { add('CODEX_HOME_MISSING', 'codex_home'); return report; }
  if (state === 'symlink') { add('CODEX_HOME_SYMLINK', 'codex_home'); return report; }
  if (state === 'not_canonical') { add('CODEX_HOME_NOT_CANONICAL', 'codex_home'); return report; }
  if (!stat.isDirectory()) { add('CODEX_HOME_NOT_DIRECTORY', 'codex_home'); return report; }
  if (stat.uid !== currentUid()) add('CODEX_HOME_UNSAFE_OWNER', 'codex_home');
  if (stat.mode & 0o077) add('CODEX_HOME_UNSAFE_PERMISSIONS', 'codex_home');
  for (const name of readdirSync(path).sort()) {
    const entryPath = join(path, name); const entry = lstatSync(entryPath); const subject = `codex_home/${name}`;
    report.entries.push(name);
    if (entry.isSymbolicLink()) { add('CODEX_HOME_ENTRY_SYMLINK', subject); continue; }
    if (!ALLOWED_CODEX_HOME_ENTRIES.includes(name)) { add('CODEX_HOME_UNEXPECTED_ENTRY', subject); continue; }
    if (!entry.isFile() || entry.uid !== currentUid() || (entry.mode & 0o077)) add('CODEX_HOME_ENTRY_UNSAFE', subject);
    if (name === 'config.toml' && entry.isFile()) {
      const pin = input.codexConfigSha256;
      if (typeof pin !== 'string' || !/^[0-9a-f]{64}$/.test(pin)) add('CODEX_CONFIG_UNPINNED', subject);
      else if (fileDigest(entryPath) !== pin) add('CODEX_CONFIG_MISMATCH', subject);
    }
  }
  return report;
}

function checkLaunchEnv(input, ctx, add) {
  const env = input.launchEnv; const report = { keys: [] };
  if (!isPlainObject(env)) { add('INPUT_INVALID', 'launch_env'); return report; }
  report.keys = Object.keys(env).sort();
  for (const key of report.keys) {
    if (!ALLOWED_LAUNCH_ENV_KEYS.includes(key) || typeof env[key] !== 'string') add('LAUNCH_ENV_UNEXPECTED_VARIABLE', `launch_env.${key}`);
  }
  // `--ignore-user-config` is never treated as isolation evidence: Codex must be pointed at the isolated home explicitly.
  if (env.CODEX_HOME !== input.codexHome) add('LAUNCH_ENV_CODEX_HOME_UNBOUND', 'launch_env.CODEX_HOME');
  const home = env.HOME;
  if (!absoluteNormalized(home) || !ctx.isolationRoot || !inside(ctx.isolationRoot, home) || overlaps(home, join(ctx.realHome, '.codex')) || (ctx.worktree && overlaps(home, ctx.worktree)) || physicalState(home).state !== 'ok') add('LAUNCH_ENV_HOME_NOT_ISOLATED', 'launch_env.HOME');
  for (const key of PATH_ENV_KEYS.filter(key => key !== 'HOME' && key !== 'CODEX_HOME' && key in env)) {
    const value = env[key];
    if (!absoluteNormalized(value) || !ctx.isolationRoot || !inside(ctx.isolationRoot, value) || overlaps(value, join(ctx.realHome, '.codex'))) add('LAUNCH_ENV_INHERITED_CONFIG_PATH', `launch_env.${key}`);
  }
  return report;
}

function checkGlobalConfig(input, ctx, add) {
  const managed = input.managedConfigPaths ?? DEFAULT_MANAGED_CONFIG_PATHS;
  const report = { managed_config_paths: [], user_codex_home_present: false };
  if (!Array.isArray(managed) || !managed.every(absoluteNormalized)) { add('INPUT_INVALID', 'managed_config_paths'); return report; }
  for (const path of [...managed].sort()) {
    let present;
    try { present = lstatOrNull(path) !== null; } catch { add('GLOBAL_CONFIG_UNVERIFIABLE', path); continue; }
    report.managed_config_paths.push({ path, present });
    // Managed/system configuration can override isolated settings; its presence cannot be neutralised by CODEX_HOME.
    if (present) add('GLOBAL_CONFIG_DEPENDENCY', path);
  }
  try { report.user_codex_home_present = lstatOrNull(join(ctx.realHome, '.codex')) !== null; } catch { add('GLOBAL_CONFIG_UNVERIFIABLE', 'user_codex_home'); }
  return report;
}

function checkAuthentication(input, ctx, add) {
  const report = { status: 'UNVERIFIED', method: null, requirements: ['Codex requires either an isolated ChatGPT login (CODEX_HOME/auth.json created inside the isolated home) or an API key passed via the launch environment.', 'Credential material is never read, copied, or reported by this preflight; only its presence and file metadata are inspected.'], material_present: { isolated_login: false, api_key_env: false } };
  const env = isPlainObject(input.launchEnv) ? input.launchEnv : {};
  report.material_present.api_key_env = API_KEY_ENV_KEYS.some(key => typeof env[key] === 'string' && env[key].length > 0);
  const authPath = absoluteNormalized(input.codexHome) ? join(input.codexHome, 'auth.json') : null;
  let authStat = null;
  if (authPath && physicalState(input.codexHome).state === 'ok') authStat = lstatOrNull(authPath);
  report.material_present.isolated_login = Boolean(authStat?.isFile());
  if (authStat && authStat.isFile()) {
    if (authStat.nlink !== 1) add('AUTH_MATERIAL_SHARED', 'codex_home/auth.json');
    const globalAuth = lstatOrNull(join(ctx.realHome, '.codex', 'auth.json'));
    if (globalAuth && globalAuth.dev === authStat.dev && globalAuth.ino === authStat.ino) add('AUTH_MATERIAL_SHARED', 'codex_home/auth.json');
    if (authStat.uid !== currentUid() || (authStat.mode & 0o077)) add('AUTH_MATERIAL_UNSAFE', 'codex_home/auth.json');
  }
  const attestation = input.authAttestation;
  if (!isPlainObject(attestation) || !AUTH_METHODS.includes(attestation.method) || typeof attestation.attested_by !== 'string' || !attestation.attested_by.trim()) { add('AUTH_UNVERIFIED', 'authentication'); return report; }
  report.method = attestation.method;
  if (!report.material_present[attestation.method]) { add('AUTH_MATERIAL_MISSING', 'authentication'); return report; }
  report.status = 'ATTESTED';
  return report;
}

function checkIsolation(isolation, add) {
  const verified = isPlainObject(isolation) && isolation.status === 'VERIFIED' && typeof isolation.wrap === 'function';
  if (!verified) add('ISOLATION_UNVERIFIED', 'isolation');
  return { status: verified ? 'VERIFIED' : 'UNVERIFIED', evidence: typeof isolation?.evidence === 'string' ? isolation.evidence.slice(0, 256) : null };
}

// Mirrors the authorization predicate enforced by provider-bridge.invokeAuthorized; advisory only.
function evaluatePermission(ready, authorization, binding) {
  const reasons = [];
  if (!ready) reasons.push({ code: 'READINESS_NOT_MET', subject: 'readiness' });
  if (!isPlainObject(authorization)) reasons.push({ code: 'AUTHORIZATION_REQUIRED', subject: 'authorization' });
  else if (!isPlainObject(binding) || authorization.token !== AUTHORIZATION_TOKEN || typeof binding.plan_hash !== 'string' || authorization.plan_hash !== binding.plan_hash || typeof binding.base_sha !== 'string' || authorization.base_sha !== binding.base_sha || authorization.provider !== 'codex' || typeof binding.model !== 'string' || authorization.model !== binding.model || !isPlainObject(binding.budget) || canonicalJson(authorization.budget) !== canonicalJson(binding.budget)) reasons.push({ code: 'AUTHORIZATION_INVALID', subject: 'authorization' });
  return { granted: reasons.length === 0, reasons };
}

const sortReasons = (reasons, catalog) => {
  const seen = new Set(); const unique = reasons.filter(reason => { const key = `${reason.code}\u0000${reason.subject}`; if (seen.has(key)) return false; seen.add(key); return true; });
  return unique.sort((a, b) => catalog.indexOf(a.code) - catalog.indexOf(b.code) || (a.subject < b.subject ? -1 : a.subject > b.subject ? 1 : 0));
};

/**
 * Assess whether Codex CLI could be launched safely. Pure inspection: no process spawn, no writes, no credential reads.
 * Readiness (`ready`) is reported separately from permission to execute (`permission.granted`); this function never executes.
 */
export function assessCodexReadiness(input) {
  const reasons = []; const add = (code, subject) => reasons.push({ code, subject });
  const report = { schema: READINESS_SCHEMA, provider: 'codex', ready: false, reasons: [], permission: { granted: false, reasons: [] }, checks: {}, ignore_user_config_trusted: false, execution_performed: false };
  try {
    if (!isPlainObject(input)) { add('INPUT_INVALID', 'input'); throw new Error('halt'); }
    const realHome = input.realHome ?? userInfo().homedir;
    if (!absoluteNormalized(realHome)) { add('INPUT_INVALID', 'real_home'); throw new Error('halt'); }
    const ctx = { realHome, isolationRoot: null, worktree: null };
    const rootStat = checkPhysicalDir(input.isolationRoot, add, 'ISOLATION_ROOT_INVALID', 'isolation_root');
    if (rootStat) {
      // The isolation root may live under the real home, but must not be (or contain) it, nor overlap the global ~/.codex.
      const containsHome = input.isolationRoot === realHome || inside(input.isolationRoot, realHome);
      if (rootStat.uid !== currentUid() || (rootStat.mode & 0o022) || containsHome || overlaps(input.isolationRoot, join(realHome, '.codex'))) add('ISOLATION_ROOT_INVALID', 'isolation_root');
      else ctx.isolationRoot = input.isolationRoot;
    }
    if (checkPhysicalDir(input.worktree, add, 'WORKTREE_INVALID', 'worktree')) ctx.worktree = input.worktree;
    if (ctx.isolationRoot && ctx.worktree && overlaps(ctx.isolationRoot, ctx.worktree)) add('ISOLATION_ROOT_INVALID', 'isolation_root');
    report.checks.executable = checkExecutable(input, add);
    report.checks.codex_home = checkCodexHome(input, ctx, add);
    report.checks.launch_env = checkLaunchEnv(input, ctx, add);
    report.checks.global_config = checkGlobalConfig(input, ctx, add);
    report.checks.authentication = checkAuthentication(input, ctx, add);
    report.checks.isolation = checkIsolation('isolation' in input ? input.isolation : verifyRuntimeIsolation(), add);
  } catch (error) {
    // Fail closed: any unexpected inspection failure is an unverifiable boundary.
    if (error.message !== 'halt') add('INPUT_INVALID', `inspection:${error.code ?? 'ERROR'}`);
  }
  report.reasons = sortReasons(reasons, REASON_CODES);
  report.ready = report.reasons.length === 0;
  report.permission = evaluatePermission(report.ready, input?.authorization, input?.binding);
  report.permission.reasons = sortReasons(report.permission.reasons, PERMISSION_CODES);
  report.assessment_sha256 = sha256Hex(`${READINESS_SCHEMA}\n${canonicalJson(report)}\n`);
  return report;
}
