import { expect, test } from '@playwright/test';

for (const tema of ['light', 'dark']) {
  test(`requisitos, progreso y edición de fases a 1100×700 en ${tema}`, async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 700 });
    await page.goto(`/tests/design/plan-por-partes.html?tema=${tema}`);
    await page.getByRole('button', { name: 'Revisar requisitos' }).click();
    await page.getByRole('textbox', { name: 'Requisito R1' }).fill('Exportá un ZIP');
    await page.getByText('Ver el fragmento original de R1').click();
    await expect(page.getByText('Texto original 1', { exact: true })).toBeVisible();
    await page.getByText('Contexto (1)').click();
    await page.getByRole('button', { name: 'Convertir F4 en requisito' }).click();
    await expect(page.getByRole('textbox', { name: 'Requisito R4' })).toBeFocused();
    await page.getByRole('button', { name: 'Quitar R3' }).click();
    await page.getByRole('button', { name: 'Cerrar borrador' }).click();
    await page.getByRole('button', { name: 'Abrir borrador' }).click();
    await expect(page.getByRole('textbox', { name: 'Requisito R1' })).toHaveValue('Exportá un ZIP');
    await expect(page.getByText('entre 3 y 8 consultas', { exact: false })).toBeVisible();
    await page.getByRole('button', { name: 'Armar fases' }).click();
    await expect(page.getByText('Detallando la fase 3 de 3', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Cerrar borrador' }).click();
    await page.getByRole('button', { name: 'Abrir borrador' }).click();
    await expect(page.getByText('Detallando la fase 3 de 3', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Terminar consulta simulada' }).click();
    await expect(page.getByText('3 de 3 requisitos asignados')).toBeVisible();
    const fases = page.getByRole('list', { name: 'Fases previstas' });
    await fases.getByRole('button', { name: 'Unir con la siguiente' }).first().click();
    await expect(fases.getByText('Requisitos · R1, R2', { exact: true })).toBeVisible();
    await fases.getByRole('button', { name: 'Partir' }).first().click();
    await expect(fases.getByText('Requisitos · R1, R2', { exact: true })).toHaveCount(2);
    await fases.getByRole('button', { name: 'Quitar fase' }).last().click();
    await expect(page.getByRole('button', { name: 'Retirar R4' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Empezar' })).toBeDisabled();
    await page.getByRole('button', { name: 'Retirar R4' }).click();
    await expect(page.getByText('2 de 2 requisitos asignados')).toBeVisible();
    await expect(page.getByRole('button', { name: 'Empezar' })).toBeEnabled();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(1100);
  });
}
