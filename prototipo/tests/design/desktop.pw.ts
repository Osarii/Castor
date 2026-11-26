import { test, expect } from '@playwright/test';
import { prepareAppearance } from './appearanceFixture';

for (const theme of ['light', 'dark'] as const) {
  test(`desktop ${theme}: move, resize, manage actual panels and keep navigation`, async ({ page }, info) => {
    const errors: string[] = [];
    page.on('pageerror', error => errors.push(error.message));
    await prepareAppearance(page, theme);
    const main = page.getByRole('region', { name: 'Ventana Área de trabajo', exact: true });
    const header = main.getByRole('button', { name: 'Mover ventana Área de trabajo' });
    await expect(main).toBeVisible();
    const before = (await main.boundingBox())!;
    const handle = (await header.boundingBox())!;
    await page.mouse.move(handle.x + 60, handle.y + 12);
    await page.mouse.down(); await page.mouse.move(handle.x + 84, handle.y + 36); await page.mouse.up();
    await expect.poll(async () => (await main.boundingBox())!.x).toBeGreaterThan(before.x + 10);
    await expect.poll(async () => (await main.boundingBox())!.y).toBeGreaterThan(before.y + 10);
    await main.getByRole('button', { name: 'Maximizar Área de trabajo', exact: true }).click();
    await expect(main).toHaveClass(/maximizada/);
    await main.getByRole('button', { name: 'Restaurar tamaño de Área de trabajo' }).click();
    const width = (await main.boundingBox())!.width;
    await main.getByRole('button', { name: 'Cambiar tamaño de Área de trabajo' }).focus();
    await page.keyboard.press('ArrowLeft');
    await expect.poll(async () => (await main.boundingBox())!.width).toBeLessThan(width);

    const add = async (name: string) => {
      await page.getByRole('button', { name: 'Añadir panel', exact: true }).click();
      await page.getByRole('menuitem', { name, exact: true }).click();
    };
    await add('Configuración');
    const settings = page.getByRole('region', { name: 'Ventana Configuración', exact: true });
    await expect(settings.getByRole('heading', { name: 'Ajustes', exact: true })).toBeVisible();
    const size = settings.getByRole('combobox', { name: 'Tamaño del texto' });
    await size.selectOption('125');
    await settings.getByRole('button', { name: 'Minimizar Configuración' }).click();
    await expect(settings).toBeHidden();
    await page.getByRole('button', { name: 'Mostrar Configuración', exact: true }).click();
    await expect(settings).toBeVisible(); await expect(size).toHaveValue('125');
    await size.selectOption('100');
    await settings.getByRole('button', { name: 'Cerrar Configuración' }).click();
    await expect(settings).toHaveCount(0);
    await add('Biblioteca'); await add('Reuniones');
    await expect(page.getByRole('region', { name: 'Ventana Biblioteca', exact: true })).toBeVisible();
    await expect(page.getByRole('region', { name: 'Ventana Reuniones', exact: true })).toBeVisible();
    await page.screenshot({ path: info.outputPath(`desktop-panels-${theme}.png`) });
    await page.getByRole('button', { name: 'Mostrar escritorio', exact: true }).click();
    await expect(main).toBeHidden();
    await page.getByRole('button', { name: 'Mostrar área de trabajo', exact: true }).click();
    await expect(main).toBeVisible();
    await page.getByRole('button', { name: 'Biblioteca', exact: true }).click();
    await expect(page.getByRole('region', { name: 'Ventana Biblioteca', exact: true })).toHaveCount(0);
    await expect(main.getByRole('heading', { name: 'Biblioteca', exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Organizar ventanas' }).click();
    await expect.poll(async () => (await main.boundingBox())!.x).toBeCloseTo(before.x, 0);
    await page.setViewportSize({ width: 390, height: 844 });
    await add('Configuración');
    await expect(settings).toBeVisible();
    expect((await settings.boundingBox())!.width).toBeLessThanOrEqual(390);
    await settings.getByRole('button', { name: 'Cerrar Configuración' }).click();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    expect(errors).toEqual([]);
    expect(await page.evaluate(() => (window as any).__appearanceCalls.some((c: any) => /iniciar_mision|continuar/.test(c.command + JSON.stringify(c.args))))).toBe(false);
  });
}

test('concentration timer survives minimization and completes without agent calls', async ({ page }) => {
  await prepareAppearance(page, 'dark');
  await page.clock.install();
  await page.getByRole('button', { name: 'Añadir panel', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Concentración', exact: true }).click();
  const timer = page.getByRole('region', { name: 'Ventana Concentración', exact: true });
  await timer.getByRole('combobox', { name: 'Duración' }).selectOption('5');
  await expect(timer.getByLabel('Tiempo restante')).toHaveText('05:00');
  await timer.getByRole('button', { name: 'Iniciar sesión de concentración' }).click();
  await page.clock.fastForward(60_000);
  await timer.getByRole('button', { name: 'Pausar sesión', exact: true }).click();
  await expect(timer.getByLabel('Tiempo restante')).toHaveText('04:00');
  await page.clock.fastForward(60_000);
  await expect(timer.getByLabel('Tiempo restante')).toHaveText('04:00');
  await timer.getByRole('button', { name: 'Iniciar sesión de concentración' }).click();
  await timer.getByRole('button', { name: 'Minimizar Concentración', exact: true }).click();
  await page.clock.fastForward(240_000);
  await page.getByRole('button', { name: 'Mostrar Concentración', exact: true }).click();
  await expect(timer.getByRole('status')).toContainText('Sesión completada');
  await timer.getByRole('button', { name: 'Reiniciar', exact: true }).click();
  await expect(timer.getByLabel('Tiempo restante')).toHaveText('05:00');
  expect(await page.evaluate(() => (window as any).__appearanceCalls.some((c: any) => /iniciar_mision|continuar/.test(c.command + JSON.stringify(c.args))))).toBe(false);
});

test('desktop exposes existing work and phone navigation without starting an agent', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', e => errors.push(e.message));
  await prepareAppearance(page, 'light');
  await page.getByRole('button', { name: 'Añadir panel', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Trabajos y teléfono', exact: true }).click();
  const panel = page.getByRole('region', { name: 'Ventana Trabajos y teléfono', exact: true });
  const nav = panel.getByRole('navigation', { name: 'Navegación de Quimera Trabajos' });
  await nav.getByRole('button', { name: 'Vincular', exact: true }).click();
  await expect(nav.getByRole('button', { name: 'Vincular', exact: true })).toHaveAttribute('aria-current', 'page');
  await panel.getByRole('button', { name: 'Cerrar Trabajos y teléfono', exact: true }).click();
  await expect(panel).toHaveCount(0);
  expect(errors).toEqual([]);
  expect(await page.evaluate(() => (window as any).__appearanceCalls.some((c: any) => /iniciar_mision|continuar/.test(c.command + JSON.stringify(c.args))))).toBe(false);
});
