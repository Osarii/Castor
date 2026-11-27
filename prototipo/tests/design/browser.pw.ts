import { test, expect } from "@playwright/test";
import { prepareWorkspace } from "./workspaceFixture";
test.beforeEach(async ({ page }) => {
  await page.goto("/tests/design/harness.html");
});
test("visual selection only runs while Design Mode is enabled", async ({
  page,
}) => {
  const preview = page.getByRole("button", {
    name: "Vista estática Lodge: Proyecto de prueba",
  });
  await preview.click({ position: { x: 80, y: 50 } });
  await expect(page.locator("#selection")).toHaveText("Sin selección");
  await page.locator("#toggle").click();
  await preview.click({ position: { x: 80, y: 50 } });
  await expect(page.locator("#selection")).toHaveText("#save");
});
test("drawing, undo, redo and persistence retain the user instruction", async ({
  page,
}) => {
  await page.locator("#open-editor").click();
  const canvas = page.getByRole("application", {
    name: /Lienzo de anotaciones/,
  });
  const box = await canvas.boundingBox();
  if (!box) throw new Error("Canvas missing");
  await page.mouse.move(box.x + 30, box.y + 30);
  await page.mouse.down();
  await page.mouse.move(box.x + 180, box.y + 100);
  await page.mouse.up();
  await page.getByRole("button", { name: "Deshacer", exact: true }).click();
  await page.getByRole("button", { name: "Rehacer", exact: true }).click();
  await page
    .getByPlaceholder("Describe el cambio y su resultado esperado")
    .fill("Organizar en dos columnas");
  await page.getByRole("button", { name: "Guardar captura y trazos" }).click();
  await expect(page.locator("#saved")).toContainText(
    "Organizar en dos columnas",
  );
  const result = JSON.parse(
    (await page.locator("#saved").textContent()) || "{}",
  );
  expect(result.drawings).toHaveLength(1);
  expect(result.drawings[0].tool).toBe("rect");
});
test("failed saves keep drawings and comparison rejects mismatched dimensions", async ({
  page,
}) => {
  await page.locator("#fail").check();
  await page.locator("#open-editor").click();
  await page
    .getByPlaceholder("Describe el cambio y su resultado esperado")
    .fill("Conservar la anotación");
  await page.getByRole("button", { name: "Guardar captura y trazos" }).click();
  await expect(page.getByRole("alert")).toContainText("No se pudo guardar");
  await expect(
    page.getByPlaceholder("Describe el cambio y su resultado esperado"),
  ).toHaveValue("Conservar la anotación");
  await page.getByRole("button", { name: "Cerrar", exact: true }).click();
  await page
    .getByRole("combobox", { name: "Captura anterior" })
    .selectOption("before");
  await page
    .getByRole("combobox", { name: "Captura posterior" })
    .selectOption("after");
  await expect(page.getByRole("alert")).toContainText(
    "distintas URL o dimensiones",
  );
});

test("workspace exposes a focused browser and batches actual keyboard input", async ({
  page,
  browser,
}, testInfo) => {
  await prepareWorkspace(page, browser);
  await page
    .getByRole("combobox", { name: "Proyecto", exact: true })
    .selectOption("fixture");
  await page
    .getByRole("button", { name: "Abrir proyecto", exact: true })
    .click();
  await page.getByRole("button", { name: "Ir", exact: true }).click();
  const preview = page.getByRole("button", { name: "Navegador del proyecto" });
  await expect(preview).toBeVisible();
  await preview.click({ position: { x: 80, y: 80 } });
  await page
    .getByLabel("Escritura en la página")
    .pressSequentially("hola mundo", { delay: 1 });
  await expect
    .poll(async () =>
      page.evaluate(() =>
        ((window as any).__calls as any[])
          .filter((c) => c.action === "input" && c.data.kind === "text")
          .map((c) => c.data.text)
          .join(""),
      ),
    )
    .toBe("hola mundo");
  const requests = await page.evaluate(
    () =>
      ((window as any).__calls as any[]).filter(
        (c) => c.action === "input" && c.data.kind === "text",
      ).length,
  );
  expect(requests).toBeLessThan(11);
  await page.getByRole("button", { name: "Solo navegador" }).click();
  await expect(page.locator(".inspector")).not.toBeVisible();
  await expect(page.locator(".explorer")).not.toBeVisible();
  const frame = await preview.boundingBox();
  const area = await page.locator(".design-workspace main").boundingBox();
  expect(frame!.y + frame!.height).toBeLessThanOrEqual(
    area!.y + area!.height + 1,
  );
  expect(frame!.x + frame!.width).toBeLessThanOrEqual(
    area!.x + area!.width + 1,
  );
  await page.getByRole("button", { name: "Mostrar paneles" }).click();
  await expect(page.locator(".inspector")).toBeVisible();
  await page.locator(".project-setup summary").click();
  await page
    .getByRole("button", { name: "Abrir proyecto", exact: true })
    .click();
  await expect(preview).toBeVisible();
  await page.getByRole("button", { name: "Anotar", exact: true }).click();
  await preview.click({ position: { x: 80, y: 80 } });
  const pollCount = await page.evaluate(() => ((window as any).__calls as any[]).filter(c => c.action === "poll").length);
  // Selection must survive longer than the automatic refresh interval.
  await page.waitForTimeout(1800);
  expect(await page.evaluate(() => ((window as any).__calls as any[]).filter(c => c.action === "poll").length)).toBe(pollCount);
  await page.getByRole("button", { name: "Elementos", exact: true }).click();
  await expect(page.locator(".explorer button.active")).toContainText("#cta");
  const visual = page.getByRole("region", { name: "Estilos visuales" });
  await visual
    .getByRole("textbox", { name: "Tamaño", exact: true })
    .fill("22px");
  await page.getByRole("button", { name: "Inspector", exact: true }).click();
  await page.getByRole("button", { name: "Estilos", exact: true }).click();
  await expect(
    visual.getByRole("textbox", { name: "Tamaño", exact: true }),
  ).toHaveValue("22px");
  await visual
    .getByRole("button", { name: "Guardar cambios visuales" })
    .click();
  await expect(visual.getByRole("status")).toContainText("Anotación guardada");
  await expect(page.locator(".inspector article")).toContainText(
    "font-size: 22px;",
  );
  await page.screenshot({ path: testInfo.outputPath("workspace.png") });
  await page.evaluate(() => {
    const style = document.documentElement.style;
    style.setProperty("--bg", "#141d19");
    style.setProperty("--panel", "#1c2821");
    style.setProperty("--txt", "#e1e9e3");
    style.setProperty("--txt2", "#a0b0a6");
    style.setProperty("--linea", "#34463b");
  });
  await expect(page.locator("body")).toHaveCSS(
    "background-color",
    "rgb(20, 29, 25)",
  );
  await expect(
    page.getByRole("button", { name: "Exportar captura", exact: true }),
  ).toHaveCSS("background-color", "rgb(28, 40, 33)");
  await page.screenshot({ path: testInfo.outputPath("workspace-dark.png") });
  await page.setViewportSize({ width: 800, height: 900 });
  await expect(page.locator(".explorer")).not.toBeVisible();
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  ).toBe(true);
});

test("visual styles save a source-edit instruction and retain invalid drafts", async ({
  page,
}) => {
  await page.locator("#toggle").click();
  await page
    .getByRole("button", { name: "Vista estática Lodge: Proyecto de prueba" })
    .click({ position: { x: 80, y: 50 } });
  const panel = page.getByRole("region", { name: "Estilos visuales" });
  await panel
    .getByRole("textbox", { name: "Tamaño", exact: true })
    .fill("20px");
  await panel
    .getByRole("textbox", { name: "Texto", exact: true })
    .fill("#17493a");
  await panel.getByRole("button", { name: "Guardar cambios visuales" }).click();
  await expect(page.locator("#saved")).toContainText("font-size: 20px;");
  await expect(page.locator("#saved")).toContainText("color: #17493a;");
  await expect(panel.getByRole("status")).toContainText(
    "Pendiente de ejecutar",
  );
  await panel
    .getByRole("textbox", { name: "Tamaño", exact: true })
    .fill("incorrecto");
  await panel.getByRole("button", { name: "Guardar cambios visuales" }).click();
  await expect(panel.getByRole("alert")).toContainText("Valor no válido");
  await expect(
    panel.getByRole("textbox", { name: "Tamaño", exact: true }),
  ).toHaveValue("incorrecto");
  await panel.getByRole("button", { name: "Restablecer", exact: true }).click();
  await expect(
    panel.getByRole("button", { name: "Guardar cambios visuales" }),
  ).toBeDisabled();
});


test("exports saved captures with drawings as a valid PNG", async ({ page }) => {
  const downloadEvent = page.waitForEvent("download");
  await page.getByRole("button", { name: "Exportar captura con trazos" }).first().click();
  const download = await downloadEvent;
  expect(download.suggestedFilename()).toBe("quimera-capture.png");
  const stream = await download.createReadStream();
  if (!stream) throw new Error("Missing exported PNG");
  const chunks = [];
  for await (const chunk of stream) chunks.push(chunk);
  const png = Buffer.concat(chunks);
  expect(png.subarray(0, 8)).toEqual(Buffer.from([137,80,78,71,13,10,26,10]));
  expect(png.readUInt32BE(16)).toBe(700);
  expect(png.readUInt32BE(20)).toBe(400);
});


test("projects collapse and retain bottom navigation", async ({ page }, testInfo) => {
  await page.goto("/tests/design/shell.html");
  await page.getByRole("button", { name: "Minimizar proyectos" }).click();
  await expect(page.getByRole("button", { name: "Expandir proyectos" })).toHaveAttribute("aria-expanded", "false");
  await expect(page.locator(".arbol")).toBeHidden();
  const shell = await page.locator(".riel").boundingBox();
  const navigation = await page.locator(".menu-footer").boundingBox();
  expect(shell?.width).toBe(52);
  await page.getByRole("button", { name: "Maximizar Área de trabajo", exact: true }).click();
  expect((await page.locator("main").boundingBox())!.width).toBeGreaterThan(1000);
  expect(navigation!.y).toBeGreaterThan(shell!.height / 2);
  await page.screenshot({ path: testInfo.outputPath("projects-collapsed.png") });
  await page.getByRole("button", { name: "Expandir proyectos" }).click();
  await expect(page.locator(".arbol")).toBeVisible();
  await page.getByRole("button", { name: "Minimizar proyectos" }).press("Enter");
  await expect(page.locator(".arbol")).toBeHidden();
  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole("button", { name: "Expandir proyectos" }).click();
  await expect(page.getByRole("button", { name: "Minimizar proyectos" })).toHaveAttribute("aria-expanded", "true");
  await expect(page.locator(".arbol")).toBeVisible();
  await expect.poll(async () => (await page.locator(".arbol").boundingBox())?.x).toBeGreaterThanOrEqual(0);
  await page.screenshot({ path: testInfo.outputPath("projects-mobile.png") });
  await page.getByRole("button", { name: "Minimizar proyectos" }).click();
  await expect(page.locator(".arbol")).toBeHidden();
});

test("desktop exports report native failures and allow retry", async ({ page }) => {
  await page.evaluate(() => {
    (globalThis as any).isTauri = true;
    (globalThis as any).__exports = [];
    (globalThis as any).__TAURI_INTERNALS__ = {
      invoke: async (command: string, args: any) => {
        (globalThis as any).__exports.push({ command, args });
        if ((globalThis as any).__exports.length === 1) throw new Error("Descargas no disponible");
        return "C:\\Users\\FDE\\Downloads\\quimera-capture-test.png";
      },
    };
  });
  const exportButton = page.getByRole("button", { name: "Exportar captura con trazos" }).first();
  await exportButton.click();
  await expect(page.getByRole("alert")).toContainText("Descargas no disponible");
  await exportButton.click();
  await expect(page.getByRole("status").filter({ hasText: "Captura guardada" })).toContainText("Downloads\\quimera-capture-test.png");
  await expect(page.getByRole("alert")).toHaveCount(0);
  const calls = await page.evaluate(() => (globalThis as any).__exports);
  expect(calls).toHaveLength(2);
  expect(calls[1].command).toBe("export_design_capture");
  expect(Buffer.from(calls[1].args.png, "base64").subarray(0, 8)).toEqual(Buffer.from([137,80,78,71,13,10,26,10]));
});

test("browser home and Brave controls preserve project navigation and real status contract", async ({ page, browser }, testInfo) => {
  await prepareWorkspace(page, browser);
  const home = page.getByRole("region", { name: "Inicio del navegador" });
  await expect(home).toBeVisible();
  await expect(home.getByText("Abre el proyecto para ver la página", { exact: true })).toBeVisible();
  await page.getByRole("combobox", { name: "Proyecto", exact: true }).selectOption("fixture");
  await page.getByRole("button", { name: "Abrir proyecto", exact: true }).click();
  await expect(home.getByText("0", { exact: true })).toHaveCount(3);
  await page.screenshot({ path: testInfo.outputPath("brave-home.png") });
  await page.getByLabel("Protecciones del navegador", { exact: true }).click();
  const shields = page.getByRole("region", { name: "Panel de protecciones" });
  await expect(shields.getByRole("switch")).toHaveAttribute("aria-checked", "true");
  await page.evaluate(() => (window as any).__failPrivacy = true);
  await shields.getByRole("switch").click();
  await expect(shields.getByRole("alert")).toContainText("No se pudo actualizar la protección");
  await expect(shields.getByRole("switch")).toHaveAttribute("aria-checked", "true");
  await shields.getByRole("switch").click();
  await expect(shields.getByRole("switch")).toHaveAttribute("aria-checked", "false");
  await expect(shields.getByText(/El acceso sigue limitado/)).toBeVisible();
  await shields.getByText("Filtros adicionales", { exact: true }).click();
  await shields.getByRole("textbox", { name: "Reglas de red Adblock" }).fill("/publicidad.js$script");
  await shields.getByRole("button", { name: "Guardar filtros" }).click();
  await expect(shields.getByRole("status")).toContainText("Protecciones actualizadas");
  await expect.poll(() => page.evaluate(() => (window as any).__calls.filter((c: any) => c.action === "protection_rules").at(-1)?.data.rules)).toBe("/publicidad.js$script");
  await page.screenshot({ path: testInfo.outputPath("brave-protections.png") });
  await page.keyboard.press("Escape");
  await expect(shields).not.toBeVisible();
  await home.getByRole("button", { name: "Abrir dirección local", exact: true }).click();
  await expect(page.getByRole("button", { name: "Navegador del proyecto" })).toBeVisible();
  await page.getByRole("button", { name: "Inicio del navegador", exact: true }).click();
  await expect(home).toBeVisible();
  await expect(home.getByRole("navigation", { name: "Visitados en esta sesión" })).toBeVisible();
  await home.getByRole("button", { name: /Continuar en el proyecto/ }).click();
  await expect(page.getByRole("button", { name: "Navegador del proyecto" })).toBeVisible();
  await page.getByRole("button", { name: "Inicio del navegador", exact: true }).click();
  await page.setViewportSize({ width: 800, height: 1000 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});
