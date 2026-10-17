// End-to-end smoke for ORCHESTOR B3 against a running API + frontend.
// Usage: node e2e/smoke.mjs <baseUrl> <evidenceDir> [pairingCode]
// With a pairing code and a registered project it also drives the operator flow
// (select project → pair → approve plan → prepare next task). No provider runs.
import { chromium } from "playwright"
import { mkdirSync } from "node:fs"
import { join } from "node:path"

const [base = "http://127.0.0.1:5173", out = "e2e-evidence", pairing] = process.argv.slice(2)
mkdirSync(out, { recursive: true })
const results = []
const check = (name, ok, detail = "") => {
  results.push({ name, ok, detail })
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}${detail ? `  (${detail})` : ""}`)
}
const shot = (page, name, fullPage = false) => page.screenshot({ path: join(out, name), fullPage })

/** Hash a strip of the footer canvas so we can tell whether it repainted. */
const canvasSignature = (page) =>
  page.evaluate(() => {
    const c = document.querySelector("footer.hwf-root canvas")
    const ctx = c.getContext("2d")
    let h = 0, inked = 0
    for (const f of [0.78, 0.86, 0.93]) {
      const data = ctx.getImageData(0, Math.floor(c.height * f), c.width, 3).data
      for (let i = 0; i < data.length; i += 4) {
        h = (h * 31 + data[i] + data[i + 1] * 3 + data[i + 2] * 7) >>> 0
        if (data[i] > 150) inked++
      }
    }
    return { h, inked, w: c.width, cssW: c.clientWidth }
  })

const noOverflow = (page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1)

const browser = await chromium.launch()
try {
  // ── Landing, desktop ──────────────────────────────────────────────────────
  const desk = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 })
  const page = await desk.newPage()
  const errors = []
  page.on("pageerror", (e) => errors.push(e.message))
  page.on("console", (m) => m.type() === "error" && errors.push(m.text()))
  await page.goto(base + "/", { waitUntil: "networkidle" })
  check("landing: hero headline", await page.getByRole("heading", { level: 1, name: "Un director para tus agentes de código." }).isVisible())
  check("landing: OSARII and ORCHESTOR visible", (await page.getByText("ORCHESTOR").count()) > 3 && (await page.locator("footer .hwf-brand strong").textContent()) === "OSARII")
  check("landing: no placeholder links", (await page.locator('a[href="#"], a:not([href])').count()) === 0)
  check("landing: no remote images", (await page.locator('img[src^="http"]').count()) === 0)
  const card = page.locator('[data-slot="card"]')
  const cardText = await card.innerText()
  check("card: exactly ORCHESTOR + Claude Code + Codex CLI", ["ORCHESTOR", "Claude Code", "Codex CLI"].every((n) => cardText.includes(n)) && !/Figma|React|Motion|Tailwind|shadcn|Learn more|Seamless/.test(cardText))
  check("card: inference shown as blocked", /ISOLATION_UNAVAILABLE/.test(cardText))

  await page.locator("footer.hwf-root").scrollIntoViewIfNeeded()
  await page.waitForTimeout(600)
  check("footer: wordmark text is osarii", (await page.locator("footer .hwf-sr").textContent()) === "osarii")
  check("footer: canvas aria-hidden", (await page.locator("footer canvas").getAttribute("aria-hidden")) === "true")
  const rest = await canvasSignature(page)
  check("footer: halftone dots drawn", rest.inked > 50, `${rest.inked} ink samples`)
  check("footer: DPR capped at 2", rest.w <= rest.cssW * 2 + 1, `${rest.w}px backing for ${rest.cssW}px`)
  const box = await page.locator("footer.hwf-root").boundingBox()
  await page.mouse.move(box.x + box.width * 0.3, box.y + box.height * 0.75)
  await page.mouse.move(box.x + box.width * 0.45, box.y + box.height * 0.78, { steps: 8 })
  await page.waitForTimeout(120)
  const pushed = await canvasSignature(page)
  check("footer: dots respond to the pointer", pushed.h !== rest.h)
  await shot(page, "footer-pointer-desktop.png")
  await page.mouse.move(box.x + box.width * 0.5, box.y - 200)
  await page.mouse.click(box.x + box.width * 0.62, box.y + box.height * 0.8)
  await page.waitForTimeout(160)
  await shot(page, "footer-click-ring-desktop.png")
  await page.evaluate(() => window.scrollTo(0, 0))
  await page.waitForTimeout(300)
  await shot(page, "landing-desktop.png", true)
  check("landing: no horizontal overflow (1440)", await noOverflow(page))

  // ── Session launch by keyboard ────────────────────────────────────────────
  const cardButton = page.getByRole("button", { name: /Abrir sesión de orquestación: crea o recupera/ })
  await cardButton.focus()
  check("card: button focusable by keyboard", await cardButton.evaluate((el) => el === document.activeElement))
  await page.keyboard.press("Enter")
  await page.waitForURL(/\/sessions\/[0-9a-f-]{36}$/, { timeout: 8000 })
  const sessionId = page.url().split("/").pop()
  check("launch: Enter navigates to /sessions/:id", true, sessionId)
  await page.getByRole("heading", { name: "Chat con ORCHESTOR" }).waitFor()
  check("workspace: permissions granted none", await page.getByText("Permisos concedidos: ninguno").isVisible())
  check("workspace: inference blocked badge", (await page.getByText("ISOLATION_UNAVAILABLE").count()) > 0)
  await shot(page, "workspace-desktop-initial.png", true)

  // Back to the landing and open again: the same session is recovered.
  await page.getByRole("link", { name: /Portada/ }).click()
  await page.waitForURL(base + "/")
  await page.getByRole("button", { name: /Abrir sesión de orquestación: crea o recupera/ }).click()
  await page.waitForURL(/\/sessions\//)
  check("launch: second open recovers the same session", page.url().endsWith(sessionId))
  check("workspace: shows recovered outcome", await page.getByText(/· recuperada/).waitFor({ timeout: 8000 }).then(() => true, () => false))

  // ── Chat: objective is recorded, nothing is simulated ─────────────────────
  const box2 = page.getByLabel("Mensaje para ORCHESTOR")
  // (counted before sending so a recovered session's history does not satisfy the check)
  const before = await page.getByText(/JCVH no está registrado como proyecto en B3/).count()
  await box2.fill("Construye JCVH")
  await box2.press("Enter")
  await page.waitForFunction((n) => [...document.querySelectorAll("li p")].filter((p) => /JCVH no está registrado/.test(p.textContent)).length > n, before, { timeout: 8000 })
  check("chat: objective stored and missing step explained", await page.getByText(/no tiene un Director de planificación autorizado/).last().isVisible())
  await page.getByRole("button", { name: "proveedores", exact: true }).click()
  await page.getByText(/Abrir esta sesión no ejecuta Claude ni Codex\./).last().waitFor({ timeout: 8000 })
  check("chat: provider command answered from state", true)

  // ── Operator flow on a registered disposable project (optional) ───────────
  const projectSelect = page.getByLabel("Proyectos desechables registrados")
  if (pairing && (await projectSelect.count())) {
    const value = await projectSelect.locator("option").last().getAttribute("value")
    await projectSelect.selectOption(value)
    await page.getByRole("group", { name: "Grafo de dependencias del plan" }).waitFor({ timeout: 8000 })
    check("project: DAG rendered from Plan v2", (await page.locator(".react-flow__node").count()) >= 2, `${await page.locator(".react-flow__node").count()} nodes`)
    await page.locator(".react-flow__node button").first().click()
    check("project: task detail with tests shown", await page.getByText("Criterios de aceptación").waitFor({ timeout: 5000 }).then(() => true, () => false))
    check("project: selected task reflected in the URL", new URL(page.url()).searchParams.get("tarea") !== null, new URL(page.url()).search)
    const approveDisabled = await page.getByRole("button", { name: "Aprobar plan" }).isDisabled()
    check("approval: disabled before pairing", approveDisabled)
    await page.getByLabel(/Código de operador/).fill(pairing)
    await page.getByRole("button", { name: "Emparejar" }).click()
    await page.getByText(/Este navegador está emparejado/).waitFor()
    await page.getByLabel(/para aprobar exactamente este plan/).fill("I_APPROVE_ORCHESTOR_PLAN")
    await page.getByRole("button", { name: "Aprobar plan" }).click()
    await page.getByText(/^Aprobado el /).waitFor({ timeout: 8000 })
    check("approval: plan approved with B2 receipt", (await page.getByText("PLAN_APPROVED").count()) > 0)
    await page.getByRole("button", { name: "Preparar siguiente tarea" }).click()
    await page.getByText(/AWAITING_INFERENCE_APPROVAL · .* · provider_invocations 0/).waitFor({ timeout: 10000 })
    check("next: worktree prepared, zero provider invocations", true)
    check("inference: authorization stays disabled", await page.getByRole("button", { name: /Autorizar inferencia: ISOLATION_UNAVAILABLE/ }).first().isDisabled())
    await shot(page, "workspace-desktop-project-flow.png", true)
  } else {
    check("project: empty state explains how to register one", await page.getByText(/No hay proyectos desechables registrados|Esta sesión no tiene proyecto/).first().isVisible())
    await shot(page, "workspace-desktop-empty.png", true)
  }
  check("no page/console errors (desktop)", errors.length === 0, errors.slice(0, 3).join(" | "))

  // ── API unavailable: honest, recoverable error, no navigation ─────────────
  await page.route("**/api/**", (route) => route.abort("connectionrefused"))
  await page.goto(base + "/", { waitUntil: "domcontentloaded" })
  await page.getByRole("button", { name: /Abrir sesión de orquestación: crea o recupera/ }).click()
  await page.getByRole("alert").filter({ hasText: "No se abrió ninguna sesión" }).first().waitFor({ timeout: 10000 })
  check("api down: error shown, still on landing", new URL(page.url()).pathname === "/")
  await page.locator("#sesion").scrollIntoViewIfNeeded()
  await shot(page, "landing-api-down.png")
  await page.unroute("**/api/**")
  // Keep this browser's client cookie: sessions belong to the cookie that opened them.
  const owner = await desk.storageState()
  await desk.close()

  // ── Session privacy: a second browser client cannot see or recover the first ──
  const other = await browser.newContext({ viewport: { width: 1280, height: 800 } })
  const op = await other.newPage()
  await op.goto(base + "/sessions/" + sessionId, { waitUntil: "networkidle" })
  check("privacy: another client gets 'session does not exist'", await op.getByRole("heading", { name: "Esta sesión no existe" }).waitFor({ timeout: 8000 }).then(() => true, () => false))
  check("privacy: another client sees none of the first client's chat", (await op.getByText(/JCVH no está registrado/).count()) === 0)
  const latest = await op.evaluate(() => fetch("/api/overview").then((r) => r.json()).then((o) => o.sessions))
  check("privacy: another client's overview has no latest session", latest.latest_id === null && latest.count === 0, JSON.stringify(latest))
  await op.getByRole("button", { name: "Abrir sesión de orquestación" }).click()
  // The not-found page already sits on /sessions/<first id>: wait for a different id.
  const opened = await op.waitForURL((u) => /^\/sessions\/[0-9a-f-]{36}$/.test(u.pathname) && !u.pathname.endsWith(sessionId), { timeout: 8000 }).then(() => true, () => false)
  check("privacy: another client opens its own, different session", opened && (await op.getByRole("heading", { name: "Chat con ORCHESTOR" }).waitFor({ timeout: 8000 }).then(() => true, () => false)), op.url().split("/").pop())
  await shot(op, "privacy-second-client.png")
  await other.close()

  // ── Reduced motion ────────────────────────────────────────────────────────
  const calm = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce" })
  const cp = await calm.newPage()
  await cp.goto(base + "/", { waitUntil: "networkidle" })
  await cp.locator("footer.hwf-root").scrollIntoViewIfNeeded()
  await cp.waitForTimeout(500)
  const still = await canvasSignature(cp)
  const fb = await cp.locator("footer.hwf-root").boundingBox()
  await cp.mouse.move(fb.x + fb.width * 0.3, fb.y + fb.height * 0.75)
  await cp.mouse.move(fb.x + fb.width * 0.45, fb.y + fb.height * 0.78, { steps: 8 })
  await cp.mouse.click(fb.x + fb.width * 0.5, fb.y + fb.height * 0.8)
  await cp.waitForTimeout(200)
  const after = await canvasSignature(cp)
  check("reduced motion: wordmark drawn and legible", still.inked > 50)
  check("reduced motion: pointer and click do not move dots", still.h === after.h)
  await shot(cp, "footer-reduced-motion.png")
  await calm.close()

  // ── Mobile and tablet ─────────────────────────────────────────────────────
  for (const [label, viewport] of [["mobile-390", { width: 390, height: 844 }], ["tablet-834", { width: 834, height: 1112 }]]) {
    const ctx = await browser.newContext({ viewport, deviceScaleFactor: 3, isMobile: label.startsWith("mobile"), hasTouch: true, storageState: owner })
    const mp = await ctx.newPage()
    await mp.goto(base + "/", { waitUntil: "networkidle" })
    await mp.waitForTimeout(3800)
    check(`landing: no horizontal overflow (${label})`, await noOverflow(mp))
    const sig = await canvasSignature(mp)
    check(`footer: canvas within pixel budget (${label})`, sig.w <= sig.cssW * 2 + 1 && sig.inked > 20, `${sig.w}px backing`)
    await shot(mp, `landing-${label}.png`, true)
    await mp.goto(base + "/sessions/" + sessionId, { waitUntil: "networkidle" })
    await mp.getByRole("heading", { name: "Chat con ORCHESTOR" }).waitFor()
    await mp.waitForTimeout(600)
    check(`workspace: no horizontal overflow (${label})`, await noOverflow(mp))
    await shot(mp, `workspace-${label}.png`, true)
    await ctx.close()
  }

  // Resize: footer re-lays out without errors.
  const rs = await browser.newContext({ viewport: { width: 1200, height: 800 } })
  const rp = await rs.newPage()
  const rErrors = []
  rp.on("pageerror", (e) => rErrors.push(e.message))
  await rp.goto(base + "/", { waitUntil: "networkidle" })
  await rp.locator("footer.hwf-root").scrollIntoViewIfNeeded()
  for (const width of [900, 600, 1600, 1200]) {
    await rp.setViewportSize({ width, height: 800 })
    await rp.waitForTimeout(250)
  }
  const resized = await canvasSignature(rp)
  check("footer: relayout after resizes", resized.cssW === 1200 && resized.inked > 50 && rErrors.length === 0)
  await rs.close()
} finally {
  await browser.close()
}
const failed = results.filter((r) => !r.ok)
console.log(`\n${results.length - failed.length}/${results.length} checks passed`)
process.exitCode = failed.length ? 1 : 0
