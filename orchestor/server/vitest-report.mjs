import { isAbsolute, relative } from 'node:path';

export const sanitizeVitestDiagnostic = value => String(value ?? '').replace(/\x1b\[[0-?]*[ -/]*[@-~]/g, '').replace(/\bBearer\s+\S+/gi, 'Bearer [redacted]').replace(/\b(?:sk|pk|rk)-[A-Za-z0-9_-]{16,}/g, '[api-key]').replace(/\b(?:gh[pousr]|xox[abprs])[-_][A-Za-z0-9_-]{16,}/g, '[token]').replace(/\beyJ[\w-]{8,}\.[\w-]{8,}\.[\w-]{8,}/g, '[jwt]').replace(/\/(?:Users|private|var|tmp|home|Volumes)\/[^\s:)'"`]+/g, '[ruta]');
const safeFile = (name, packageDir) => {
  if (typeof name !== 'string' || !name) return '[archivo de prueba]';
  const file = isAbsolute(name) ? packageDir ? relative(packageDir, name) : '' : name;
  return file && !isAbsolute(file) && !file.split('/').includes('..') && !file.startsWith('.') ? file : '[archivo de prueba]';
};

export function summarizeVitestReport(json, { packageDir = null, sanitize = value => value } = {}) {
  let report;
  try { report = typeof json === 'string' ? JSON.parse(json) : json; } catch { report = null; }
  if (!report || typeof report !== 'object' || Array.isArray(report)) return { total: null, passed: null, failed: null, failures: [], omitted_failures: 0 };
  const count = value => Number.isSafeInteger(value) && value >= 0 ? value : null;
  const failures = []; let omitted = 0, remaining = 5950;
  for (const suite of Array.isArray(report.testResults) ? report.testResults : []) {
    if (!suite || suite.status !== 'failed') continue;
    const file = safeFile(suite.name, packageDir);
    const assertions = Array.isArray(suite.assertionResults) ? suite.assertionResults.filter(item => item?.status === 'failed') : [];
    const entries = assertions.length ? assertions.flatMap(item => (Array.isArray(item.failureMessages) && item.failureMessages.length ? item.failureMessages : [suite.message ?? 'Prueba fallida']).map(message => ({ test: item.fullName ?? item.title ?? '[prueba]', message }))) : [{ test: '[suite]', message: suite.message ?? 'Suite fallida' }];
    for (const entry of entries) {
      const test = sanitizeVitestDiagnostic(sanitize(entry.test)).slice(0, 300);
      const message = sanitizeVitestDiagnostic(sanitize(entry.message)).slice(0, 1500);
      const size = file.length + test.length + message.length + 6;
      if (size > remaining) { omitted++; continue; }
      failures.push({ file, test, message }); remaining -= size;
    }
  }
  return { total: count(report.numTotalTests), passed: count(report.numPassedTests), failed: count(report.numFailedTests), failures, omitted_failures: omitted };
}

export function formatVitestFailures(summary) {
  return [...summary.failures.map(({ file, test, message }) => `${file} · ${test}: ${message}`), ...(summary.omitted_failures ? [`y ${summary.omitted_failures} más`] : [])].join('\n');
}
