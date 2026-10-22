import { createHash } from 'node:crypto';
import { createServer as createHttpServer } from 'node:http';
import { connect } from 'node:net';
import { lstatSync, readFileSync, realpathSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { createSafeGit, repositoryIdentity } from '../src/safe-git.mjs';

export const NPM_REGISTRY = 'https://registry.npmjs.org/';
export const dependencyHash = value => createHash('sha256').update(value).digest('hex');
const refusal = (code, detail) => Object.assign(new Error(code), { detail });
const quote = JSON.stringify;
const absolute = path => typeof path === 'string' && path.startsWith('/') && resolve(path) === path && !/["\\\x00-\x1f]/.test(path);
const exactVersion = value => {
  if (typeof value !== 'string' || value.length > 100) return false;
  const match = /^(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/.exec(value);
  return Boolean(match && !match[1]?.split('.').some(part => /^\d+$/.test(part) && part.length > 1 && part[0] === '0'));
};

/** Trusted host relay. Only CONNECT registry.npmjs.org:443 is accepted; sandboxed npm can reach only this loopback port. */
export async function createRegistryProxy({ connectUpstream } = {}) {
  if (connectUpstream && !process.env.NODE_TEST_CONTEXT) throw new Error('REGISTRY_PROXY_TEST_ONLY');
  const sockets = new Set();
  const server = createHttpServer((_request, response) => { response.writeHead(403); response.end(); });
  server.on('connect', (request, client, head) => {
    sockets.add(client); client.on('close', () => sockets.delete(client));
    if (request.url?.toLowerCase() !== 'registry.npmjs.org:443') { client.end('HTTP/1.1 403 Forbidden\r\n\r\n'); return; }
    const upstream = connectUpstream ? connectUpstream() : connect(443, 'registry.npmjs.org');
    sockets.add(upstream); upstream.on('close', () => sockets.delete(upstream));
    upstream.on('connect', () => { client.write('HTTP/1.1 200 Connection Established\r\n\r\n'); if (head.length) upstream.write(head); client.pipe(upstream).pipe(client); });
    upstream.on('error', () => client.destroy()); client.on('error', () => upstream.destroy());
  });
  await new Promise((done, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', done); });
  return { port: server.address().port, close: async () => { for (const socket of sockets) socket.destroy(); await new Promise(done => server.close(done)); } };
}

export function buildDependencyInstallProfile({ worktree, packageDir, nodeModules, cacheDir, sourceRoot, siblingRoot, realHome, secretCanary, port }) {
  const paths = [worktree, packageDir, nodeModules, cacheDir, sourceRoot, siblingRoot, realHome, secretCanary];
  if (paths.some(path => !absolute(path)) || packageDir !== worktree && !packageDir.startsWith(`${worktree}/`) ||
    nodeModules !== join(packageDir, 'node_modules') || !worktree.startsWith(`${siblingRoot}/`) ||
    cacheDir.startsWith(`${siblingRoot}/`) || cacheDir.startsWith(`${sourceRoot}/`) || !secretCanary.startsWith(`${cacheDir}/`) ||
    !Number.isInteger(port) || port < 1024 || port > 65535) throw new Error('DEPENDENCY_PROFILE_PATH');
  const secrets = ['.ssh', '.aws', '.gnupg', '.config', '.gemini', '.codex', '.claude', '.claude.json', '.npmrc', 'Library/Application Support/ORCHESTOR'].map(path => {
    const target = join(realHome, path); try { return realpathSync(target); } catch { return target; }
  });
  return ['(version 1)', '(allow default)', '(deny file-write* (subpath "/"))', '(deny network*)',
    `(allow network-outbound (remote tcp "localhost:${port}"))`,
    '(allow network-outbound (literal "/private/var/run/mDNSResponder"))',
    '(allow network-outbound (remote udp "*:53"))',
    '(allow network-outbound (control-name "com.apple.netsrc"))',
    `(deny file-read* (subpath ${quote(sourceRoot)}))`, `(deny file-read* (subpath ${quote(siblingRoot)}))`,
    `(allow file-read* (subpath ${quote(worktree)}))`,
    ...secrets.map(path => `(deny file-read* (subpath ${quote(path)}))`),
    `(deny file-read* (literal ${quote(secretCanary)}) (literal ${quote(join(worktree, '.npmrc'))}) (literal ${quote(join(packageDir, '.npmrc'))}))`,
    `(allow file-write* (subpath ${quote(nodeModules)}) (literal ${quote(nodeModules)}) (subpath ${quote(cacheDir)}) (literal "/dev/null"))`,
  ].join('\n') + '\n';
}

/** Read operator-controlled package inputs from the pinned base commit, never from an agent worktree. */
export function preflightDependencyPackages({ repo, baseSha, packageRoots, registry = NPM_REGISTRY }) {
  const git = createSafeGit(repositoryIdentity({ repo }));
  const readBase = path => { try { return git.run(['show', `${baseSha}:${path}`]); } catch { throw refusal('DEPENDENCY_LOCKFILE_REQUIRED', { path }); } };
  return Object.freeze(packageRoots.map(root => {
    const prefix = root || '', manifestPath = `${prefix}package.json`, lockPath = `${prefix}package-lock.json`;
    const manifest = readBase(manifestPath), lockText = readBase(lockPath);
    let packageJson, lock;
    try { packageJson = JSON.parse(manifest); lock = JSON.parse(lockText); } catch { throw refusal('DEPENDENCY_LOCKFILE_REQUIRED', { path: lockPath, reason: 'INVALID_JSON' }); }
    if (!packageJson || typeof packageJson !== 'object' || Array.isArray(packageJson) || !lock || typeof lock !== 'object' || Array.isArray(lock) ||
      !Number.isInteger(lock.lockfileVersion) || lock.lockfileVersion < 2 || !lock.packages || typeof lock.packages !== 'object' || Array.isArray(lock.packages)) {
      throw refusal('DEPENDENCY_LOCKFILE_REQUIRED', { path: lockPath, reason: 'INVALID_LOCKFILE' });
    }
    const expected = new URL(registry);
    for (const [path, entry] of Object.entries(lock.packages)) {
      if (!path) continue;
      if (typeof entry?.resolved !== 'string' || entry.link) throw refusal('DEPENDENCY_LOCKFILE_REQUIRED', { path: lockPath, reason: 'NON_REGISTRY_PACKAGE' });
      let url; try { url = new URL(entry.resolved); } catch {}
      if (!url || url.origin !== expected.origin || !url.pathname.startsWith(expected.pathname) || url.username || url.password) {
        throw refusal('DEPENDENCY_LOCKFILE_REQUIRED', { path: lockPath, reason: 'NON_REGISTRY_PACKAGE' });
      }
    }
    const ignores = [];
    for (const path of [...new Set([`${prefix}.gitignore`, '.gitignore'])]) try { ignores.push(git.run(['show', `${baseSha}:${path}`])); } catch {}
    const ignored = ignores.some(ignore => ignore.split(/\r?\n/).map(line => line.trim()).some(line =>
      line === 'node_modules/' || line === '**/node_modules/' || line === `/${prefix}node_modules/` || line === `${prefix}node_modules/`));
    if (!ignored) throw refusal('DEPENDENCY_NODE_MODULES_NOT_IGNORED', { path: `${prefix}node_modules/` });
    return Object.freeze({ package_root: root, package_json_sha256: dependencyHash(manifest), lockfile_sha256: dependencyHash(lockText), package_count: Object.keys(lock.packages).filter(Boolean).length });
  }));
}

export function dependencyCandidatePaths(candidate, root, cacheDir) {
  const worktree = realpathSync(candidate), requested = resolve(worktree, root || '.');
  let packageDir; try { packageDir = realpathSync(requested); } catch { throw refusal('DEPENDENCY_INSTALL_FAILED', { reason: 'PACKAGE_ROOT_MISSING' }); }
  if (packageDir !== requested || packageDir !== worktree && !packageDir.startsWith(`${worktree}/`)) throw refusal('DEPENDENCY_INSTALL_FAILED', { reason: 'PACKAGE_ROOT_ESCAPES_CANDIDATE' });
  const nodeModules = join(packageDir, 'node_modules');
  try { if (lstatSync(nodeModules).isSymbolicLink()) throw refusal('DEPENDENCY_INSTALL_FAILED', { reason: 'NODE_MODULES_SYMLINK' }); }
  catch (error) { if (error.code !== 'ENOENT') throw error; }
  if (typeof cacheDir !== 'string' || !cacheDir.startsWith('/') || resolve(cacheDir) !== cacheDir || cacheDir.startsWith(`${worktree}/`)) throw refusal('DEPENDENCY_INSTALL_FAILED', { reason: 'CACHE_PATH' });
  return { worktree, packageDir, nodeModules, cacheDir };
}

export function verifyDependencyFiles(packageDir, expected) {
  let manifest, lock;
  try { manifest = readFileSync(join(packageDir, 'package.json')); lock = readFileSync(join(packageDir, 'package-lock.json')); }
  catch { throw refusal('DEPENDENCY_LOCKFILE_MUTATED', { package_root: expected.package_root }); }
  if (dependencyHash(manifest) !== expected.package_json_sha256 || dependencyHash(lock) !== expected.lockfile_sha256) {
    throw refusal('DEPENDENCY_LOCKFILE_MUTATED', { package_root: expected.package_root });
  }
}

export function validateDependencyRequests(input, packageRoots) {
  if (!Array.isArray(input) || input.length > 10) throw refusal('PHASE_RESULT_INVALID', { reason: 'DEPENDENCY_REQUESTS', path: 'dependency_requests' });
  return Object.freeze(input.map((request, index) => {
    const path = `dependency_requests[${index}]`;
    if (!request || typeof request !== 'object' || Array.isArray(request) || Object.keys(request).sort().join() !== 'name,package_root,reason,version') throw refusal('PHASE_RESULT_INVALID', { reason: 'DEPENDENCY_REQUEST', path });
    const root = request.package_root === './' ? '' : request.package_root;
    if (typeof request.name !== 'string' || !/^(?:@[a-z0-9][a-z0-9._-]*\/[a-z0-9][a-z0-9._-]*|[a-z0-9][a-z0-9._-]*)$/.test(request.name) || request.name.includes('..') || request.name.length > 214 ||
      !exactVersion(request.version) ||
      typeof root !== 'string' || !packageRoots.some(allowed => allowed.toLowerCase() === root.toLowerCase()) ||
      typeof request.reason !== 'string' || !request.reason.trim() || request.reason.length > 300 || /[\x00-\x1f\x7f]/.test(request.reason)) {
      throw refusal('PHASE_RESULT_INVALID', { reason: 'DEPENDENCY_REQUEST', path });
    }
    return Object.freeze({ name: request.name, version: request.version, package_root: root, reason: request.reason.trim() });
  }));
}
