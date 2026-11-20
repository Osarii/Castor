import { test, expect } from "@playwright/test";
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { randomBytes } from "node:crypto";
let server, dir;
const password = randomBytes(24).toString("hex");
test.beforeAll(async () => {
  dir = mkdtempSync(join(tmpdir(), "castor-crm-ui-"));
  server = spawn(resolve("../target/debug/castor-crm"), [], {
    env: {
      ...process.env,
      CRM_PORT: "4336",
      CRM_ORIGIN: "http://127.0.0.1:4336",
      CRM_DATA_FILE: join(dir, "reports.json"),
      CRM_BOOTSTRAP_USER: "owner",
      CRM_BOOTSTRAP_PASSWORD: password,
      CRM_UI_DIR: resolve("dist"),
    },
    stdio: ["ignore", "ignore", "pipe"],
  });
  for (let n = 0; n < 100; n++) {
    try {
      if ((await fetch("http://127.0.0.1:4336/health")).ok) return;
    } catch {}
    await new Promise((r) => setTimeout(r, 100));
  }
  throw Error("El CRM Rust no arrancó");
});
test.afterAll(async () => {
  if (server && server.exitCode === null) {
    server.kill("SIGINT");
    await new Promise((r) => server.once("exit", r));
  }
  rmSync(dir, { recursive: true, force: true });
});
test("report, reviewed log, private tracking, triage, mission, roles and mobile", async ({
  page,
  browser,
}) => {
  const errors = [];
  page.on("pageerror", (e) => {
    errors.push(e.message);
    console.log("Browser error:", e.message);
  });
  await page.goto("/");
  await page.getByLabel("Título", { exact: true }).fill("El proyecto no abre");
  await page
    .getByLabel("Descripción", { exact: true })
    .fill("Al abrir se cierra la ventana");
  await page.getByLabel("Pasos para reproducir").fill("Abrir proyecto");
  await page
    .getByLabel("Resultado esperado")
    .fill("La ventana permanece abierta");
  await page.getByLabel("Capturas o registros").setInputFiles({
    name: "error.log",
    mimeType: "text/plain",
    buffer: Buffer.from("ERROR: window closed"),
  });
  await expect(
    page.getByText("ERROR: window closed", { exact: true }),
  ).toBeVisible();
  await page.getByLabel("Revisé estos archivos").check();
  await page
    .getByRole("button", { name: "Enviar reporte", exact: true })
    .click();
  await expect(
    page.getByRole("heading", { name: "Recibimos tu reporte" }),
  ).toBeVisible();
  const values = await page.locator("dd").allTextContents();
  const [id, token] = values;
  await page.getByRole("button", { name: "Consultar seguimiento" }).click();
  await page.getByRole("button", { name: "Consultar estado" }).click();
  await expect(
    page.getByRole("heading", { name: "El proyecto no abre" }),
  ).toBeVisible();
  await page.goto("/admin");
  await page.getByLabel("Usuario", { exact: true }).fill("owner");
  await page.getByLabel("Contraseña", { exact: true }).fill(password);
  await page.getByRole("button", { name: "Entrar", exact: true }).click();
  await page
    .getByRole("button", {
      name: /NuevoEl proyecto no abre|El proyecto no abre/,
    })
    .click();
  await expect(
    page.getByRole("heading", { name: "El proyecto no abre" }),
  ).toBeVisible();
  await page
    .getByRole("combobox", { name: /^Estado/ })
    .last()
    .selectOption("resuelto");
  await page.getByLabel("Notas internas").fill("Verificado por el equipo");
  await expect(
    page.getByText("Cambios sin guardar", { exact: true }),
  ).toBeVisible();
  page.once("dialog", (d) => d.dismiss());
  await page.getByRole("button", { name: /El proyecto no abre/ }).click();
  await expect(page.getByLabel("Notas internas")).toHaveValue(
    "Verificado por el equipo",
  );
  await page.getByRole("button", { name: "Guardar seguimiento" }).click();
  await expect(page.getByRole("status")).toContainText([
    "Seguimiento guardado.",
    "1 reportes",
  ]);
  await page.getByText("Preparar misión en Fiber", { exact: true }).click();
  await page
    .getByRole("button", { name: "Guardar propuesta", exact: true })
    .click();
  await expect(
    page.getByRole("button", { name: "Exportar para Fiber" }),
  ).toBeVisible();
  await page
    .getByLabel("Objetivo", { exact: true })
    .fill("Propuesta revisada que debe conservarse");
  await page
    .getByRole("button", { name: "Guardar propuesta", exact: true })
    .click();
  await page.getByRole("button", { name: /El proyecto no abre/ }).click();
  if (!(await page.getByLabel("Objetivo", { exact: true }).isVisible()))
    await page.getByText("Preparar misión en Fiber", { exact: true }).click();
  await expect(page.getByLabel("Objetivo", { exact: true })).toHaveValue(
    "Propuesta revisada que debe conservarse",
  );
  await page
    .getByLabel("Buscar en todos los reportes")
    .fill("sin-coincidencia");
  await page.getByRole("button", { name: "Buscar", exact: true }).click();
  await expect(
    page.getByRole("heading", { name: "Sin coincidencias" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Limpiar filtros" }).click();
  await expect(
    page.getByRole("button", { name: /El proyecto no abre/ }),
  ).toBeVisible();

  await page.getByRole("button", { name: "Equipo", exact: true }).click();
  await page.getByLabel("Usuario nuevo").fill("reader");
  await page.getByLabel("Contraseña inicial").fill(password);
  await page.getByRole("combobox", { name: /^Rol/ }).selectOption("viewer");
  await page.getByRole("button", { name: "Crear cuenta" }).click();
  await expect(page.getByText("Cuenta creada.", { exact: true })).toBeVisible();
  const context = await browser.newContext();
  const reader = await context.newPage();
  await reader.goto("http://127.0.0.1:4336/admin");
  await reader.getByLabel("Usuario", { exact: true }).fill("reader");
  await reader.getByLabel("Contraseña", { exact: true }).fill(password);
  await reader.getByRole("button", { name: "Entrar", exact: true }).click();
  await reader.getByRole("button", { name: /El proyecto no abre/ }).click();
  await expect(
    reader.getByRole("button", { name: "Guardar seguimiento" }),
  ).toBeDisabled();
  await expect(
    reader.getByText("Preparar misión en Fiber", { exact: true }),
  ).toHaveCount(0);
  await context.close();
  await page.goto("/seguimiento");
  await page.getByLabel("Usar un comprobante guardado").setInputFiles({
    name: "comprobante.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ id, tracking_token: token })),
  });
  await expect(page.getByLabel("Referencia", { exact: true })).toHaveValue(id);
  await expect(page.getByLabel("Clave privada", { exact: true })).toHaveValue(
    token,
  );
  await page.getByRole("button", { name: "Consultar estado" }).click();
  await expect(page.locator(".badge")).toHaveText("Resuelto");
  await expect(
    page.getByText("Verificado por el equipo", { exact: true }),
  ).toHaveCount(0);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.screenshot({
    path: "/tmp/castor-crm-rust-mobile.png",
    fullPage: true,
  });
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  ).toBe(true);
  expect(errors).toEqual([]);
});
