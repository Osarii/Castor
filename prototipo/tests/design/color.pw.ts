import { test, expect } from '@playwright/test';

for (const tema of ['light', 'dark']) {
  test(`estados, categorías y punto activo en ${tema}`, async ({ page }) => {
    await page.goto(process.env.COLOR_TEST_URL ?? '/tests/design/color.html');
    await page.evaluate(tema => document.documentElement.dataset.theme = tema, tema);
    const estado = page.getByLabel('Estados').locator('.pastilla-semantica');
    await expect(estado).toHaveCount(7);
    const estilos = await estado.evaluateAll(nodos => nodos.map(nodo => {
      const css = getComputedStyle(nodo);
      return { color: css.color, alto: css.height, radio: css.borderRadius, peso: css.fontWeight };
    }));
    expect(new Set([0, 1, 3, 4].map(i => estilos[i].color)).size).toBe(4);
    expect(new Set(estilos.map(({ color, ...forma }) => JSON.stringify(forma))).size).toBe(1);
    expect(estilos[0].alto).toBe('24px');
    const categorias = await page.getByLabel('Categorías').locator('span').evaluateAll(nodos => nodos.map(n => {
      const css = getComputedStyle(n);
      return [css.color, css.backgroundColor, css.borderStyle];
    }));
    expect(new Set(categorias.map(c => c.join(','))).size).toBe(1);
    expect(categorias[0][1]).toBe('rgba(0, 0, 0, 0)');
    expect(categorias[0][2]).toBe('solid');
    const vivo = page.getByText('En vivo', { exact: true });
    expect(await vivo.evaluate(n => getComputedStyle(n).color)).toBe(categorias[0][0]);
    expect(await estado.first().locator('span').evaluate(n => n.getAnimations().length)).toBe(1);
    await page.screenshot({ path: `node_modules/.cache/color-${tema}.png` });
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await expect.poll(() => estado.first().locator('span').evaluate(n => n.getAnimations().length)).toBe(0);
    await expect(estado.first().locator('span')).toBeVisible();
  });
}
