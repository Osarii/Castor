import { test, expect } from '@playwright/test';

import { prepareAppearance as prepare } from './appearanceFixture';

test('login and client portal inherit both themes without changing authentication', async ({ page }, info) => {
  await prepare(page, 'light');
  for (const screen of ['login', 'portal']) {
    await page.goto(`/tests/design/appearance.html?screen=${screen}`);
    if (screen === 'login') {
      await expect(page.getByRole('textbox', { name: 'Correo', exact: true })).toBeVisible();
      await page.getByRole('button', { name: 'Mostrar contraseña' }).click();
      await expect(page.locator('#clave-esc')).toHaveAttribute('type', 'text');
    } else await expect(page.locator('.portal-escucha')).toBeVisible();
    await page.screenshot({ path: info.outputPath(`${screen}-light.png`) });
    await page.getByRole('button', { name: 'Cambiar tema de entrada' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
    if (screen === 'portal') {
      const foreground = await page.evaluate(() => {
        const probe = document.createElement('span'); probe.style.color = 'var(--txt)'; document.body.append(probe);
        const color = getComputedStyle(probe).color; probe.remove(); return color;
      });
      await expect(page.locator('.marca-titulo')).toHaveCSS('color', foreground);
    }
    await page.screenshot({ path: info.outputPath(`${screen}-dark.png`) });
  }
});


test('la barra plegada y las preferencias de apariencia se conservan', async ({ page }) => {
  await page.goto('/tests/design/appearance.html');
  await expect(page.getByRole('heading', { name: 'Hoy', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Plegar barra lateral' }).click();
  await expect(page.locator('.barra-lateral-app')).toHaveCSS('width', '52px');
  await page.evaluate(() => {
    localStorage.setItem('castor-tema', 'light');
    localStorage.setItem('castor-accesibilidad-v1', JSON.stringify({ texto: 125, colores: 'rojo-verde', reducirMovimiento: true }));
  });
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(page.getByRole('button', { name: 'Expandir barra lateral' })).toBeVisible();
  await expect(page.locator('html')).toHaveCSS('font-size', '20px');
  await expect(page.locator('html')).toHaveAttribute('data-daltonismo', 'rojo-verde');
  await expect(page.locator('html')).toHaveAttribute('data-estimulacion', 'reducida');
});
