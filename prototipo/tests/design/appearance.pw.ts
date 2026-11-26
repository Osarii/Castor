import { test, expect } from '@playwright/test';

import { prepareAppearance as prepare } from './appearanceFixture';

for (const theme of ['light', 'dark'] as const) {
  test(`system appearance ${theme}: task filters, navigation and theme`, async ({ page }, info) => {
    const errors: string[] = [];
    page.on('pageerror', error => errors.push(error.stack ?? error.message));
    await prepare(page, theme);
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    await expect(page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option')).toHaveCount(4);
    await page.screenshot({ path: info.outputPath(`work-${theme}.png`) });
    await page.getByRole('textbox', { name: 'Buscar tareas' }).fill('portada');
    await expect(page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option')).toHaveCount(1);
    await page.getByRole('textbox', { name: 'Buscar tareas' }).fill('no-existe');
    await expect(page.getByText('No hay coincidencias', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Limpiar filtros' }).click();
    await expect(page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option')).toHaveCount(4);
    await page.getByRole('combobox', { name: 'Filtrar tareas por estado' }).selectOption('trabajando');
    await expect(page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option')).toHaveCount(1);
    await expect(page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option')).toContainText('Preparar el área');
    await page.getByRole('combobox', { name: 'Filtrar tareas por estado' }).selectOption('todas');
    await page.getByRole('listbox', { name: 'Tareas por estado' }).getByRole('option').filter({ hasText: 'Validar la nueva portada' }).click();
    await expect(page.getByRole('navigation', { name: 'Vistas de la tarea' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Continuar y enviar mensaje al agente', exact: true })).toBeDisabled();
    await page.screenshot({ path: info.outputPath(`chat-${theme}.png`) });
    await page.getByRole('button', { name: 'Diseño', exact: true }).click();
    await expect(page.locator('.design-workspace')).toBeVisible();
    await page.screenshot({ path: info.outputPath(`design-${theme}.png`) });
    for (const [label, heading] of [['Reuniones', 'Reuniones'], ['Biblioteca', 'Biblioteca'], ['Ajustes', 'Ajustes']] as const) {
      await page.getByRole('button', { name: label, exact: true }).click();
      await expect(page.getByRole('heading', { name: heading, exact: true })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
      await page.screenshot({ path: info.outputPath(`${heading}-${theme}.png`) });
    }
    await page.getByRole('button', { name: 'Reportes', exact: true }).click();
    await expect(page.locator('.escucha-modulo')).toBeVisible();
    await page.screenshot({ path: info.outputPath(`reports-${theme}.png`) });
    await page.getByRole('button', { name: theme === 'light' ? 'Activar modo oscuro' : 'Activar modo claro' }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme === 'light' ? 'dark' : 'light');
    expect(errors).toEqual([]);
    expect(await page.evaluate(() => (window as any).__appearanceCalls.some((c: any) => /iniciar_mision|continuar/.test(c.command + JSON.stringify(c.args))))).toBe(false);
  });
}

test('sidebar compact mode persists; mobile keeps navigation and project access', async ({ page }, info) => {
  await prepare(page, 'light');
  await page.getByRole('button', { name: 'Plegar menú', exact: true }).click();
  await expect(page.locator('.riel')).toHaveCSS('width', '52px');
  await page.reload();
  await expect(page.getByRole('button', { name: 'Expandir menú', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Expandir menú', exact: true }).click();
  await expect(page.locator('.riel')).toHaveCSS('width', '166px');
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.getByRole('button', { name: 'Reportes', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Expandir proyectos', exact: true }).click();
  await expect(page.getByRole('complementary', { name: 'Proyectos y tareas' })).toBeVisible();
  await page.getByRole('button', { name: 'Minimizar proyectos', exact: true }).click();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.screenshot({ path: info.outputPath('work-mobile.png') });
});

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

test('workspace defaults to the dark dock and preserves saved appearance preferences', async ({ page }, info) => {
  await page.goto('/tests/design/appearance.html');
  await expect(page.getByRole('heading', { name: 'Trabajo', exact: true })).toBeVisible();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.locator('.riel')).toHaveCSS('width', '52px');
  await page.screenshot({ path: info.outputPath('workspace-dark-dock.png') });
  await page.evaluate(() => {
    localStorage.setItem('castor-tema', 'light');
    localStorage.setItem('castor-menu-compacto', '0');
    localStorage.setItem('castor-accesibilidad-v1', JSON.stringify({ texto: 125, colores: 'rojo-verde', reducirMovimiento: true }));
  });
  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await expect(page.locator('.riel')).toHaveCSS('width', '166px');
  await expect(page.locator('html')).toHaveCSS('font-size', '20px');
  await expect(page.locator('html')).toHaveAttribute('data-daltonismo', 'rojo-verde');
  await expect(page.locator('html')).toHaveAttribute('data-estimulacion', 'reducida');
});
