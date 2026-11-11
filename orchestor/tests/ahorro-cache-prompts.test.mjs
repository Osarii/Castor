import { test } from 'node:test';
import { strict as assert } from 'node:assert';
import { implementerPrompt, auditorPrompt, repairPrompt } from '../server/mission-orchestration.mjs';

const acceptance = 'npm test (node --test)';
const assignment = { agent: 'codex', instructions: 'Implement the change', write_scope: ['src/a.js'] };
const objective = 'Implement a stable cache prefix';
const shared = { objective, assignment, acceptance };
const prefix = (prompt, marker) => prompt.slice(0, prompt.indexOf(marker));

test('implementation keeps its prefix across worktrees', () => {
  const a = implementerPrompt({ ...shared, worktree: '/tmp/one' });
  const b = implementerPrompt({ ...shared, worktree: '/tmp/two' });
  assert.equal(prefix(a, 'Working in the isolated'), prefix(b, 'Working in the isolated'));
  assert.notEqual(a, b);
});

test('repair keeps its prefix across findings and test errors', () => {
  const a = repairPrompt({ ...shared, findings: [{ problem: 'one' }], testReport: { exit_code: 1, output: 'error one' } });
  const b = repairPrompt({ ...shared, findings: [{ problem: 'two' }], testReport: { exit_code: 2, output: 'error two' } });
  assert.equal(prefix(a, 'Independent audit findings'), prefix(b, 'Independent audit findings'));
  assert.notEqual(a, b);
});

test('audit keeps its prefix across candidate diffs and test errors', () => {
  const plan = { assignments: [assignment] };
  const candidate = { candidate_sha: 'one', base_sha: 'base', files: [], scope_ok: true, scope_violations: [], diff: 'first' };
  const a = auditorPrompt({ objective, plan, candidate, tests: { exit_code: 1, passed: 0, total: 1 } });
  const b = auditorPrompt({ objective, plan, candidate: { ...candidate, candidate_sha: 'two', diff: 'second' }, tests: { exit_code: 2, passed: 0, total: 1 } });
  assert.equal(prefix(a, 'Candidate commit'), prefix(b, 'Candidate commit'));
  assert.notEqual(a, b);
});
