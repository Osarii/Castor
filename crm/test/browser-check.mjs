import { chromium } from "../../orchestor/desktop/ui/node_modules/playwright/index.mjs";
import { createCrm } from "../server.mjs";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { randomBytes } from "node:crypto";
import assert from "node:assert/strict";
const token = randomBytes(32).toString("hex");
const dataDir = mkdtempSync(join(tmpdir(), "castor-crm-browser-"));
const crm = createCrm({
  dataFile: join(dataDir, "reports.json"),
  adminToken: token,
  origin: "http://127.0.0.1:4331",
});
await new Promise((r) => crm.server.listen(4331, "127.0.0.1", r));
let browser;
try {
  browser = await chromium.launch({
    executablePath: process.env.CRM_CHROMIUM || "/usr/bin/chromium",
    headless: true,
    args: ["--no-sandbox"],
  });
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("http://127.0.0.1:4331/");
  await page
    .getByLabel("Ponle un título")
    .fill("Error al guardar <script>alert(1)</script>");
  await page
    .getByLabel("Cuéntanos qué pasó")
    .fill("El programa no guarda el proyecto.");
  await page
    .getByLabel("¿Cómo podemos reproducirlo?")
    .fill("Abrir proyecto y guardar");
  await page.getByRole("button", { name: "Enviar a Castor" }).click();
  await page
    .getByRole("heading", { name: "Gracias por contárnoslo." })
    .waitFor();
  assert.match(
    await page.locator("#reference").inputValue(),
    /^[a-f0-9-]{36}$/,
  );
  await page.goto("http://127.0.0.1:4331/admin");
  await page.getByLabel("Clave de gestión").fill(token);
  await page.getByRole("button", { name: "Abrir bandeja" }).click();
  await page.locator(".report-row").waitFor();
  await page.locator(".report-row").click();
  await page
    .getByLabel("Estado", { exact: true })
    .last()
    .selectOption("en_revision");
  await page.getByLabel("Prioridad", { exact: true }).selectOption("alta");
  await page.getByLabel("Notas internas").fill("Reproducido por soporte");
  await page.getByRole("button", { name: "Guardar seguimiento" }).click();
  await page.getByText("Seguimiento guardado.").waitFor();
  await page.getByRole("button", { name: "Actualizar", exact: true }).click();
  await page.locator(".report-row").waitFor();
  await page.locator(".report-row").click();
  assert.equal(
    await page.getByLabel("Notas internas").inputValue(),
    "Reproducido por soporte",
  );
  assert.equal(
    await page.getByLabel("Prioridad", { exact: true }).inputValue(),
    "alta",
  );
  await page.screenshot({ path: "/tmp/castor-crm-admin.png", fullPage: true });
  await page.getByRole("button", { name: "Salir de gestión" }).click();
  assert.equal(await page.locator("#report-list").textContent(), "");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("http://127.0.0.1:4331/");
  await page.getByText("Una idea", { exact: true }).click();
  assert.equal(await page.locator("#bug-fields").isVisible(), false);
  assert.equal(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
    true,
  );
  await page.screenshot({ path: "/tmp/castor-crm-mobile.png", fullPage: true });
  assert.deepEqual(errors, []);
  console.log(
    "PASS: submit, confirmation, admin auth, triage persistence, literal HTML text, logout, mobile layout, conditional fields; no browser JS errors.",
  );
} finally {
  await browser?.close();
  await crm.close();
  rmSync(dataDir, { recursive: true, force: true });
}
