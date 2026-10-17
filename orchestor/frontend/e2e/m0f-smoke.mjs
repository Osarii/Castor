// Fixture-only browser acceptance: no provider, worktree, or Git integration is invoked.
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright';

const [base = 'http://127.0.0.1:5174', evidence = '/private/tmp/orchestor-m0h-artifacts', pairing] = process.argv.slice(2);
if (!pairing) throw new Error('M0H_FIXTURE_PAIRING_REQUIRED');
mkdirSync(evidence, { recursive: true, mode: 0o700 });
const plan = {
  schema: 'orchestor.plan/v2', objective: 'Verify a three-task browser simulation without a real provider.', disposable_only: true,
  tasks: [
    ['task-api', [], 'src/api/**'], ['task-server', ['task-api'], 'src/server/**'], ['task-client', ['task-server'], 'src/client/**'],
  ].map(([id, depends_on, write_scope]) => ({ id, depends_on, write_scope: [write_scope], owner: `fixture-${id}`, acceptance_criteria: ['The task completes only through the simulated dispatcher.'], provider: { name: 'codex', model: 'fixture-only', budget: { timeout_ms: 1000, context_bytes: 1024, output_bytes: 1024 } }, verification_commands: [['node', '--version']] })),
};
const browser = await chromium.launch(); const failures = [];
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } }); const page = await context.newPage(); page.setDefaultTimeout(8000); page.setDefaultNavigationTimeout(8000);
  page.on('console', message => { if (message.type() === 'error') failures.push(`console: ${message.text()}`); });
  page.on('pageerror', error => failures.push(`page: ${error.message}`));
  page.on('response', response => { if (response.status() >= 400) failures.push(`http ${response.status()}: ${new URL(response.url()).pathname}`); });
  console.log('M0-H: landing'); await page.goto(base, { waitUntil: 'networkidle' }); assert.ok(await page.getByRole('heading', { level: 1, name: 'Un director para tus agentes de código.' }).isVisible()); await page.screenshot({ path: join(evidence, '01-landing.png'), fullPage: true });
  console.log('M0-H: opening session'); await page.getByRole('button', { name: 'Abrir sesión de orquestación: crea o recupera tu sesión local' }).click(); await page.waitForURL(/\/sessions\//); await page.getByRole('heading', { name: 'Chat con ORCHESTOR' }).waitFor(); console.log('M0-H: workspace');
  assert.ok(await page.getByText('ISOLATION_UNAVAILABLE').first().isVisible()); assert.ok(await page.getByText('SIMULATED EXECUTION — NO REAL PROVIDER INVOCATION').first().isVisible()); assert.ok(await page.getByText('Primero crea un Plan v2 válido.').count()); await page.screenshot({ path: join(evidence, '02-workspace-initial.png'), fullPage: true });
  const sessionId = page.url().split('/').pop(); const select = page.getByLabel('Proyectos desechables registrados'); await select.selectOption({ index: 1 }); await page.getByText('Plan y grafo de tareas').waitFor(); await page.screenshot({ path: join(evidence, '03-project-selected.png'), fullPage: true });
  await page.getByText('Importar Plan v2 JSON creado por operador').click(); await page.getByLabel('Plan v2 JSON').fill(JSON.stringify(plan)); await page.getByRole('button', { name: 'Importar y validar' }).click(); await page.getByText(/^Plan v2 válido · SHA/).waitFor();
  for (const name of ['task-api', 'task-server', 'task-client']) assert.ok(await page.getByText(name, { exact: true }).count()); await page.screenshot({ path: join(evidence, '04-plan-prepared.png'), fullPage: true });
  await page.getByLabel(/Código de operador/).fill(pairing); await page.getByRole('button', { name: 'Emparejar' }).click(); await page.getByText(/Este navegador está emparejado/).waitFor();
  await page.getByRole('button', { name: 'Preparar flujo', exact: true }).click(); await page.getByText('PLAN_PENDING').last().waitFor(); await page.screenshot({ path: join(evidence, '05-workflow-prepared.png'), fullPage: true });
  await page.getByRole('button', { name: 'Aprobar plan exacto' }).last().click(); await page.getByText('PLAN_APPROVED').last().waitFor(); await page.screenshot({ path: join(evidence, '06-workflow-approved.png'), fullPage: true });
  await page.getByRole('button', { name: 'Iniciar simulación' }).last().click(); await page.getByText('WORKFLOW_SIMULATION_COMPLETED').last().waitFor();
  const body = await page.locator('body').innerText(); for (const event of ['TASK_READY', 'TASK_DISPATCHED', 'TASK_RUNNING', 'TASK_VERIFYING', 'SIMULATED_TASK_COMPLETED', 'NEXT_TASK_READY']) assert.match(body, new RegExp(event));
  assert.ok(body.indexOf('task-api') < body.indexOf('task-server') && body.indexOf('task-server') < body.indexOf('task-client')); assert.equal(body.includes('AWAITING_INTEGRATION_APPROVAL'), false); assert.equal(body.includes('INTEGRATED_LOCAL'), false); await page.screenshot({ path: join(evidence, '07-workflow-completed.png'), fullPage: true });
  await page.reload({ waitUntil: 'networkidle' }); await page.getByText('WORKFLOW_SIMULATION_COMPLETED').last().waitFor(); await page.screenshot({ path: join(evidence, '08-workflow-reloaded.png'), fullPage: true });
  await page.setViewportSize({ width: 390, height: 844 }); assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)); await page.screenshot({ path: join(evidence, '09-workflow-mobile.png'), fullPage: true });
  const intruder = await browser.newContext({ viewport: { width: 1280, height: 800 } }); const other = await intruder.newPage(); await other.goto(`${base}/sessions/${sessionId}`, { waitUntil: 'networkidle' }); await other.getByRole('heading', { name: 'Esta sesión no existe' }).waitFor(); await intruder.close();
  assert.deepEqual(failures, []); await context.close(); console.log(`M0-H Playwright PASS\nArtifacts: ${evidence}`);
} finally { await browser.close(); }
