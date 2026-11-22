import { test, expect } from "@playwright/test";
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
