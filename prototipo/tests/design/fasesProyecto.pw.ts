import { test, expect } from '@playwright/test';
import { prepareAppearance } from './appearanceFixture';

test('Fases abre el plan directamente, permite elegir tarea y recuerda la elección', async ({ page }) => {
  const errores: string[] = [];
  page.on('pageerror', e => errores.push(e.message));
  await prepareAppearance(page, 'light');
  await page.evaluate(`async () => {
    const { irProyecto } = await import('/src/lib/estado/navegacion.svelte.ts');
    window.__listaIntermedia = false;
    new MutationObserver(() => {
      if (document.querySelector('.elegir-tarea')) window.__listaIntermedia = true;
    }).observe(document.body, { childList: true, subtree: true });
    irProyecto('visual-project', 'fases');
  }`);
  const selector = page.getByRole('combobox', { name: 'Elegir tarea en Fases' });
  await expect(selector).toHaveValue('active');
  await expect(page.locator('[data-fase-id="fase-1"]')).toBeVisible();
  await selector.focus();
  await selector.selectOption('review');
  await expect(selector).toBeFocused();
  await expect(page.locator('[data-fase-id="fase-1"]')).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Validar la nueva portada', exact: true })).toBeVisible();
  await page.evaluate(`async () => {
    const { irProyecto, irPestana } = await import('/src/lib/estado/navegacion.svelte.ts');
    irProyecto('visual-secondary');
    irProyecto('visual-project');
    irPestana('fases');
  }`);
  await expect(selector).toHaveValue('review');
  await expect(page.locator('[data-fase-id="fase-1"]')).toBeVisible();
  expect(await page.evaluate('window.__listaIntermedia')).toBe(false);
  expect(errores).toEqual([]);
});

test('con una sola tarea Fases muestra el plan sin selector ni lista intermedia', async ({ page }) => {
  await prepareAppearance(page, 'light');
  await page.evaluate(`async () => {
    const { tareasUI } = await import('/src/lib/estado/tareas.svelte.ts');
    const { irProyecto } = await import('/src/lib/estado/navegacion.svelte.ts');
    tareasUI.objetivos = tareasUI.objetivos.filter(t => t.id === 'review');
    irProyecto('visual-project', 'fases');
  }`);
  await expect(page.locator('[data-fase-id="fase-1"]')).toBeVisible();
  await expect(page.getByRole('combobox', { name: 'Elegir tarea en Fases' })).toHaveCount(0);
  await expect(page.locator('.elegir-tarea')).toHaveCount(0);
});
