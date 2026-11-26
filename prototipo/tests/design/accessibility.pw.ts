import { test, expect } from '@playwright/test';
import { prepareAppearance } from './appearanceFixture';

test('global text size grows and shrinks, persists, and remains usable on mobile', async ({ page }, info) => {
  await prepareAppearance(page, 'light');
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  const size = page.getByRole('combobox', { name: 'Tamaño del texto' });
  await expect(size).toHaveValue('100');
  const original = await page.locator('.riel button').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize));
  await size.selectOption('150');
  await expect(page.locator('html')).toHaveCSS('font-size', '24px');
  const enlarged = await page.locator('.riel button').first().evaluate(el => parseFloat(getComputedStyle(el).fontSize));
  expect(enlarged).toBeCloseTo(original * 1.5);
  await expect(page.getByRole('button', { name: 'Aumentar tamaño del texto' })).toBeDisabled();
  await page.reload();
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await expect(size).toHaveValue('150');
  await expect(page.locator('html')).toHaveCSS('font-size', '24px');
  await page.setViewportSize({ width: 390, height: 844 });
  for (const control of [size, page.getByRole('combobox', { name: 'Modo daltónico' }), page.getByRole('switch', { name: 'Reducir movimiento y destellos' })]) {
    await control.scrollIntoViewIfNeeded();
    const bounds = await control.boundingBox();
    expect(bounds!.x).toBeGreaterThanOrEqual(0);
    expect(bounds!.x + bounds!.width).toBeLessThanOrEqual(391);
  }
  for (const button of await page.locator('.riel .accesos button').all()) {
    const label = await button.locator('span').boundingBox();
    const bounds = await button.boundingBox();
    expect(label!.width).toBeLessThanOrEqual(bounds!.width + 1);
  }
  await page.screenshot({ path: info.outputPath('accessibility-mobile-150.png') });
  await size.selectOption('75');
  await expect(page.locator('html')).toHaveCSS('font-size', '12px');
  await expect(page.getByRole('button', { name: 'Reducir tamaño del texto' })).toBeDisabled();
  await page.getByRole('button', { name: 'Aumentar tamaño del texto' }).click();
  await expect(size).toHaveValue('90');
  await page.getByRole('button', { name: 'Reducir tamaño del texto' }).click();
  await expect(size).toHaveValue('75');
  await page.getByRole('button', { name: 'Restablecer accesibilidad' }).click();
  await expect(size).toHaveValue('100');
  await expect(page.locator('html')).toHaveCSS('font-size', '16px');
});

for (const theme of ['light', 'dark'] as const) {
  test(`color alternatives ${theme} retain state labels and shapes`, async ({ page }, info) => {
    await prepareAppearance(page, theme);
    await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
    const colors = page.getByRole('combobox', { name: 'Modo daltónico' });
    const sample = page.getByLabel('Vista previa de accesibilidad');
    for (const mode of ['rojo-verde', 'azul-amarillo', 'sin-color']) {
      await colors.selectOption(mode);
      await expect(page.locator('html')).toHaveAttribute('data-daltonismo', mode);
      await expect(sample.locator('svg')).toHaveCount(5);
      await expect(sample.getByText('Te necesita', { exact: true })).toBeVisible();
      await expect(sample.getByText('Completada', { exact: true })).toBeVisible();
      const values = await sample.locator('li.necesita, li.hecha, li.error').evaluateAll(elements => elements.map(el => getComputedStyle(el).color));
      expect(new Set(values).size).toBe(mode === 'sin-color' ? 1 : 3);
    }
    await colors.selectOption('rojo-verde');
    await page.screenshot({ path: info.outputPath(`accessibility-${theme}.png`) });
    await page.getByRole('button', { name: theme === 'light' ? 'Activar modo oscuro' : 'Activar modo claro' }).click();
    await expect(colors).toHaveValue('rojo-verde');
    await expect(page.locator('html')).toHaveAttribute('data-daltonismo', 'rojo-verde');
    await page.reload();
    await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
    await expect(colors).toHaveValue('rojo-verde');
  });
}

test('low stimulation stops ongoing animations and bypasses animated theme changes', async ({ page }) => {
  await prepareAppearance(page, 'light');
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  const toggle = page.getByRole('switch', { name: 'Reducir movimiento y destellos' });
  const spinner = page.locator('.muestra li.trabajando svg');
  await expect(spinner).not.toHaveCSS('animation-name', 'none');
  await page.evaluate(() => {
    const original = (document as any).startViewTransition.bind(document);
    (window as any).__themeTransitions = 0;
    (document as any).startViewTransition = (...args: any[]) => {
      (window as any).__themeTransitions++;
      return original(...args);
    };
    (window as any).__motionProbe = document.querySelector('.muestra')!.animate([{ opacity: 1 }, { opacity: .8 }], { duration: 100000, iterations: Infinity });
  });
  await toggle.check();
  await expect(page.locator('html')).toHaveAttribute('data-estimulacion', 'reducida');
  await expect(spinner).toHaveCSS('animation-name', 'none');
  expect(await page.evaluate(() => (window as any).__motionProbe.playState)).toBe('idle');
  await page.getByRole('button', { name: 'Activar modo oscuro' }).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  expect(await page.evaluate(() => (window as any).__themeTransitions)).toBe(0);
  await page.reload();
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  await expect(toggle).toBeChecked();
  await expect(spinner).toHaveCSS('animation-name', 'none');
  await toggle.uncheck();
  await expect(page.locator('html')).toHaveAttribute('data-estimulacion', 'normal');
  await expect(spinner).not.toHaveCSS('animation-name', 'none');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(spinner).toHaveCSS('animation-name', 'none');
});

test('corrupt preferences and unavailable local storage preserve usable controls', async ({ page }) => {
  await prepareAppearance(page, 'light');
  await page.evaluate(() => localStorage.setItem('castor-accesibilidad-v1', '{incorrecto'));
  await page.reload();
  await page.getByRole('button', { name: 'Ajustes', exact: true }).click();
  const size = page.getByRole('combobox', { name: 'Tamaño del texto' });
  await expect(size).toHaveValue('100');
  await page.evaluate(() => {
    Storage.prototype.setItem = () => { throw new DOMException('Blocked for test', 'QuotaExceededError'); };
  });
  await size.selectOption('125');
  await expect(page.locator('html')).toHaveCSS('font-size', '20px');
  await expect(page.getByRole('status').filter({ hasText: 'No se pudieron guardar' })).toBeVisible();
});
