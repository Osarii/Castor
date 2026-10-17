// B4 Director smoke: real static frontend + API, ephemeral SQLite data only.
import assert from "node:assert/strict"
import { mkdtempSync, mkdirSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join, resolve } from "node:path"
import { chromium } from "playwright"
import { createApi } from "../../server/app.mjs"

let port
let base
const dataDir = mkdtempSync(join(tmpdir(), "orchestor-b4-director-data-"))
const evidenceDir = mkdtempSync(join(tmpdir(), "orchestor-b4-director-evidence-"))
const staticDir = resolve("dist")
const api = createApi({ dataDir, allowedOrigins: ["http://127.0.0.1:1"], pairingCode: "ABCD-EFGH", staticDir })
const specification = `## Requisitos
- La interfaz debe poder usarse con teclado.
## Tareas
### ui-shell
- Owner: frontend
- Write scope: src/ui/**
- Acceptance: La interfaz responde por teclado.
- Provider: codex
- Model: operador-configurado
- Timeout ms: 60000
- Context bytes: 10000
- Output bytes: 4000
- Verify: npm test
### api-data
- Owner: backend
- Write scope: src/api/**
- Depends on: ui-shell
- Acceptance: La API devuelve datos documentados.
- Provider: claude
- Model: operador-configurado
- Timeout ms: 60000
- Context bytes: 10000
- Output bytes: 4000
- Verify: npm test`

await new Promise((resolve, reject) => { api.server.once("error", reject); api.server.listen(0, "127.0.0.1", resolve) })
port = api.server.address().port
base = `http://127.0.0.1:${port}`
api.guard.allowedOrigins = new Set([base])
api.guard.allowedHosts = new Set([`127.0.0.1:${port}`])
const browser = await chromium.launch()
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } })
  const page = await context.newPage()
  const requests = []
  page.on("request", (request) => requests.push(`${request.method()} ${new URL(request.url()).pathname}`))
  await page.goto(base, { waitUntil: "networkidle" })
  await page.getByRole("button", { name: "Abrir sesión de orquestación: crea o recupera tu sesión local" }).click()
  await page.waitForURL(/\/sessions\/[0-9a-f-]{36}$/)
  const sessionId = page.url().split("/").pop()
  await page.getByRole("heading", { name: "Director / Preparar plan" }).waitFor()
  await page.getByLabel("Objetivo").fill("Preparar el desarrollo verificable de JCVH")
  await page.getByLabel("Especificación Markdown").fill(specification)
  await page.getByRole("button", { name: "Crear borrador estructurado" }).click()
  await page.getByText("Plan v2 válido").waitFor()
  const sha = await page.locator("text=Plan v2 válido").locator("..")?.textContent()
  assert.match(sha ?? "", /[0-9a-f]{64}/)
  assert.ok(await page.getByText("ui-shell").count())
  assert.ok(await page.getByText("src/ui/**").count())
  await page.getByRole("group", { name: "Grafo de dependencias del plan" }).waitFor()
  const download = page.waitForEvent("download")
  await page.getByRole("button", { name: "Exportar JSON" }).click()
  const file = await download
  const chunks = []
  for await (const chunk of await file.createReadStream()) chunks.push(chunk)
  const exported = JSON.parse(Buffer.concat(chunks).toString("utf8"))
  assert.equal(exported.schema, "orchestor.plan/v2")
  assert.deepEqual(exported.tasks.map((task) => [task.id, task.write_scope, task.depends_on]), [["ui-shell", ["src/ui/**"], []], ["api-data", ["src/api/**"], ["ui-shell"]]])
  await page.getByRole("button", { name: "Autorizar fixture local y proponer Plan v2" }).click()
  await page.getByText("fixture local (sin proveedor)").waitFor()
  assert.ok(await page.getByText(/llamadas reales: 0/).count())
  await page.screenshot({ path: join(evidenceDir, "director-desktop.png"), fullPage: true })
  for (const [label, viewport] of [["director-mobile-390.png", { width: 390, height: 844 }], ["director-tablet-834.png", { width: 834, height: 1112 }]]) {
    await page.setViewportSize(viewport)
    assert.ok(await page.getByRole("heading", { name: "Director / Preparar plan" }).isVisible())
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1))
    await page.screenshot({ path: join(evidenceDir, label), fullPage: true })
  }
  await page.setViewportSize({ width: 1440, height: 900 })
  await page.getByLabel("Especificación Markdown").fill("## Requisitos\n- Falta configuración")
  await page.getByRole("button", { name: "Crear borrador estructurado" }).click()
  await page.getByText("SPECIFICATION_REQUIRED").waitFor().catch(() => page.getByText("TASKS_REQUIRED").waitFor())
  assert.ok(await page.getByText("NEEDS_INPUT").count())
  const other = await browser.newContext({ viewport: { width: 1280, height: 800 } })
  const intruder = await other.newPage()
  await intruder.goto(base, { waitUntil: "networkidle" })
  await intruder.getByRole("button", { name: "Abrir sesión de orquestación: crea o recupera tu sesión local" }).click()
  await intruder.waitForURL(/\/sessions\//)
  const privateRead = await intruder.evaluate((id) => fetch(`/api/sessions/${id}/drafts`).then((response) => response.status), sessionId)
  assert.equal(privateRead, 404)
  await other.close()
  assert.equal(requests.some((request) => request.includes("/api/providers/") || request.includes("/api/projects/")), false)
  assert.ok(requests.some((request) => request.includes("/generative-drafts")))
  assert.equal((await (await fetch(`${base}/api/health`, { headers: { Host: `127.0.0.1:${port}` } })).json()).provider_invocations, 0)
  console.log(`B4 Director smoke PASS\nEvidence: ${evidenceDir}\nProvider calls: 0`)
  await context.close()
} finally {
  await browser.close()
  await new Promise((resolve) => api.server.close(resolve))
  rmSync(dataDir, { recursive: true, force: true })
}
