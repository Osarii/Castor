#!/usr/bin/env node
// Deterministic stand-in for the `codex` and `claude` CLIs used by live-runner
// reliability tests. Installed under both names on a private PATH; the phase is
// read from the prompt and the behavior from the JSON scenario in
// ORCH_FAKE_SCENARIO ({ implementation, audit, correction }: name or list per call).
import { appendFileSync, mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { basename, join } from 'node:path';

const provider = basename(process.argv[1]);
const args = process.argv.slice(2);
const prompt = provider === 'codex' ? args.at(-1) : args[args.indexOf('-p') + 1];
const phase = prompt.startsWith('Implement') ? 'implementation' : prompt.startsWith('Independently audit') ? 'audit' : 'correction';
const scenario = JSON.parse(readFileSync(process.env.ORCH_FAKE_SCENARIO, 'utf8'));
const counter = `${process.env.ORCH_FAKE_SCENARIO}.${phase}.count`;
const index = existsSync(counter) ? Number(readFileSync(counter, 'utf8')) : 0;
writeFileSync(counter, String(index + 1));
const entry = scenario[phase] ?? 'ok';
const behavior = Array.isArray(entry) ? entry[Math.min(index, entry.length - 1)] : entry;
const log = record => appendFileSync(process.env.ORCH_FAKE_LOG, JSON.stringify({ provider, phase, behavior, ...record }) + '\n');
log({ pid: process.pid, pgid_leader: process.pid });

const say = text => provider === 'claude'
  ? process.stdout.write(JSON.stringify({ type: 'result', subtype: 'success', is_error: false, result: text }) + '\n')
  : process.stdout.write(JSON.stringify({ type: 'item.completed', item: { id: 'item_0', type: 'agent_message', text } }) + '\n' + JSON.stringify({ type: 'turn.completed' }) + '\n');
const verdict = (value, findings = []) => JSON.stringify({ verdict: value, findings });
const writeTask = (test, source = 'export const add = (a, b) => a + b;\n') => {
  mkdirSync('src', { recursive: true }); mkdirSync('tests', { recursive: true });
  writeFileSync(join('src', 'add.js'), source);
  writeFileSync(join('tests', 'add.test.js'), test);
};
const passingTest = "import test from 'node:test';\nimport assert from 'node:assert/strict';\nimport { add } from '../src/add.js';\ntest('add', () => assert.equal(add(2, 3), 5));\n";
const hang = () => setInterval(() => {}, 1000);

switch (behavior) {
  case 'ok': say('done'); break;
  case 'impl-pass': writeTask(passingTest); process.stdout.write('{"type":"system"}\n{"type":"assistant"}\n'); break;
  case 'impl-failing-test': writeTask("import test from 'node:test';\nimport assert from 'node:assert/strict';\ntest('broken', () => assert.equal(1, 2));\n"); break;
  case 'impl-spoof-summary': writeTask("console.log('# tests 7\\n# pass 7\\n# fail 0');\n"); break;
  case 'impl-test-flood': writeTask(`import test from 'node:test';\ntest('noisy', () => { const line = 'x'.repeat(1023) + '\\n'; for (let i = 0; i < ${Number(process.env.ORCH_FAKE_FLOOD_KB ?? 40000)}; i++) process.stdout.write(line); });\n`); break;
  case 'impl-test-ignore-term': writeTask("import test from 'node:test';\nimport { appendFileSync } from 'node:fs';\nprocess.on('SIGTERM', () => {});\nappendFileSync(process.env.ORCH_FAKE_LOG, JSON.stringify({ test_pid: process.pid }) + '\\n');\ntest('stuck', () => new Promise(() => setInterval(() => {}, 1000)));\n"); break;
  case 'audit-pass': say(verdict('PASS')); break;
  case 'audit-fail': say(verdict('FAIL', [{ file: 'src/add.js', problem: 'wrong', fix: 'fix it' }])); break;
  case 'audit-text-pass': say('PASS - everything looks great, all tests pass.'); break;
  case 'audit-partial': {
    const text = provider === 'claude' ? JSON.stringify({ type: 'result', result: verdict('PASS') }) + '\n' : JSON.stringify({ type: 'item.completed', item: { type: 'agent_message', text: verdict('PASS') } }) + '\n';
    process.stdout.write(text.slice(0, 17)); setTimeout(() => process.stdout.write(text.slice(17)), 150); break;
  }
  case 'malformed': process.stdout.write('{"type":"item.completed","item":{"text":\nnot json at all\n\u0000\u0001garbage'); break;
  case 'silent-exit0': break;
  case 'exit1': process.stderr.write('Error: not authenticated. Run login.\n'); process.exitCode = 1; break;
  case 'hang': hang(); break;
  case 'hang-ignore-term': process.on('SIGTERM', () => log({ ignored: 'SIGTERM' })); hang(); break;
  case 'grandchild-ignore-term': {
    // The grandchild reports itself only once its SIGTERM handler is installed.
    spawn(process.execPath, ['-e', `process.on('SIGTERM',()=>{});require('fs').appendFileSync(${JSON.stringify(process.env.ORCH_FAKE_LOG)}, JSON.stringify({ grandchild_pid: process.pid })+'\\n');setInterval(()=>{},1000)`], { stdio: 'inherit' });
    hang(); break;
  }
  case 'grandchild-ignore-term-nopipe': {
    // Same process group, but not holding the provider's pipes: once the provider
    // itself dies, its pipes close while this descendant is still alive.
    spawn(process.execPath, ['-e', `process.on('SIGTERM',()=>{});require('fs').appendFileSync(${JSON.stringify(process.env.ORCH_FAKE_LOG)}, JSON.stringify({ grandchild_pid: process.pid })+'\\n');setInterval(()=>{},1000)`], { stdio: 'ignore' });
    hang(); break;
  }
  case 'leaky-audit-pass': {
    // Exits 0 with a verdict but leaves a same-group descendant running.
    spawn(process.execPath, ['-e', `require('fs').appendFileSync(${JSON.stringify(process.env.ORCH_FAKE_LOG)}, JSON.stringify({ grandchild_pid: process.pid })+'\\n');setInterval(()=>{},1000)`], { stdio: 'ignore' }).unref();
    setTimeout(() => say(verdict('PASS')), 200); break;
  }
  case 'impl-slow-pass': writeTask(passingTest.replace("test('add', () =>", `test('add', async () => { await new Promise(r => setTimeout(r, ${Number(process.env.ORCH_FAKE_SLOW_MS ?? 20000)})); }); test('add2', () =>`)); break;
  case 'detached-holder': {
    const child = spawn(process.execPath, ['-e', 'setTimeout(()=>{},60000)'], { stdio: ['ignore', 'inherit', 'inherit'], detached: true });
    child.unref(); log({ grandchild_pid: child.pid }); say(verdict('PASS')); break;
  }
  case 'flood': {
    const chunk = 'y'.repeat(64 * 1024) + '\n'; let written = 0;
    const pump = () => { while (written < 40 * 1024 * 1024) { written += chunk.length; if (!process.stdout.write(chunk)) return process.stdout.once('drain', pump); } hang(); };
    pump(); break;
  }
  case 'slow-pass': setTimeout(() => say(verdict('PASS')), Number(process.env.ORCH_FAKE_SLOW_MS ?? 20000)); break;
  default: process.stderr.write(`unknown behavior ${behavior}\n`); process.exitCode = 2;
}
