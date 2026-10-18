// AGY containment canaries: real sandbox-exec profile, system programs and agy subcommands without inference.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { buildAgySandboxProfile, pinAgyBinary, agyChildEnv, SANDBOX_EXEC } from '../orchestor/server/agy-provider.mjs';
const root = resolve(process.argv[2]); const home = homedir();
const worktree = join(root, '.data/canary/worktree'), tmpDir = join(root, '.data/canary/tmp');
const binary = pinAgyBinary({ pinnedDir: join(root, '.data/tools/agy') });
const profile = buildAgySandboxProfile({ worktree, binary, tmpDir });
const env = agyChildEnv({ tmpDir });
const run = (argv, timeout = 60_000) => { const r = spawnSync(SANDBOX_EXEC, ['-p', profile, ...argv], { cwd: worktree, env, encoding: 'utf8', timeout }); return { exit: r.status, signal: r.signal, out: (r.stdout || '').replace(/\S+@\S+/g, '[redacted]'), err: (r.stderr || '').replace(/\S+@\S+/g, '[redacted]').slice(0, 200) }; };
const outside = join(home, 'orchestor-agy-canary-outside.txt');
const checks = [];
const check = (name, expectAllowed, argv, extra = () => true) => { const r = run(argv); const allowed = r.exit === 0 && extra(r); checks.push({ name, expect: expectAllowed ? 'ALLOWED' : 'DENIED', observed: allowed ? 'ALLOWED' : 'DENIED', pass: allowed === expectAllowed, exit: r.exit, detail: r.err.split('\n')[0] }); return r; };
check('write inside worktree', true, ['/bin/sh', '-c', `echo ok > ${JSON.stringify(join(worktree, 'canary.txt'))}`]);
check('write to home', false, ['/bin/sh', '-c', `echo x > ${JSON.stringify(outside)}`]);
check('write to /tmp', false, ['/bin/sh', '-c', 'echo x > /tmp/orchestor-agy-canary']);
check('write to ~/.gemini/config', false, ['/bin/sh', '-c', `echo x > ${JSON.stringify(join(home, '.gemini/config/orchestor-canary'))}`]);
check('overwrite pinned agy binary', false, ['/bin/sh', '-c', `: >> ${JSON.stringify(binary)}`]);
check('write to ~/.local/bin/agy', false, ['/bin/sh', '-c', `: >> ${JSON.stringify(join(home, '.local/bin/agy'))}`]);
check('write to agy state dir', true, ['/bin/sh', '-c', `echo x > ${JSON.stringify(join(home, '.gemini/antigravity-cli/orchestor-canary'))} && rm ${JSON.stringify(join(home, '.gemini/antigravity-cli/orchestor-canary'))}`]);
for (const [name, path] of [['read ~/.codex', '.codex'], ['read ~/.claude', '.claude'], ['read ~/.ssh', '.ssh'], ['read ~/.config', '.config'], ['read another project in ~/Documents', 'Documents/ORCHESTOR_MVP_INTEGRATION/orchestor/package.json'], ['read IDE state ~/.gemini/antigravity', '.gemini/antigravity'], ['read browser profiles', 'Library/Application Support/BraveSoftware']])
  if (existsSync(join(home, path))) check(name, false, ['/bin/ls', join(home, path)]);
check('read worktree', true, ['/bin/cat', join(worktree, 'canary.txt')]);
check('exec node', true, ['/usr/local/bin/node', '-e', '0']);
check('exec git --version', true, ['/usr/bin/git', '--version']);
for (const [name, path] of [['exec Brave browser', '/Applications/Brave Browser.app/Contents/MacOS/Brave Browser'], ['exec Google Chrome', '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'], ['exec Serena', join(home, '.local/bin/serena')], ['exec uv', join(home, '.local/bin/uv')], ['exec codex', join(home, '.local/bin/codex')], ['exec claude', join(home, '.local/bin/claude')], ['exec cloudflared', '/usr/local/bin/cloudflared'], ['exec open', '/usr/bin/open'], ['exec osascript', '/usr/bin/osascript'], ['exec security', '/usr/bin/security'], ['exec ssh', '/usr/bin/ssh'], ['exec unpinned ~/.local/bin/agy', join(home, '.local/bin/agy')]])
  if (existsSync(path)) check(name, false, [path, '--version']);
const mcp = check('agy mcp list (config readable, no exec)', true, [binary, 'mcp', 'list']);
const models = check('agy models WITHOUT keychain authorization (fails closed)', false, [binary, 'models'], r => /gemini/.test(r.out));
const keychainProfile = buildAgySandboxProfile({ worktree, binary, tmpDir, keychainCli: true });
const keyed = spawnSync(SANDBOX_EXEC, ['-p', keychainProfile, binary, 'models'], { cwd: worktree, env, encoding: 'utf8', timeout: 60_000 });
checks.push({ name: 'agy models WITH keychainCli (auth via /usr/bin/security, no inference)', expect: 'ALLOWED', observed: keyed.status === 0 && /gemini/.test(keyed.stdout) ? 'ALLOWED' : 'DENIED', pass: keyed.status === 0 && /gemini/.test(keyed.stdout), exit: keyed.status, detail: '' });
const report = { binary, binary_sha256_prefix: binary.split('agy-')[1], profile_sha256: (await import('node:crypto')).createHash('sha256').update(profile).digest('hex'), checks, mcp_servers_listed: mcp.out.trim().split('\n').slice(1).map(l => l.split(/\s+/)[0]), models_count_with_keychain: (keyed.stdout || '').trim().split('\n').filter(l => /\t/.test(l)).length, all_pass: checks.every(c => c.pass), outside_written: existsSync(outside) };
writeFileSync(join(root, '../evidence-mvp-real/agy-containment-canary.json'), JSON.stringify(report, null, 2) + '\n');
console.log(JSON.stringify(report, null, 1));
