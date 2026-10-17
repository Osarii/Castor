#!/usr/bin/env node
// Imports only Node built-ins until the external anchor verifies every project module.
import { createHash } from 'node:crypto';
import { lstatSync, readFileSync, realpathSync } from 'node:fs';
import * as nodeModule from 'node:module';
import { dirname, isAbsolute, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const fail = code => { throw new Error(`ORCH_M1C4_${code}`); };
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
const sha = path => digest(readFileSync(path));
const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2); const anchorIndex = args.indexOf('--trust-anchor');
if (anchorIndex < 0 || anchorIndex + 1 >= args.length || args.filter(value => value === '--trust-anchor').length !== 1) fail('TRUST_ANCHOR_REQUIRED');
const anchorPath = resolve(args[anchorIndex + 1]); const launcherArgs = args.filter((_, index) => index !== anchorIndex && index !== anchorIndex + 1);
const regular = path => { try { const stat = lstatSync(path); return stat.isFile() && !stat.isSymbolicLink(); } catch { return false; } };
const canonical = value => Array.isArray(value) ? `[${value.map(canonical).join(',')}]` : !value || typeof value !== 'object' ? JSON.stringify(value) : `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${canonical(value[key])}`).join(',')}}`;
function verifyAnchor() {
  if (!isAbsolute(anchorPath) || !regular(anchorPath)) fail('TRUST_ANCHOR_UNSAFE');
  let anchor; let manifest; const manifestPath = join(root, 'infra/lima/m1-c4-source-manifest.json');
  try { anchor = JSON.parse(readFileSync(anchorPath, 'utf8')); manifest = JSON.parse(readFileSync(manifestPath, 'utf8')); } catch { fail('TRUST_ANCHOR_INVALID'); }
  if (!anchor || anchor.schema !== 'orchestor.m1-c4-trust-anchor/v1' || anchor.source_root !== root || typeof anchor.repository_root !== 'string' || !isAbsolute(anchor.repository_root) || resolve(anchor.repository_root) !== anchor.repository_root || !/^[a-f0-9]{64}$/.test(anchor.manifest_sha256) || !/^[a-f0-9]{64}$/.test(anchor.bootstrap_sha256) || sha(fileURLToPath(import.meta.url)) !== anchor.bootstrap_sha256) fail('TRUST_ANCHOR_INVALID');
  if (!manifest || manifest.schema !== 'orchestor.m1-c4-source-manifest/v1' || sha(manifestPath) !== anchor.manifest_sha256 || canonical(manifest.files) !== canonical(anchor.files)) fail('TRUST_ANCHOR_MISMATCH');
  // Each file is read once; the hashed bytes are what the module hooks below serve. No symlink may sit between root and the file,
  // because Node resolves imports from the real path and relative imports would otherwise escape the verified tree.
  const verified = new Map();
  for (const [relative, expected] of Object.entries(anchor.files)) {
    const path = resolve(root, relative); if (!/^[a-f0-9]{64}$/.test(expected) || !path.startsWith(`${root}/`) || !regular(path)) fail('SOURCE_HASH_MISMATCH');
    let real; try { real = realpathSync(path); } catch { fail('SOURCE_HASH_MISMATCH'); } const bytes = readFileSync(path);
    if (real !== path || digest(bytes) !== expected) fail('SOURCE_HASH_MISMATCH'); verified.set(pathToFileURL(path).href, bytes);
  }
  return { anchor: Object.freeze(anchor), verified };
}
// Every module loaded after this point is a Node built-in or a byte-for-byte copy of an anchored file; anything else fails closed.
function pinModules(verified) {
  if (typeof nodeModule.registerHooks !== 'function') fail('MODULE_HOOKS_UNAVAILABLE');
  nodeModule.registerHooks({
    resolve(specifier, context, nextResolve) { const result = nextResolve(specifier, context); if (!result.url.startsWith('node:') && !verified.has(result.url)) fail('UNVERIFIED_MODULE'); return result; },
    load(url, context, nextLoad) { if (url.startsWith('node:')) return nextLoad(url, context); const source = verified.get(url); if (!source || !url.endsWith('.mjs')) fail('UNVERIFIED_MODULE'); return { format: 'module', source, shortCircuit: true }; },
  });
}
const { anchor: trustedAnchor, verified } = verifyAnchor();
pinModules(verified);
const launcher = await import('../src/m1-c4-one-shot-launcher.mjs');
await launcher.runCli({ args: launcherArgs, trustedAnchor });
