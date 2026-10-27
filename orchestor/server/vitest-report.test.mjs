import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { formatVitestFailures, summarizeVitestReport } from './vitest-report.mjs';

test('F13 Vitest 5 assertion failures carry safe file, test and message', () => {
  const report = readFileSync(new URL('./fixtures/vitest5-failed.json', import.meta.url), 'utf8');
  const summary = summarizeVitestReport(report, { packageDir: '/candidate/frontend' });
  assert.deepEqual([summary.total, summary.passed, summary.failed], [1, 0, 1]);
  assert.equal(summary.failures[0].file, 'tests/category.test.js');
  assert.equal(summary.failures[0].test, 'getByLabelText categoría finds one input');
  assert.match(summary.failures[0].message, /Found multiple elements/);
  assert.doesNotMatch(JSON.stringify(summary), /\/Users\/|\x1b\[/);
  assert.match(formatVitestFailures(summary), /tests\/category.test.js · getByLabelText categoría/);
});

test('F13 Vitest suite fallback, malformed JSON and output bounds', () => {
  assert.deepEqual(summarizeVitestReport('{broken').failures, []);
  const suite = summarizeVitestReport({ testResults: [{ name: '/outside/suite.test.js', status: 'failed', message: 'Suite failed' }] }, { packageDir: '/tmp/project' });
  assert.equal(suite.failures[0].file, '[archivo de prueba]');
  assert.equal(suite.failures[0].test, '[suite]');
  assert.equal(suite.failures[0].message, 'Suite failed');
  const repeated = summarizeVitestReport({ testResults: [{ name: 'tests/a.test.js', status: 'failed', assertionResults: Array.from({ length: 20 }, (_, i) => ({ status: 'failed', title: `test ${i}`, failureMessages: ['x'.repeat(2000)] })) }] });
  assert.ok(repeated.failures.every(item => item.message.length <= 1500));
  assert.ok(repeated.omitted_failures > 0);
  assert.match(formatVitestFailures(repeated), /y \d+ más/);
  assert.ok(formatVitestFailures(repeated).length <= 6000);
  assert.deepEqual(summarizeVitestReport({ numTotalTests: 1, numPassedTests: 1, numFailedTests: 0, testResults: [] }).failures, []);
  const sensitive = summarizeVitestReport({ testResults: [{ name: 'tests/x.test.js', status: 'failed', assertionResults: [{ status: 'failed', title: 'x', failureMessages: ['\x1b[31mFailure at /private/tmp/secret/file.js and /Users/person/secret.js\x1b[0m'] }] }] });
  assert.doesNotMatch(JSON.stringify(sensitive), /\/private\/|\/Users\/|\x1b\[/);
});
