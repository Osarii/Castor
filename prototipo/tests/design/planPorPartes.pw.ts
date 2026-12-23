import { expect, test } from '@playwright/test';

for (const tema of ['light', 'dark']) {
  test(`plan de un pedido largo a 1100×700 en ${tema}`, async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 700 });
    await page.goto(`/tests/design/plan-por-partes.html?tema=${tema}`);
    await expect(page.getByText('dos como máximo', { exact: false })).toBeVisible();
    await page.getByRole('button', { name: 'Armar el plan' }).click();
    await expect(page.getByText('Completando 3 puntos olvidados', { exact: false })).toBeVisible();
    await page.getByRole('button', { name: 'Cerrar borrador' }).click();
    await page.getByRole('button', { name: 'Abrir borrador' }).click();
    await expect(page.getByText('Completando 3 puntos olvidados', { exact: false })).toBeVisible();
    await page.getByRole('button', { name: 'Terminar consulta simulada' }).click();
    await expect(page.getByText('3 de 5 puntos del pedido cubiertos')).toBeVisible();
    await expect(page.getByLabel('Consultas')).toHaveText('1');
    const empezar = page.getByRole('button', { name: 'Empezar' });
    await expect(empezar).toBeDisabled();

    await page.getByLabel('Fase para F4').selectOption('fase-1');
    await page.getByRole('button', { name: 'Asignar F4 a la fase elegida' }).click();
    await expect(page.getByLabel('Fase para F5')).toBeFocused();
    await page.getByRole('button', { name: 'Retirar F5' }).click();
    await expect(page.getByText('4 de 4 puntos del pedido cubiertos')).toBeFocused();
    await page.getByRole('button', { name: 'Cerrar borrador' }).click();
    await page.getByRole('button', { name: 'Abrir borrador' }).click();
    await expect(page.getByText('4 de 4 puntos del pedido cubiertos')).toBeVisible();

    const fases = page.getByRole('list', { name: 'Fases previstas' });
    await fases.getByRole('button', { name: 'Unir con la siguiente' }).first().click();
    await expect(fases.getByText('Cubre 3 puntos del pedido')).toBeVisible();
    await fases.getByRole('button', { name: 'Partir' }).first().click();
    await fases.getByRole('button', { name: 'Quitar fase' }).last().click();
    await page.getByRole('button', { name: 'Retirar F3' }).click();
    await page.getByRole('textbox', { name: '¿Qué moneda usa el taller?' }).fill('Colones');
    await empezar.click();
    await expect(page.getByLabel('Creado')).toContainText('"retirados":["F5","F3"]');
    await expect(page.getByLabel('Creado')).toContainText('Usa este dato de la persona: Colones');
    await expect(page.getByLabel('Consultas')).toHaveText('1');
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1100);
  });
}
