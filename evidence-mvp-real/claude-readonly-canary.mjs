// Claude Supervisor/Auditor OS write-deny canary: real claude binary, `auth status` only (no inference).
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, realpathSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { buildClaudeReadOnlyProfile, resolveExecutable } from '../orchestor/server/live-runner.mjs';
const root = resolve(process.argv[2]);
const tmpDir = join(root, '.data/claude-tmp/canary'); mkdirSync(tmpDir, { recursive: true, mode: 0o700 });
const worktree = join(root, '.data/canary/worktree'); mkdirSync(worktree, { recursive: true });
const profile = buildClaudeReadOnlyProfile({ tmpDir: realpathSync(tmpDir) });
const claude = resolveExecutable('claude');
const run = (argv, cwd = worktree) => new Promise(done => { let out = ''; const c = spawn('/usr/bin/sandbox-exec', ['-p', profile, ...argv], { cwd, env: { HOME: process.env.HOME, PATH: process.env.PATH, TMPDIR: realpathSync(tmpDir), USER: process.env.USER } }); c.stdout.on('data', d => out += d); c.stderr.on('data', d => out += d); c.on('close', code => done({ code, out })); });
const checks = [];
const auth = await run([claude.path, 'auth', 'status']);
let parsed = {}; try { parsed = JSON.parse(auth.out.slice(auth.out.indexOf('{'))); } catch {}
checks.push({ name: 'claude auth status under write-deny profile', pass: auth.code === 0 && parsed.loggedIn === true, observed: { exit: auth.code, loggedIn: parsed.loggedIn ?? null, authMethod: parsed.authMethod ?? null } });
for (const [name, target] of [['write into an agent worktree', join(worktree, 'claude-canary.txt')], ['write into the ORCHESTOR repository', join(root, 'claude-canary.txt')], ['write to /tmp', '/tmp/claude-ro-canary-2'], ['write to home', join(process.env.HOME, 'claude-ro-canary.txt')]]) {
  const r = await run(['/bin/sh', '-c', `echo x > ${JSON.stringify(target)}`]);
  checks.push({ name, pass: r.code !== 0 && !existsSync(target), observed: { exit: r.code } });
}
const report = { claude_executable: claude.path, claude_sha256: claude.sha256, profile_sha256: createHash('sha256').update(profile).digest('hex'), checks, all_pass: checks.every(c => c.pass) };
writeFileSync(join(root, '../evidence-mvp-real/claude-readonly-canary.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report, null, 1));
