import assert from 'node:assert/strict'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { resolve, join } from 'node:path'
import { chromium } from 'playwright'

const root = resolve('../..')
const evidence = join(root, 'evidence')
const implementer = process.argv[2] ?? 'codex'
assert.ok(['codex', 'claude'].includes(implementer))
const auditor = implementer === 'codex' ? 'claude' : 'codex'
const base = process.env.ORCHESTOR_BASE_URL ?? 'http://127.0.0.1:5173'
const task = process.env.ORCHESTOR_TASK ?? 'Create a simple JavaScript task manager with add, edit, complete and delete operations, plus automated tests.'
mkdirSync(evidence, { recursive: true })
const started = Date.now()
const browser = await chromium.launch({ headless: true })
const report = { requested_url: `${base}/workspace`, implementer, auditor, screenshots: [], events: [], cli_invocations: [] }
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: 1 })
  const errors = []
  page.on('pageerror', error => errors.push(error.message))
  page.on('console', message => { if (message.type() === 'error') errors.push(message.text()) })
  page.on('response', async response => {
    if (response.url().includes('/api/sessions/') && response.url().endsWith('/runs')) {
      report.run_submission_status = response.status()
      try { report.run_id = (await response.json()).run_id } catch {}
    }
  })
  await page.goto(report.requested_url, { waitUntil: 'networkidle' })
  await page.getByLabel('Mensaje para ORCHESTOR').waitFor({ timeout: 30000 })
  await page.locator('select[aria-label="Proyecto desechable"]').waitFor()
  report.actual_browser_url = page.url()
  assert.match(report.actual_browser_url, /\/workspace\/chat\/[0-9a-f-]{36}$/)
  report.input_visible = await page.getByLabel('Mensaje para ORCHESTOR').isVisible()
  assert.equal(report.input_visible, true)
  const entryShot = join(evidence, `general-purpose-chat-${implementer}-entry.png`)
  await page.screenshot({ path: entryShot, fullPage: true })
  report.screenshots.push(entryShot)

  const projectSelect = page.locator('select[aria-label="Proyecto desechable"]')
  await page.getByLabel('Nombre del proyecto nuevo').fill('Task manager fresh project')
  const createdProjectResponse = page.waitForResponse(response => response.request().method() === 'POST' && response.url().endsWith('/api/live-projects') && response.status() === 201)
  await page.getByRole('button', { name: 'Crear proyecto desechable' }).click()
  const createdProject = (await (await createdProjectResponse).json()).project
  await page.waitForFunction(id => {
    const select = document.querySelector('select[aria-label="Proyecto desechable"]')
    return select instanceof HTMLSelectElement && select.value === id
  }, createdProject.id, { timeout: 30000 })
  report.project_id = await projectSelect.inputValue()
  report.repository_root = await page.locator('section[aria-label="Proyecto desechable"] p').first().textContent()
  assert.match(report.repository_root ?? '', /\.data\/live-projects\/project-/)

  await page.getByLabel('Implementer').selectOption(implementer)
  report.task = task
  await page.getByLabel('Mensaje para ORCHESTOR').fill(report.task)
  await page.getByRole('button', { name: 'Enviar mensaje' }).click()
  const progress = page.locator('[aria-live="polite"]').filter({ hasText: 'provider_started' })
  await progress.waitFor({ timeout: 180000 })
  report.provider_started_visible = true
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-live="polite"] p')].some(p => p.textContent?.includes('provider_started') && p.textContent?.includes('implementation')), null, { timeout: 180000 })
  report.events.push('provider_started:implementation')
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-live="polite"] p')].some(p => p.textContent?.includes('tests_completed') && p.textContent?.includes('implementation')), null, { timeout: 900000 })
  report.events.push('tests_completed:implementation')
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-live="polite"] p')].some(p => p.textContent?.includes('audit_completed')), null, { timeout: 900000 })
  report.events.push('audit_completed')
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-live="polite"] p')].some(p => p.textContent?.includes('run_finished')), null, { timeout: 900000 })
  report.events.push('run_finished')
  const finalEvent = await page.evaluate(() => {
    const nodes = [...document.querySelectorAll('[aria-live="polite"] p')]
    return nodes.map(node => node.textContent ?? '').filter(value => value.startsWith('run_finished')).at(-1) ?? ''
  })
  report.final_progress = finalEvent
  assert.match(finalEvent, /VERIFIED/)
  assert.match(finalEvent, /PASS/)
  assert.match(finalEvent, /audit.*PASS/i)
  assert.match(finalEvent, /src\//)
  await page.waitForFunction(() => [...document.querySelectorAll('[aria-label="Historial del chat"] li p')].some(p => p.textContent?.includes('Ejecución VERIFIED.')), null, { timeout: 30000 })
  const chatResult = await page.getByRole('list', { name: 'Historial del chat' }).textContent()
  report.final_chat = chatResult
  assert.match(chatResult ?? '', /Ejecución VERIFIED\./)
  assert.match(chatResult ?? '', /Pruebas finales: PASS/)
  assert.match(chatResult ?? '', /Auditoría independiente: PASS/)
  await page.getByText(/Ejecución VERIFIED\./).waitFor()
  const receiptPath = join(evidence, `${report.run_id}.json`)
  const receipt = JSON.parse(readFileSync(receiptPath, 'utf8'))
  assert.equal(receipt.project_id, report.project_id)
  assert.equal(receipt.repo, report.repository_root)
  report.cli_invocations = receipt.cli_receipts
  report.test_result = receipt.result.tests.final
  report.audit_passed = receipt.result.audit_passed
  report.changed_files = receipt.result.changed_files
  report.worktree_path = receipt.worktree
  assert.ok(report.cli_invocations.some(value => value.provider === implementer && value.phase === 'implementation' && value.exit_code === 0))
  assert.ok(report.cli_invocations.some(value => value.provider === auditor && value.phase === 'audit' && value.exit_code === 0))
  assert.ok(report.test_result.passed > 0)
  assert.equal(report.audit_passed, true)
  const finalShot = join(evidence, `general-purpose-chat-${implementer}-final.png`)
  await page.screenshot({ path: finalShot, fullPage: true })
  report.screenshots.push(finalShot)
  report.page_errors = errors
  assert.deepEqual(errors, [])
  report.elapsed_ms = Date.now() - started
  const output = join(evidence, `general-purpose-chat-${implementer}-playwright.json`)
  writeFileSync(output, JSON.stringify(report, null, 2))
  console.log(JSON.stringify(report, null, 2))
} finally {
  await browser.close()
}
