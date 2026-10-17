#!/usr/bin/env node
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { createPlan, inspect, approve, next, verify } from '../src/executor.mjs';
import { DatabaseSync } from 'node:sqlite';

const fail = code => { throw new Error(`ORCH_M05B1_${code}`); };
const output = value => process.stdout.write(`${JSON.stringify(value, null, 2)}\n`);
function options(args) { const result = {}; for (let i = 0; i < args.length; i += 2) { if (!args[i]?.startsWith('--') || !args[i + 1] || result[args[i]]) fail('ARGS'); result[args[i]] = args[i + 1]; } return result; }
function stateOption(opts) { if (!opts['--state']) fail('STATE_REQUIRED'); return resolve(opts['--state']); }
async function main() {
  const [command, ...args] = process.argv.slice(2);
  if (command === 'doctor') { const db = new DatabaseSync(':memory:'); db.exec('CREATE TABLE probe (id INTEGER)'); db.close(); return output({ status: 'OK', node: process.version, sqlite: 'node:sqlite experimental', provider_invocations: 0 }); }
  if (command === 'plan') { const opts = options(args); for (const key of Object.keys(opts)) if (!['--file', '--state', '--repo', '--disposable-root', '--worktree-root'].includes(key)) fail('ARGS'); if (!opts['--file'] || !opts['--repo'] || !opts['--disposable-root'] || !opts['--worktree-root']) fail('ARGS'); return output(createPlan({ file: resolve(opts['--file']), stateFile: stateOption(opts), repo: opts['--repo'], disposableRoot: opts['--disposable-root'], worktreeRoot: opts['--worktree-root'] })); }
  if (command === 'inspect' || command === 'status') { const opts = options(args); return output(inspect(stateOption(opts))); }
  if (command === 'approve') { const opts = options(args); if (!opts['--plan-sha'] || !opts['--base-sha'] || !opts['--token']) fail('ARGS'); return output(approve({ stateFile: stateOption(opts), planHash: opts['--plan-sha'], baseSha: opts['--base-sha'], token: opts['--token'] })); }
  if (command === 'next') { const opts = options(args); return output(next({ stateFile: stateOption(opts) })); }
  if (command === 'verify') { const opts = options(args); return output(verify(stateOption(opts))); }
  fail('USAGE');
}
main().catch(error => { output({ status: 'BLOCKED', reason: /^ORCH_M05B1_[A-Z_]+$/.test(error.message) ? error.message : 'ORCH_M05B1_UNEXPECTED' }); process.exitCode = 1; });
