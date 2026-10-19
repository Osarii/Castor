#!/usr/bin/env node
// Rebuilds the disposable project history from an EMPTY repository using only the tracked patches listed in
// chain.json, and checks every patch SHA-256, commit SHA, parent and tree. It never reads .data.
// Usage: node evidence-mvp-real/candidates/rebuild-chain.mjs [--keep <empty-or-new-dir>]
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const chain = JSON.parse(readFileSync(join(here, 'chain.json'), 'utf8'));
const keepAt = process.argv.indexOf('--keep') > 0 ? resolve(process.argv[process.argv.indexOf('--keep') + 1]) : null;
if (keepAt && existsSync(keepAt) && readdirSync(keepAt).length) throw new Error('KEEP_DIR_NOT_EMPTY');
const repo = keepAt ?? mkdtempSync(join(tmpdir(), 'orchestor-chain-'));
mkdirSync(repo, { recursive: true });
// Neutral git: no user/system config (signing, hooks, templates) can change the rebuilt SHAs.
const env = { PATH: process.env.PATH, HOME: repo, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1', LANG: 'C' };
const git = (args, extra = {}) => execFileSync('git', ['-C', repo, '-c', 'user.name=rebuild', '-c', 'user.email=rebuild@invalid', ...args], { env: { ...env, ...extra }, encoding: 'utf8' }).trim();
const results = []; let branches = {};
try {
  git(['init', '-q', '--initial-branch', 'main']);
  for (const step of chain.order) {
    const patch = join(here, step.patch);
    if (createHash('sha256').update(readFileSync(patch)).digest('hex') !== step.patch_sha256) throw new Error(`PATCH_SHA256_MISMATCH ${step.patch}`);
    if (step.parent && git(['rev-parse', 'HEAD']) !== step.parent) git(['checkout', '-q', '--detach', step.parent]);
    git(['am', '-q', '--committer-date-is-author-date', patch], { GIT_COMMITTER_NAME: step.committer.name, GIT_COMMITTER_EMAIL: step.committer.email });
    const head = git(['rev-parse', 'HEAD']), parent = step.parent ? git(['rev-parse', 'HEAD^']) : null;
    results.push({ export: step.export, expected: step.commit, rebuilt: head, parent_ok: parent === step.parent, tree: git(['rev-parse', 'HEAD^{tree}']), exact: head === step.commit && parent === step.parent });
    if (head !== step.commit) break;
  }
  // Label the rebuilt commits with the project's branch names (HEAD detached first so every name can be set).
  git(['checkout', '-q', '--detach']);
  for (const [branch, commit] of Object.entries(chain.branches)) if (results.some(r => r.rebuilt === commit)) git(['branch', '-f', branch, commit]);
  branches = Object.fromEntries(Object.keys(chain.branches).map(branch => [branch, git(['rev-parse', '--verify', '-q', `refs/heads/${branch}`])]));
} finally {
  const ok = results.length === chain.order.length && results.every(r => r.exact) && Object.entries(chain.branches).every(([branch, commit]) => branches[branch] === commit);
  console.log(JSON.stringify({ ok, steps: results, branches, kept: keepAt }, null, 2));
  if (!keepAt) rmSync(repo, { recursive: true, force: true });
  process.exitCode = ok ? 0 : 1;
}
