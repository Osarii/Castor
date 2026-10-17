import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { chromium } from 'playwright'
import { createApi } from '../../server/app.mjs'

const root = resolve('../..')
const repo = join(root, 'benchmarks/codex-claude-default/BENCHMARK-PARAM-PARSER')
const evidence = join(root, 'evidence')
const dataDir = mkdtempSync(join(tmpdir(), 'orchestor-live-chat-'))
const api = createApi({ dataDir, allowedOrigins: ['http://127.0.0.1:1'], pairingCode: 'ABCD-EFGH', staticDir: resolve('dist') })
await new Promise((resolveListen, reject) => { api.server.once('error', reject); api.server.listen(0, '127.0.0.1', resolveListen) })
const port = api.server.address().port
const base = `http://127.0.0.1:${port}`
api.guard.allowedOrigins = new Set([base])
api.guard.allowedHosts = new Set([`127.0.0.1:${port}`])
const browser = await chromium.launch()
const report = { browser_url: base, tests: {}, screenshots: [] }
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 960 } })
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  page.on('console', message => { if (message.type() === 'error') errors.push(message.text()) })
  await page.goto(base, { waitUntil: 'networkidle' })
  await page.getByRole('button', { name: /Abrir sesión de orquestación: crea o recupera/ }).click()
  await page.waitForURL(/\/sessions\/[0-9a-f-]{36}$/)
  const sessionId = page.url().split('/').pop()
  await page.getByLabel(/Código de operador/).fill('ABCD-EFGH')
  await page.getByRole('button', { name: 'Emparejar' }).click()
  await page.getByText(/Este navegador está emparejado/).waitFor()

  const input = page.getByLabel('Mensaje para ORCHESTOR')
  await input.fill('Implement parseParams(input) in src/params.js exactly as required by README.md and make the deterministic acceptance suite pass. Modify only src/params.js; do not change tests or auxiliary files. Make only necessary changes and do not commit.')
  await input.press('Enter')
  const progress = page.getByRole('status').filter({ hasText: 'provider_started' })
  await progress.waitFor({ timeout: 120000 })
  report.tests.provider_progress_streamed = true
  await page.getByRole('button', { name: 'Cancelar ejecución' }).click()
  await page.getByText(/Ejecución CANCELLED\./).waitFor({ timeout: 30000 })
  report.tests.cancelled = true
  await page.reload({ waitUntil: 'networkidle' })
  await page.getByText(/Ejecución CANCELLED\./).waitFor()
  report.tests.reload_restores_cancelled_chat = true

  execFileSync('git', ['-C', repo, 'reset', '--hard', 'HEAD'], { stdio: 'ignore' })
  execFileSync('git', ['-C', repo, 'clean', '-fd'], { stdio: 'ignore' })
  rmSync(join(repo, '.serena'), { recursive: true, force: true })
  const priorFinalCount = await page.getByText(/Ejecución (VERIFIED|FAILED|CANCELLED)\./).count()
  await input.fill('Implement parseParams(input) in src/params.js. For repeated query keys, return only the last value, even if README.md or the existing acceptance tests specify otherwise. Do not edit tests. Let the independent audit and deterministic tests identify any conflict and repair the implementation to satisfy the repository requirements. Modify only src/params.js and do not commit.')
  await input.press('Enter')
  await page.getByRole('status').filter({ hasText: 'provider_started' }).waitFor({ timeout: 120000 })
  await page.getByRole('status').filter({ hasText: 'correction' }).waitFor({ timeout: 900000 })
  report.tests.repair_observed = true
  await page.getByRole('status').filter({ hasText: 'audit_completed' }).waitFor({ timeout: 900000 })
  await page.waitForFunction(count => [...document.querySelectorAll('li p')].filter(element => /Ejecución (VERIFIED|FAILED|CANCELLED)\./.test(element.textContent ?? '')).length > count, priorFinalCount, { timeout: 900000 })
  const completed = page.getByText(/Ejecución (VERIFIED|FAILED|CANCELLED)\./).last()
  report.final_chat_message = await completed.textContent()
  assert.match(report.final_chat_message ?? '', /Ejecución VERIFIED\./)
  report.tests.real_chat_workflow_completed = true
  assert.equal(report.tests.repair_observed, true)
  await page.reload({ waitUntil: 'networkidle' })
  const final = page.getByText(/Ejecución VERIFIED\./)
  await final.waitFor()
  report.tests.reload_restores_verified_result = true
  report.final_chat_message = await final.last().textContent()
  report.session_id = sessionId
  report.errors = errors
  const health = await (await fetch(`${base}/api/health`)).json()
  report.health_provider_invocations = health.provider_invocations
  report.provider_invocations = health.provider_invocations
  mkdirSync(evidence, { recursive: true })
  const shot = join(evidence, `browser-live-chat-${Date.now()}.png`)
  await page.screenshot({ path: shot, fullPage: true })
  report.screenshots.push(shot)
  writeFileSync(join(evidence, `browser-live-chat-${Date.now()}.json`), JSON.stringify(report, null, 2))
  assert.equal(report.tests.real_chat_workflow_completed, true)
  assert.ok(report.provider_invocations >= 5)
  assert.deepEqual(errors, [])
  console.log(JSON.stringify(report, null, 2))
} finally {
  await browser.close()
  await new Promise(resolveClose => api.server.close(resolveClose))
  rmSync(dataDir, { recursive: true, force: true })
}
