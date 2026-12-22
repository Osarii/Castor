import { test, expect, type Page } from '@playwright/test';

async function pastillaAlineada(page: Page) {
  await expect.poll(() => page.locator('nav[aria-label="Fuentes"]').evaluate(nav => {
    const activa = nav.querySelector('button[aria-current="page"]');
    const pastilla = nav.querySelector<HTMLElement>('.pastilla-movimiento');
    if (!activa || !pastilla || pastilla.hidden) return 999;
    const a = activa.getBoundingClientRect(), p = pastilla.getBoundingClientRect();
    return Math.max(Math.abs(a.x-p.x), Math.abs(a.y-p.y), Math.abs(a.width-p.width), Math.abs(a.height-p.height));
  })).toBeLessThan(1);
}

for (const tema of ['dark', 'light']) {
  test(`barra anidada, pliegues y selección común en ${tema}`, async ({ page }) => {
    await page.goto(`/tests/design/piezas.html?tema=${tema}&activa=skills`);
    const mas = page.getByRole('button', { name:'Más herramientas', exact:true });
    await expect(mas).toHaveAttribute('aria-expanded','true');
    await pastillaAlineada(page);
    const skills = page.locator('[data-lateral-id="skills"]');
    expect(await skills.evaluate(el => getComputedStyle(el).zIndex)).toBe('1');
    // Comprobar el orden de pintado real sobre el texto, no solo el selector CSS.
    expect(await skills.locator('.nombre').evaluate(el => {
      const r = el.getBoundingClientRect();
      return el.contains(document.elementFromPoint(r.x + 4, r.y + r.height/2));
    })).toBe(true);
    const capacidades = page.getByRole('button', { name:'Capacidades', exact:true });
    await capacidades.click();
    await expect(page.locator('nav .pastilla-movimiento')).toBeHidden();
    await capacidades.click();
    await pastillaAlineada(page);
    await mas.click();
    await expect(page.locator('nav .pastilla-movimiento')).toBeHidden();
    await mas.click();
    await pastillaAlineada(page);
    await page.getByRole('button', { name:'Ana Disponible' }).click();
    await pastillaAlineada(page);
    await capacidades.click();
    await pastillaAlineada(page);
    await capacidades.click();
    await pastillaAlineada(page);
    await expect(mas).toHaveCSS('height','36px');
    await expect(mas).toHaveCSS('margin-top','14px');
    await mas.hover();
    await expect(mas).toHaveCSS('border-top-width','0px');
    await page.getByRole('button',{ name:'Dos', exact:true }).click();
    await expect(page.getByRole('button',{ name:'Dos', exact:true })).toHaveAttribute('aria-pressed','true');
    await expect(page.locator('.seleccion')).toHaveAttribute('data-pastilla','');
  });
}

test('teclado, acciones, textos completos y tamaños de ventana', async ({ page }) => {
  await page.emulateMedia({ reducedMotion:'reduce' });
  await page.setViewportSize({ width:1100, height:700 });
  await page.goto('/tests/design/piezas.html?activa=skills');
  const seccion = page.getByRole('button', { name:'Sección plegable', exact:true });
  await seccion.focus();
  await page.keyboard.press('Space');
  await expect(seccion).toHaveAttribute('aria-expanded','false');
  await page.keyboard.press('Enter');
  await expect(seccion).toHaveAttribute('aria-expanded','true');
  const filas = page.locator('.fila-pagina button[data-fila]');
  await filas.first().focus();
  await page.keyboard.press('ArrowDown');
  await expect(filas.nth(1)).toBeFocused();
  await expect(filas.nth(1).locator('..').locator('.acciones')).toHaveCSS('opacity','1');
  await filas.nth(1).press('Enter');
  await expect(page.getByRole('status')).toContainText('Abriste:');
  await filas.nth(1).click({ button:'right' });
  await expect(page.getByRole('status')).toContainText('Opciones de');
  await expect(page.getByRole('button',{ name:'Guardando…' })).toBeDisabled();
  await expect(page.getByRole('button',{ name:'Guardando…' })).toHaveAttribute('aria-busy','true');
  await expect(page.getByRole('button',{ name:'Sin cambios' })).toBeDisabled();
  for (const width of [1100, 780, 2200]) {
    await page.setViewportSize({ width, height:700 });
    expect(await page.locator('.pagina-quimera').evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    expect(await page.locator('.fila-pagina').first().evaluate(el => el.getBoundingClientRect().width)).toBeLessThan(1241);
    expect(await filas.nth(3).locator('strong').evaluate(el => el.scrollHeight <= el.clientHeight && getComputedStyle(el).textOverflow !== 'ellipsis')).toBe(true);
  }
});
