import { test, expect } from '@playwright/test';

test('Portada resume, expande una fase, recorre por teclado y abre Evidencia', async ({ page }) => {
  const errores: string[] = [];
  page.on('pageerror', e => errores.push(e.message));
  await page.goto('/tests/design/portada.html');
  const tarea = page.locator('.t');
  await tarea.click();
  const fases = page.getByRole('list', { name: 'Fases de la tarea' });
  await expect(fases).toBeVisible();
  await expect(fases.getByRole('listitem')).toHaveCount(3);
  await expect(page.getByText('Hay información adicional sobre esta fase.', { exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Ver más', exact: true })).toHaveCount(0);
  await expect(page.locator('.barras')).toHaveCount(0);
  const filas = fases.locator('.resumen-fase');
  await filas.nth(0).click();
  await expect(filas.nth(0)).toHaveAttribute('aria-expanded', 'true');
  await filas.nth(1).click();
  await expect(filas.nth(0)).toHaveAttribute('aria-expanded', 'false');
  await expect(filas.nth(1)).toHaveAttribute('aria-expanded', 'true');
  await filas.nth(1).press('ArrowDown');
  await expect(filas.nth(2)).toBeFocused();
  await filas.nth(2).press('Enter');
  await expect(filas.nth(2)).toHaveAttribute('aria-expanded', 'true');
  await page.getByRole('button', { name: 'Ver evidencia', exact: true }).click();
  await expect(page.getByRole('tab', { name: 'Evidencia', exact: true })).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('[data-fase-id="fase-2"]')).toHaveAttribute('aria-current', 'true');
  expect(errores).toEqual([]);
});

test('el acordeón se invierte sin perder controles y Espacio abre la fase elegida', async ({ page }) => {
  await page.goto('/tests/design/portada.html');
  const tarea = page.locator('.t');
  await tarea.click();
  await tarea.click();
  await tarea.click();
  await expect(tarea).toHaveAttribute('aria-expanded', 'true');
  const fase = page.locator('.resumen-fase').nth(1);
  await fase.focus();
  await fase.press('Space');
  await expect(page.locator('[data-fase-id="fase-1"]')).toHaveAttribute('aria-current', 'true');
});

test('Reducir movimiento deja la lista quieta y mantiene el foco', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/tests/design/portada.html');
  await page.locator('.t').click();
  await expect(page.locator('.resumen-fase')).toHaveCount(3);
  expect(await page.locator('.fila').evaluate(n => n.getAnimations({ subtree: true }).length)).toBe(0);
  await page.locator('.resumen-fase').first().press('ArrowDown');
  await expect(page.locator('.resumen-fase').nth(1)).toBeFocused();
});
