// Orchestrator-side Git with an explicit, pinned repository identity (M0-S1, contract C3).
// Importing this module, capturing an identity, or constructing a client never runs Git:
// identity capture only reads metadata files, and Git runs only inside run().
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { closeSync, constants, fstatSync, lstatSync, openSync, readSync, realpathSync } from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve } from 'node:path';

const fail = (code, detail) => { const error = new Error(`ORCH_M0S_${code}`); if (detail !== undefined) error.detail = detail; throw error; };
const sha256 = value => createHash('sha256').update(value).digest('hex');
const METADATA_LIMIT = 1024 * 1024;

export const GIT_BINARY = '/usr/bin/git';
// Minimal child environment: nothing is inherited from process.env.
export const GIT_ENV = Object.freeze({
  PATH: '/usr/bin:/bin', LANG: 'C', LC_ALL: 'C', HOME: '/var/empty',
  GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_ATTR_NOSYSTEM: '1',
  GIT_TERMINAL_PROMPT: '0', GIT_OPTIONAL_LOCKS: '0', GIT_NO_REPLACE_OBJECTS: '1', GIT_ADVICE: '0',
});
// Command-line config has the highest precedence, so it neutralises these keys even if repository config sets them.
export const GIT_CONFIG_OVERRIDES = Object.freeze([
  'core.fsmonitor=false', 'core.hooksPath=/dev/null', 'core.untrackedCache=false', 'core.splitIndex=false',
  'core.pager=cat', 'core.sshCommand=false', 'core.askPass=', 'credential.helper=', 'protocol.allow=never',
  'gc.auto=0', 'maintenance.auto=false', 'commit.gpgSign=false', 'tag.gpgSign=false', 'core.quotePath=false',
]);
export const ALLOWED_SUBCOMMANDS = Object.freeze(['add', 'apply', 'cat-file', 'check-ignore', 'commit', 'diff', 'hash-object', 'log', 'ls-files', 'ls-tree', 'remote', 'rev-parse', 'show', 'status', 'worktree', 'write-tree']);
const DIFF_FAMILY = new Set(['diff', 'log', 'show']);
const FORBIDDEN_OPTION = /^--(?:exec-path|git-dir|work-tree|namespace|config-env|super-prefix|output|ext-diff|textconv|upload-pack|receive-pack|exec|template|separate-git-dir)(?:=|$)/;
const EXTRA_CONFIG_KEYS = new Set(['user.name', 'user.email']);
const WORKTREE_NAME = /^[a-z0-9][a-z0-9-]{0,63}$/;

// A path is physical when it is absolute, canonical and has no symlink in any component.
function physical(path, code = 'GIT_IDENTITY') {
  if (typeof path !== 'string' || !isAbsolute(path) || resolve(path) !== path || /[\x00-\x1f]/.test(path)) fail(code, path);
  let canonical; try { canonical = realpathSync(path); } catch { fail(code, path); }
  if (canonical !== path) fail(code, path);
  for (let current = path; ; current = dirname(current)) { if (lstatSync(current).isSymbolicLink()) fail(code, current); if (dirname(current) === current) break; }
  return path;
}
const inside = (root, target) => { const rel = relative(root, target); return Boolean(rel) && !rel.startsWith('..') && !isAbsolute(rel); };

// Fingerprint of one metadata file, read without following symlinks.
function fingerprint(path, role) {
  let stat; try { stat = lstatSync(path); } catch (error) { if (error.code === 'ENOENT') return { path, role, exists: false }; throw error; }
  if (!stat.isFile() || stat.nlink !== 1 || stat.size > METADATA_LIMIT) return { path, role, exists: true, unsafe: true, ino: stat.ino, mode: stat.mode };
  const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW);
  try {
    const opened = fstatSync(fd); if (opened.ino !== stat.ino || opened.dev !== stat.dev) fail('GIT_METADATA_TAMPERED', path);
    const bytes = Buffer.alloc(opened.size); let offset = 0; while (offset < bytes.length) { const read = readSync(fd, bytes, offset, bytes.length - offset, offset); if (!read) break; offset += read; }
    return { path, role, exists: true, dev: opened.dev, ino: opened.ino, mode: opened.mode, size: opened.size, mtimeMs: opened.mtimeMs, ctimeMs: opened.ctimeMs, sha256: sha256(bytes.subarray(0, offset)), text: bytes.subarray(0, offset).toString('utf8') };
  } finally { closeSync(fd); }
}
// Key order is irrelevant so that a pin re-loaded from canonical JSON compares equal to a live fingerprint.
const comparable = ({ text, ...value }) => JSON.stringify(Object.keys(value).sort().map(key => [key, value[key]]));
const FINGERPRINT_KEYS = ['dev', 'ino', 'mode', 'size', 'mtimeMs', 'ctimeMs', 'sha256'];

function protectedCommonFiles(commonDir) {
  return [fingerprint(join(commonDir, 'config'), 'metadata'), fingerprint(join(commonDir, 'info', 'attributes'), 'metadata'), fingerprint(join(commonDir, 'info', 'exclude'), 'metadata'), fingerprint(join(commonDir, 'commondir'), 'metadata')];
}
const freeze = identity => Object.freeze({ ...identity, protected: Object.freeze(identity.protected.map(value => Object.freeze({ ...value }))) });

/** Identity of a main repository whose metadata lives in `<repo>/.git`. */
export function repositoryIdentity({ repo }) {
  const workTree = physical(repo); const gitDir = join(workTree, '.git');
  const stat = lstatSync(gitDir, { throwIfNoEntry: false }); if (!stat || !stat.isDirectory() || stat.isSymbolicLink()) fail('GIT_IDENTITY', gitDir);
  const protectedFiles = protectedCommonFiles(gitDir);
  if (protectedFiles.some(file => file.unsafe) || protectedFiles.find(file => file.path.endsWith('commondir')).exists || !protectedFiles[0].exists) fail('GIT_IDENTITY', gitDir);
  return freeze({ kind: 'repository', workTree, gitDir, commonDir: gitDir, protected: protectedFiles });
}

/** Identity of a linked worktree `<repo>/.git/worktrees/<name>` checked out at `worktree`. */
function worktreeIdentityFor({ repo, worktree, name }, registered = false) {
  if (typeof name !== 'string' || !(registered ? /^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/ : WORKTREE_NAME).test(name)) fail('GIT_IDENTITY', name);
  const repository = repositoryIdentity({ repo }); const workTree = physical(worktree);
  if (workTree === repository.workTree || inside(repository.workTree, workTree) || inside(workTree, repository.workTree)) fail('GIT_IDENTITY', workTree);
  const gitDir = physical(join(repository.gitDir, 'worktrees', name));
  if (!lstatSync(gitDir).isDirectory()) fail('GIT_IDENTITY', gitDir);
  const gitlink = fingerprint(join(workTree, '.git'), 'gitlink'); const back = fingerprint(join(gitDir, 'gitdir'), 'gitlink'); const common = fingerprint(join(gitDir, 'commondir'), 'gitlink');
  // Git 2.39 writes absolute canonical paths; anything else is not an identity we provisioned.
  if (!gitlink.exists || gitlink.unsafe || gitlink.text !== `gitdir: ${gitDir}\n`) fail('GIT_IDENTITY', 'gitlink');
  if (!back.exists || back.unsafe || back.text !== `${workTree}/.git\n`) fail('GIT_IDENTITY', 'gitdir');
  if (!common.exists || common.unsafe || common.text !== '../..\n') fail('GIT_IDENTITY', 'commondir');
  const worktreeConfig = fingerprint(join(gitDir, 'config.worktree'), 'metadata'); if (worktreeConfig.exists) fail('GIT_IDENTITY', 'config.worktree');
  const commonFiles = repository.protected.filter(file => !file.path.endsWith('commondir'));
  return freeze({ kind: 'worktree', name, repo: repository.workTree, workTree, gitDir, commonDir: repository.gitDir, protected: [gitlink, back, common, worktreeConfig, ...commonFiles] });
}

export function worktreeIdentity(input) { return worktreeIdentityFor(input); }

/** Resolves only a linked worktree whose gitlink names the registered shared repository path. */
export function registeredWorktreeIdentity({ worktree }) {
  const workTree = physical(worktree); const gitlink = fingerprint(join(workTree, '.git'), 'gitlink');
  const match = gitlink.exists && !gitlink.unsafe && /^gitdir: (\/[^\n]+)\n$/.exec(gitlink.text);
  if (!match) fail('GIT_IDENTITY', 'gitlink');
  const gitDir = physical(match[1]); const name = gitDir.split('/').pop(); const worktrees = dirname(gitDir); const commonDir = dirname(worktrees); const repo = dirname(commonDir);
  if (!/^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$/.test(name) || worktrees !== join(commonDir, 'worktrees') || commonDir !== join(repo, '.git')) fail('GIT_IDENTITY', 'gitlink');
  return worktreeIdentityFor({ repo, worktree: workTree, name }, true);
}

/** Persistable form of a worktree identity: the pinned fingerprints, without file contents. */
export function serializeIdentity(identity) {
  if (!identity || identity.kind !== 'worktree' || !Object.isFrozen(identity)) fail('GIT_IDENTITY');
  const { kind, name, repo, workTree, gitDir, commonDir } = identity;
  return { kind, name, repo, workTree, gitDir, commonDir, protected: identity.protected.map(({ text, ...value }) => ({ ...value })) };
}

/**
 * Re-loads a worktree identity persisted at provisioning. Nothing is re-captured: the record must
 * name exactly the paths worktreeIdentity() pins for `{ repo, worktree, name }`, and its fingerprints
 * are what verifyIdentity() later compares against the live files.
 */
export function restoreWorktreeIdentity(record, { repo, worktree, name }) {
  if (typeof name !== 'string' || !WORKTREE_NAME.test(name) || !record || typeof record !== 'object' || Array.isArray(record)) fail('GIT_IDENTITY');
  const repository = physical(repo); const workTree = physical(worktree); const commonDir = join(repository, '.git'); const gitDir = join(commonDir, 'worktrees', name);
  // [path, role, must exist (null: either)], in worktreeIdentity() order.
  const expected = [[join(workTree, '.git'), 'gitlink', true], [join(gitDir, 'gitdir'), 'gitlink', true], [join(gitDir, 'commondir'), 'gitlink', true], [join(gitDir, 'config.worktree'), 'metadata', false], [join(commonDir, 'config'), 'metadata', true], [join(commonDir, 'info', 'attributes'), 'metadata', null], [join(commonDir, 'info', 'exclude'), 'metadata', null]];
  if (Object.keys(record).length !== 7 || record.kind !== 'worktree' || record.name !== name || record.repo !== repository || record.workTree !== workTree || record.gitDir !== gitDir || record.commonDir !== commonDir || !Array.isArray(record.protected) || record.protected.length !== expected.length) fail('GIT_IDENTITY', 'record');
  const pinned = record.protected.map((entry, index) => {
    const [path, role, exists] = expected[index];
    if (!entry || typeof entry !== 'object' || entry.path !== path || entry.role !== role || typeof entry.exists !== 'boolean' || (exists !== null && entry.exists !== exists)) fail('GIT_IDENTITY', path);
    const keys = entry.exists ? ['path', 'role', 'exists', ...FINGERPRINT_KEYS] : ['path', 'role', 'exists'];
    if (Object.keys(entry).length !== keys.length || keys.some(key => !Object.hasOwn(entry, key))) fail('GIT_IDENTITY', path);
    if (entry.exists && (![entry.dev, entry.ino, entry.mode, entry.size].every(value => Number.isSafeInteger(value) && value >= 0) || ![entry.mtimeMs, entry.ctimeMs].every(Number.isFinite) || !/^[0-9a-f]{64}$/.test(entry.sha256))) fail('GIT_IDENTITY', path);
    return { ...entry };
  });
  return freeze({ kind: 'worktree', name, repo: repository, workTree, gitDir, commonDir, protected: pinned });
}

/** Main-repository identity derived from a pinned worktree identity: the same common-metadata pin, never a fresh capture. */
export function repositoryIdentityFrom(identity) {
  if (!identity || identity.kind !== 'worktree' || !Object.isFrozen(identity)) fail('GIT_IDENTITY');
  const common = identity.protected.filter(file => file.path.startsWith(`${identity.commonDir}/`) && !file.path.startsWith(`${identity.gitDir}/`));
  return freeze({ kind: 'repository', workTree: identity.repo, gitDir: identity.commonDir, commonDir: identity.commonDir, protected: [...common, { path: join(identity.commonDir, 'commondir'), role: 'metadata', exists: false }] });
}

/** Fails GIT_METADATA_TAMPERED unless every file pinned by `pinned` has the same fingerprint in `identity` (or on disk). */
export function assertSamePin(identity, pinned) {
  if (!identity?.protected || !pinned?.protected?.length) fail('GIT_IDENTITY');
  for (const expected of pinned.protected) {
    const actual = identity.protected.find(file => file.path === expected.path) ?? fingerprint(expected.path, expected.role);
    if (comparable(actual) !== comparable(expected)) fail('GIT_METADATA_TAMPERED', expected.path);
  }
  return true;
}

/** Re-reads every protected metadata file and fails closed on any change. Never runs Git. */
export function verifyIdentity(identity) {
  if (!identity || !Array.isArray(identity.protected) || !identity.protected.length) fail('GIT_IDENTITY');
  for (const expected of identity.protected) {
    const current = fingerprint(expected.path, expected.role);
    if (comparable(current) !== comparable(expected)) fail(expected.role === 'gitlink' ? 'GITLINK_TAMPERED' : 'GIT_METADATA_TAMPERED', expected.path);
  }
  for (const directory of [identity.workTree, identity.gitDir, identity.commonDir]) physical(directory, identity.kind === 'worktree' && directory !== identity.workTree ? 'GITLINK_TAMPERED' : 'GIT_METADATA_TAMPERED');
  return true;
}

function checkBinary(binary) {
  physical(binary, 'GIT_BINARY');
  const stat = lstatSync(binary); if (!stat.isFile() || stat.uid !== 0 || (stat.mode & 0o022) !== 0 || (stat.mode & 0o111) === 0) fail('GIT_BINARY', binary);
}

function checkArgs(args, config, kind) {
  if (!Array.isArray(args) || !args.length || args.length > 256 || !args.every(value => typeof value === 'string' && value.length > 0 && value.length <= 4096 && !value.includes('\0'))) fail('GIT_ARGS');
  if (!ALLOWED_SUBCOMMANDS.includes(args[0])) fail('GIT_ARGS', args[0]);
  // Repository-level subcommands are confined to the exact forms provisioning uses: `worktree add` and a bare `remote` listing.
  if (args[0] === 'worktree' && (kind !== 'repository' || args[1] !== 'add')) fail('GIT_ARGS', 'worktree');
  if (args[0] === 'remote' && args.length !== 1) fail('GIT_ARGS', 'remote');
  const separator = args.indexOf('--'); const options = separator === -1 ? args : args.slice(0, separator);
  if (options.some(value => FORBIDDEN_OPTION.test(value))) fail('GIT_ARGS', 'option');
  for (const [key, value] of Object.entries(config)) if (!EXTRA_CONFIG_KEYS.has(key) || typeof value !== 'string' || /[\x00-\x1f]/.test(value) || value.length > 256) fail('GIT_ARGS', key);
}

/**
 * Builds a client bound to `identity`. Pure: no filesystem access and no Git execution.
 * `runner` is a test seam with the signature of execFileSync.
 */
export function createSafeGit(identity, { binary = GIT_BINARY, timeoutMs = 30_000, maxBuffer = 16 * 1024 * 1024, runner = execFileSync } = {}) {
  if (!identity || !['repository', 'worktree'].includes(identity.kind) || !Object.isFrozen(identity)) fail('GIT_IDENTITY');
  if (typeof binary !== 'string' || typeof runner !== 'function' || !Number.isInteger(timeoutMs) || timeoutMs < 1 || timeoutMs > 600_000) fail('GIT_OPTIONS');
  const argvFor = (args, config) => {
    const [command, ...rest] = args; const overrides = [...GIT_CONFIG_OVERRIDES, ...Object.entries(config).map(([key, value]) => `${key}=${value}`)];
    return ['--git-dir', identity.gitDir, '--work-tree', identity.workTree, '--no-replace-objects', ...overrides.flatMap(value => ['-c', value]), command, ...(DIFF_FAMILY.has(command) ? ['--no-ext-diff', '--no-textconv'] : []), ...rest];
  };
  return Object.freeze({
    identity,
    argvFor: (args, { config = {} } = {}) => { checkArgs(args, config, identity.kind); return argvFor(args, config); },
    /** Runs one Git command after verifying the identity, and verifies it again afterwards. */
    run(args, { input, encoding = 'utf8', allowExitCodes = [], config = {} } = {}) {
      checkArgs(args, config, identity.kind); verifyIdentity(identity); checkBinary(binary);
      const options = { cwd: identity.workTree, env: { ...GIT_ENV }, encoding, input, timeout: timeoutMs, killSignal: 'SIGKILL', maxBuffer, stdio: [input === undefined ? 'ignore' : 'pipe', 'pipe', 'pipe'], windowsHide: true, shell: false };
      let output;
      try { output = runner(binary, argvFor(args, config), options); }
      catch (error) {
        if (Number.isInteger(error?.status) && allowExitCodes.includes(error.status)) output = error.stdout ?? (encoding === 'buffer' ? Buffer.alloc(0) : '');
        else { verifyIdentity(identity); fail('GIT_FAILED', { command: args[0], status: error?.status ?? null, signal: error?.signal ?? null, stderr: String(error?.stderr ?? '').slice(0, 2048) }); }
      }
      verifyIdentity(identity);
      return output;
    },
  });
}
