import { test, expect } from '@playwright/test';
import { mkdir } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const capturas = fileURLToPath(new URL('../../../docs/roadmap/prompts-gravity-rust/informes/ui/', import.meta.url));

async function entrarRun(page, id = 'Verificación') {
  await page.locator('.context-panel .explorer-row').filter({ hasText: 'Weir' }).click();
  await page.getByRole('heading', { name: 'Weir', exact: true }).waitFor();
  await page.locator('.context-panel .explorer-row').filter({ hasText: id }).click();
  await page.getByRole('heading', { name: 'Flujo de la misión' }).waitFor();
}

for (const colorScheme of ['dark', 'light']) {
  test(`cuatro niveles, teclado, historial y capturas: ${colorScheme}`, async ({ page }) => {
    const errores = [];
    page.on('pageerror', e => errores.push(e.message));
    await page.emulateMedia({ colorScheme });
    await page.goto('/?ejemplo');
    await expect(page.locator('.project-frame').first()).toBeVisible();
    await mkdir(capturas, { recursive: true });
    const foto = async nivel => page.screenshot({ path: `${capturas}/${nivel}-${colorScheme}.png`, fullPage: true });
    await foto('universo');
    await page.keyboard.press('Meta+k');
    await expect(page.getByRole('dialog')).toBeVisible();
    await page.getByRole('textbox', { name: 'Nombre del proyecto' }).fill('Weir');
    await page.getByRole('dialog').getByRole('button', { name: 'Weir', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Weir', exact: true })).toBeVisible();
    await foto('galaxia');
    await page.locator('.context-panel .explorer-row').filter({ hasText: 'Verificación' }).click();
    await expect(page.getByRole('heading', { name: 'Flujo de la misión' })).toBeVisible();
    await expect(page.locator('.edge-number')).toHaveCount(5);
    await foto('sistema');
    await page.getByRole('button', { name: 'Reproducir', exact: true }).click();
    await expect(page.getByText('Paso 1 · 5 eventos', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Volver al presente' }).click();
    const planeta = page.getByRole('button', { name: 'Abrir detalle de codex', exact: true });
    await planeta.focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('complementary', { name: 'Detalle del agente' }).getByRole('heading', { name: 'codex' })).toBeVisible();
    await expect(page.locator('.xterm')).toHaveCount(0);
    await expect(page.getByText('Revisión de código · skill · Ejemplo')).toBeVisible();
    await foto('agente');
    await page.getByRole('button', { name: 'Ver terminal', exact: true }).click();
    await expect(page.locator('.xterm')).toBeVisible();
    await foto('terminal');
    await page.getByRole('complementary', { name: 'Detalle del agente' }).getByRole('button', { name: 'Cerrar terminal' }).click();
    await expect(page.locator('.xterm')).toHaveCount(0);
    await page.getByRole('button', { name: 'Cerrar detalle' }).click();
    await expect(page.getByRole('heading', { name: 'Flujo de la misión' })).toBeVisible();
    await page.getByRole('button', { name: 'Abrir Avanzado' }).click();
    await expect(page.getByRole('heading', { name: 'Avanzado' })).toBeVisible();
    await foto('avanzado');
    expect(errores).toEqual([]);
  });
}

test('fallo FS4, movimiento reducido y ancho nativo mínimo', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 640 });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/?ejemplo');
  await entrarRun(page, 'Reparación');
  await expect(page.locator('.context-panel > .status')).toContainText('Falló');
  await expect(page.locator('.cable-pulse:visible')).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test('200 galaxias: paginación y renderizado de nodos visibles', async ({ page }) => {
  const inicio = Date.now();
  await page.goto('/?ejemplo&stress=200');
  await expect(page.getByText('200 proyectos en el lienzo.')).toBeVisible();
  await expect(page.locator('.project-frame').first()).toBeVisible();
  console.log(`200 proyectos: primera pantalla útil en Chrome ${Date.now() - inicio} ms`);
  await page.screenshot({ path: `${capturas}/200-proyectos-dark.png`, fullPage: true });
  await expect(page.locator('.context-panel .explorer-row')).toHaveCount(40);
  const pane = page.locator('.svelte-flow__pane');
  await pane.waitFor();
  const antes = await page.locator('.svelte-flow__viewport').getAttribute('style');
  const box = await pane.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2 + 120, box.y + box.height / 2 + 80, { steps: 20 });
  await page.mouse.up();
  await expect(page.locator('.svelte-flow__viewport')).not.toHaveAttribute('style', antes);
  const frames = await page.evaluate(() => new Promise(resolve => {
    const samples = []; let last = 0;
    function frame(now) { if (last) samples.push(now - last); last = now; if (samples.length < 60) requestAnimationFrame(frame); else resolve(samples); }
    requestAnimationFrame(frame);
  }));
  console.log(`200 proyectos: intervalos entre frames p95 ${frames.sort((a,b) => a-b)[Math.floor(frames.length * .95)].toFixed(1)} ms`);
  expect(await page.locator('.svelte-flow__node').count()).toBeLessThan(200);
  await page.getByRole('button', { name: 'Siguiente', exact: true }).click();
  await expect(page.locator('.context-panel .explorer-row').first()).toContainText('Proyecto 041');
});

test('sin Tauri: error recuperable y Mission Control sigue accesible', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('alert')).toContainText('No se pudo actualizar');
  await page.getByRole('button', { name: 'Abrir Avanzado', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Manifiesto S0', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Manifiesto S0', exact: true }).click();
  await page.getByRole('textbox', { name: 'Manifiesto S0 en formato JSON' }).fill('{}');
  await page.getByRole('button', { name: 'Validar manifiesto S0', exact: true }).click();
  await expect(page.locator('.control-content')).toContainText('project');
});
