import { chromium } from 'playwright'
const browser = await chromium.launch({ headless: true })
try {
  const page = await browser.newPage()
  const bad = []
  page.on('console', message => { if (message.type() === 'error') bad.push({ kind: 'console', text: message.text(), location: message.location() }) })
  page.on('response', response => { if (response.status() >= 400) bad.push({ kind: 'response', status: response.status(), url: response.url() }) })
  await page.goto('http://127.0.0.1:5173/workspace', { waitUntil: 'networkidle' })
  await page.getByLabel('Mensaje para ORCHESTOR').waitFor()
  await page.waitForTimeout(3000)
  console.log(JSON.stringify({ url: page.url(), failures: bad }, null, 2))
} finally { await browser.close() }
