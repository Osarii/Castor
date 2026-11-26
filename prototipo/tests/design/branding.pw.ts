import { test, expect } from '@playwright/test';
import { prepareAppearance } from './appearanceFixture';

for (const theme of ['light', 'dark'] as const) {
  test(`Quimera ${theme}: desktop brand and installable mobile identity`, async ({ page }, info) => {
    await prepareAppearance(page, theme);
    const brand = page.getByRole('link', { name: 'Quimera', exact: true });
    await expect(brand).toBeVisible();
    await expect(brand.locator('.nombre-marca')).toHaveText('Quimera');
    await expect(brand.locator('img')).toHaveJSProperty('complete', true);
    expect(await brand.locator('img').evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
    await page.evaluate(() => document.fonts.ready);
    await expect(brand.locator('.nombre-marca')).toHaveCSS('font-family', /Nunito Variable/);
    await page.screenshot({ path: info.outputPath(`quimera-desktop-${theme}.png`) });

    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/movil.html');
    await expect(page).toHaveTitle('Quimera · Móvil');
    await expect(page.locator('.top-marca .nombre-marca')).toHaveText('Quimera');
    await expect(page.locator('.top-logo img')).toHaveJSProperty('complete', true);
    expect(await page.locator('.top-logo img').evaluate((img: HTMLImageElement) => img.naturalWidth)).toBeGreaterThan(0);
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    const manifestUrl = await page.locator('link[rel="manifest"]').getAttribute('href');
    const response = await page.request.get(new URL(manifestUrl!, page.url()).href);
    expect(response.ok()).toBe(true);
    const manifest = await response.json();
    expect(manifest.name).toBe('Quimera');
    expect(manifest.short_name).toBe('Quimera');
    for (const icon of manifest.icons) {
      const size = await page.evaluate(async (src: string) => {
        const img = new Image(); img.src = src; await img.decode();
        return `${img.naturalWidth}x${img.naturalHeight}`;
      }, icon.src);
      expect(size).toBe(icon.sizes);
    }
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: info.outputPath(`quimera-mobile-${theme}.png`) });
  });
}
